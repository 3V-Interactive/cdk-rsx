//! Specialize the locked generator's transition relation to modes emitted by
//! the Wasm compiler. Leave the generic model intact for SDK stress tests.
use super::{Case, array, field};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{fs, path::Path};

pub(super) fn specialize(source: &str, participants: &[Value]) -> Result<String> {
    const SELECTOR: &str = "AllowedModes(i) == Modes";
    ensure!(
        source.starts_with("---- MODULE WorkflowData ----")
            && source.matches(SELECTOR).count() == 1,
        "locked generator lacks a unique participant mode selector"
    );
    let mut arms = Vec::new();
    let mut last = None;
    for participant in participants {
        let node = participant["node"]
            .as_u64()
            .context("missing remote node")?;
        ensure!(
            last.is_none_or(|n| n < node),
            "duplicate or unordered compiled nodes"
        );
        last = Some(node);
        let mode = field(participant, "safety")?;
        ensure!(
            matches!(mode, "ReadOnly" | "Idempotent" | "Reconcile"),
            "unsupported compiled mode"
        );
        arms.push(format!("i = {node} -> {{\"{mode}\"}}"));
    }
    ensure!(!arms.is_empty(), "no compiled remote modes");
    Ok(source
        .replacen("MODULE WorkflowData", "MODULE BoundWorkflow", 1)
        .replace(
            SELECTOR,
            &format!(
                "AllowedModes(i) == CASE {} [] OTHER -> {{}}",
                arms.join(" [] ")
            ),
        ))
}

pub(super) fn generate(
    model: &Path,
    workflow: &Value,
    participants: &[Value],
    cases: &mut Vec<Case>,
) -> Result<()> {
    if participants.is_empty() {
        return Ok(());
    }
    let source = fs::read_to_string(model.join("WorkflowData.tla"))?;
    fs::write(
        model.join("BoundWorkflow.tla"),
        specialize(&source, participants)?,
    )?;
    fs::copy(model.join("Safety.cfg"), model.join("BoundSafety.cfg"))?;
    cases.push(Case::safety("BoundSafety", "BoundWorkflow"));
    // These are deliberate faults. Only generate one if its precondition
    // occurs in the compiled application. Expiry is optional for eviction.
    for (mode, bug, property) in [
        ("Reconcile", "BlindRetry", "NoBlindRetry"),
        ("Idempotent", "ShortReceipt", "SingleEffect"),
    ] {
        if participants.iter().any(|r| r["safety"] == mode) {
            let name = format!("Bound{bug}");
            fs::write(
                model.join(format!("{name}.cfg")),
                format!(
                    "SPECIFICATION Spec\nCONSTANT Mode = \"{bug}\"\nINVARIANTS TypeOK\n    {property}\n"
                ),
            )?;
            cases.push(Case {
                kind: "mutant".into(),
                expected_violation: Some(property.into()),
                ..Case::safety(&name, "BoundWorkflow")
            });
        }
    }
    receipt_windows(model, workflow, participants, cases)
}

// A timely send can arrive after the saved deadline. Exercise the
// conditional delivery rule on both sides of that boundary and at equality
// for each selected participant. Do not infer the result of safe_until().
fn receipt_windows(
    model: &Path,
    workflow: &Value,
    participants: &[Value],
    cases: &mut Vec<Case>,
) -> Result<()> {
    use std::fmt::Write as _;
    let states = array(workflow, "states")?;
    let mut module = String::from("---- MODULE ReceiptWindow ----\nEXTENDS BoundWorkflow\n");
    let mut required = false;
    for participant in participants.iter().filter(|r| r["safety"] == "Idempotent") {
        let id = participant["node"]
            .as_u64()
            .context("missing remote node")?;
        let state = states.get(id as usize).context("invalid remote index")?;
        if !state["policy"]["safeUntil"].is_string() {
            continue;
        }
        required = true;
        for (case, condition) in [
            (
                "DeliveryBefore",
                r#"phase = "Delivered" /\ issuedAt = Before /\ now = Before"#,
            ),
            (
                "DeliveryAt",
                r#"phase = "Delivered" /\ issuedAt = Before /\ now = At"#,
            ),
            (
                "DeliveryAfter",
                r#"phase = "Delivered" /\ issuedAt = Before /\ now = After"#,
            ),
            ("RefuseAt", r#"phase = "Denied" /\ now = At"#),
            ("RefuseAfter", r#"phase = "Denied" /\ now = After"#),
        ] {
            let name = format!("{case}{id}");
            let violation = format!("Never{name}");
            writeln!(
                module,
                r#"{violation} == ~(node = {id} /\ Timed /\ effects = 1 /\ {condition})"#
            )?;
            fs::write(
                model.join(format!("{name}.cfg")),
                format!(
                    "SPECIFICATION Spec\nCONSTANT Mode = \"Safety\"\nINVARIANTS TypeOK SingleEffect NoExpiredReplay {violation}\n"
                ),
            )?;
            cases.push(Case {
                kind: "witness".into(),
                expected_violation: Some(violation),
                ..Case::safety(&name, "ReceiptWindow")
            });
        }
    }
    if required {
        module.push_str("====\n");
        fs::write(model.join("ReceiptWindow.tla"), module)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn specialization_requires_unambiguous_modes() {
        let src = "---- MODULE WorkflowData ----\nAllowedModes(i) == Modes\n";
        let a = json!({"node":1,"safety":"ReadOnly"});
        let b = json!({"node":3,"safety":"Reconcile"});
        let result = specialize(src, &[a.clone(), b]).unwrap();
        assert_eq!(
            result,
            "---- MODULE BoundWorkflow ----\nAllowedModes(i) == CASE i = 1 -> {\"ReadOnly\"} [] i = 3 -> {\"Reconcile\"} [] OTHER -> {}\n"
        );
        assert!(specialize(src, &[a.clone(), a]).is_err());
        assert!(specialize(src, &[json!({"node":1,"safety":"Other"})]).is_err());
    }
}
