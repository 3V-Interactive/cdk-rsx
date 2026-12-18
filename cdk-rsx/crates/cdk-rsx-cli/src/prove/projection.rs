//! Decode the same generator and Wasm facts for each control model. The
//! projections decide independently which transports, states and bounds fit.
use super::{array, field};
use anyhow::{Result, ensure};
use serde_json::{Value, json};

pub(super) struct State<'a> {
    pub pointer: &'a str,
    pub kind: &'a str,
    pub definition: &'a Value,
    pub mode: &'a str,
}

pub(super) fn decode<'a>(
    id: usize,
    state: &'a Value,
    participants: &'a [Value],
    unsupported: &mut Vec<Value>,
) -> Result<State<'a>> {
    let pointer = field(state, "pointer")?;
    let kind = field(state, "kind")?;
    let definition = &state["definition"];
    ensure!(
        state["id"] == id && definition["Type"] == kind,
        "inconsistent generator state at {pointer}"
    );
    let mut mode = "";
    if kind == "Remote" {
        let mut rows = participants.iter().filter(|p| p["node"] == id);
        if let Some(row) = rows.next()
            && rows.next().is_none()
            && row["pointer"] == pointer
            && let Some(s @ ("ReadOnly" | "Idempotent" | "Reconcile")) = row["safety"].as_str()
        {
            mode = s;
        } else {
            unsupported.push(json!({"pointer":pointer,
                "reason":"Expected one matching compiled participant safety declaration"}));
        }
    }
    Ok(State {
        pointer,
        kind,
        definition,
        mode,
    })
}

#[derive(Default)]
pub(super) struct Policy<'a> {
    pub opaque_defaults: bool,
    pub budgets: Vec<u64>,
    pub nonliteral: Vec<&'a str>,
}

pub(super) fn policy(state: &Value) -> Result<Policy<'_>> {
    let policy = &state["policy"];
    let mut result = Policy {
        opaque_defaults: policy["defaults"].is_string(),
        ..Policy::default()
    };
    for rule in array(policy, "retry")? {
        if let Some(max) = rule["backoff"]["MaxRetries"].as_u64() {
            result.budgets.push(max);
        } else {
            result.nonliteral.push(field(rule, "pointer")?);
        }
    }
    Ok(result)
}
