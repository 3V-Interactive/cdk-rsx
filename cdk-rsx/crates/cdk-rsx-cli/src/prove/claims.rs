//! Keep the result of a finite check separate from its interpretation as an
//! application claim. Unknown Rust dependencies are included conservatively.
use super::{array, field};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Check the associations before writing a TLC config. One operator runs
/// once, even when the author has assigned it to several claims.
pub(super) fn witnesses<'a>(
    claims: &[&'a str],
    arguments: &'a [String],
) -> Result<Vec<(&'a str, Vec<&'a str>)>> {
    let mut operators = BTreeSet::new();
    let mut covered = BTreeSet::new();
    let mut goals = Vec::new();
    for argument in arguments {
        let (names, operator) = match argument.split_once('=') {
            Some((names, op)) => (names.split(',').collect::<Vec<_>>(), op),
            None if claims.len() == 1 => (claims.to_vec(), argument.as_str()),
            None => anyhow::bail!(
                "multiple claims need explicit witnesses, e.g. --witness Paid=NeverPaid or --witness Paid,Settled=NeverPaid"
            ),
        };
        ensure!(
            super::property_name(operator)
                && !claims.contains(&operator)
                && operators.insert(operator),
            "expected a distinct witness operator, got {operator:?}"
        );
        for (i, &name) in names.iter().enumerate() {
            ensure!(
                claims.contains(&name) && !names[..i].contains(&name),
                "unknown or repeated claim {name:?} for witness {operator}"
            );
            covered.insert(name);
        }
        goals.push((operator, names));
    }
    for &name in claims {
        ensure!(covered.contains(name), "missing --witness for claim {name}");
    }
    Ok(goals)
}

pub(super) fn assumptions(
    workflow: &Value,
    participants: &[Value],
    app: &Value,
    bounds: &Value,
) -> Result<Vec<Value>> {
    let mut rows = vec![
        json!({"id":"ic","owner":"SDK","justification":"The shared IC rules interpret selected specification clauses. Their refinement to a running IC implementation remains open.",
            "claims":["CallTurns","AsyncDelivery","DeliveryCluster","Lifecycle","implementation"],"status":"unresolved"}),
        json!({"id":"rust","owner":"application","justification":"The model admits possible Rust outcomes. Confirm the selected bindings, branch conditions, timers and committed effects in the installed code.",
            "claims":["BoundSafety","Lifecycle","implementation"],"status":"unresolved"}),
        json!({"id":"sdk","owner":"SDK","justification":"The compiled caller, storage, scheduler and transport need a refinement argument for this target.",
            "claims":["BoundSafety","Lifecycle","implementation"],"status":"unresolved"}),
    ];
    let mut resolution = vec!["AsyncDelivery", "implementation"];
    if !participants.is_empty() {
        resolution.push("Lifecycle");
    }
    rows.push(json!({"id":"resolution","owner":"operator","justification":"Supply truthful reconciliation evidence for the exact key, payload and result.",
        "claims":resolution,"status":"conditional"}));
    for obligation in array(workflow, "obligations")? {
        let kind = field(obligation, "kind")?;
        let participant = participants.iter().find(|r| {
            obligation["pointer"].as_str().is_some_and(|p| {
                r["pointer"].as_str().is_some_and(|node| {
                    p.strip_prefix(node)
                        .is_some_and(|suffix| suffix.starts_with('/'))
                })
            })
        });
        let (owner, why) = match kind {
            "receipt-retention" => {
                if participant.is_some_and(|r| r["safety"] != "Idempotent") {
                    continue;
                }
                (
                    "peer",
                    "Preserve the receipt, identity and result through the last possible delivery, including expiry, capacity eviction and upgrades. A replay sample cannot discharge this guarantee.",
                )
            }
            "handler"
                if participant.is_some() && field(obligation, "pointer")?.ends_with("/Handler") =>
            {
                (
                    "application",
                    "Check every internal await, resumed read, request, peer effect and cleanup of this async handler. Takt retains its input but does not cache requests constructed inside the future. The workflow effect counter excludes these calls. Timed-out futures can overlap later work. The model covers selected overlapping successes on one visit, and stops at a double trap. Check actual payload provenance, sizes and callback order separately.",
                )
            }
            "participant" => (
                "peer",
                "Show that the receiver implements its compiled participant contract and binds the caller, key and payload.",
            ),
            "expiry" => (
                "application",
                "Justify the actual deadline and latest possible delivery, including a dispatch just before expiry.",
            ),
            _ => (
                "application",
                "Show that the declared Rust binding implements this action for every admitted input. Generic bindings may select another implementation.",
            ),
        };
        rows.push(json!({"id":field(obligation,"id")?,"owner":owner,"justification":why,"obligation":obligation,
            "participant":participant,"claims":["BoundSafety","Lifecycle","implementation"],"status":"unresolved"}));
    }
    if app["base"] == "Operations" {
        rows.push(json!({"id":"operation-model","owner":"application",
            "justification":"Compare the supplied operation transitions to the actual handler, private owner writes and peer observations. The model may admit unrelated Rust outcomes.",
            "claims":["Operations","implementation"],"status":"unresolved"}));
    }
    if app["graph"] == "Composed" {
        rows.push(json!({"id":"composed-scope","owner":"application","status":"conditional",
            "claims":["Composed","Operations","implementation"],
            "justification":"Only the recorded execution count, control graph, attempt and exploration bounds are checked. Supply peer, child-effect, event payload and fairness assumptions for the application."}));
    }
    if let Some(limit) = bounds["faultOutcomesPerExecution"].as_u64() {
        rows.push(json!({"id":"composed-fault-limit","owner":"application","status":"conditional",
            "claims":["Composed","Operations","implementation"],
            "justification":format!("The fault limit is {limit} per execution. StorageLimit followed by ResolvedRefuse requires two. Recheck recovery without --compose-fault-limit.")}));
    }
    if workflow["states"].as_array().is_some_and(|states| {
        states
            .iter()
            .any(|s| matches!(s["kind"].as_str(), Some("Local" | "ScheduleWorkflow")))
    }) {
        rows.push(json!({"id":"local-resolution","owner":"application","status":"unresolved",
            "claims":["Lifecycle","implementation"],
            "justification":"Check the installed engine saves the exact Local continuation on StorageLimit. Verify the committed effect and successor input before resolving. ResolvedRefuse can trigger a retry after a write. Check for duplicate effects. The focused graphs omit local operator recovery."}));
    }
    // A user predicate may call another operator. Conservatively inherit every
    // dependency of its model, without guessing semantics from the predicate name.
    for row in &mut rows {
        let shared_with_join = !matches!(row["id"].as_str(), Some("ic" | "resolution"));
        let bases = row["claims"].as_array_mut().unwrap();
        if bases.contains(&json!("Lifecycle")) {
            bases.push(json!("Composed"));
            if shared_with_join {
                bases.push(json!("Parallel"));
            }
            if app["graph"] != "Parallel" || shared_with_join {
                bases.push(json!("Operations"));
            }
        }
        if bases.contains(&app["base"]) {
            for claim in array(app, "claims")? {
                row["claims"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!(format!("application:{}", field(claim, "name")?)));
            }
        }
    }
    Ok(rows)
}

pub(super) fn application(
    app: &Value,
    checks: &[Value],
    assumptions: &[Value],
    supported: bool,
) -> Result<Vec<Value>> {
    if app.is_null() {
        return Ok(vec![]);
    }
    let check = |name: &Value| checks.iter().find(|r| r["name"] == *name);
    let witnesses = array(app, "witnesses")?;
    let mut rows = Vec::new();
    for claim in array(app, "claims")? {
        let name = field(claim, "name")?;
        let coverage: Vec<_> = witnesses
            .iter()
            .filter(|goal| {
                goal["claims"]
                    .as_array()
                    .is_some_and(|names| names.contains(&claim["name"]))
            })
            .collect();
        let witnessed = !coverage.is_empty()
            && coverage.iter().all(|goal| {
                check(&goal["check"])
                    .is_some_and(|r| r["status"] == "bounded" && r["violation"] == goal["name"])
            });
        let id = json!(format!("application:{name}"));
        let dependencies: Vec<_> = assumptions
            .iter()
            .filter(|a| a["claims"].as_array().is_some_and(|c| c.contains(&id)))
            .map(|a| &a["id"])
            .collect();
        let failed: Vec<_> = assumptions
            .iter()
            .filter(|a| a["status"] == "refuted" && dependencies.contains(&&a["id"]))
            .map(|a| &a["id"])
            .collect();
        let result = check(&claim["check"]);
        let outcome = result
            .and_then(|c| c["status"].as_str())
            .unwrap_or("unresolved");
        let status = match outcome {
            "refuted" => "refuted",
            "bounded" if !failed.is_empty() => "unresolved",
            "bounded" if supported && witnessed && dependencies.is_empty() => "bounded",
            "bounded" if supported && witnessed => "conditional",
            _ => "unresolved",
        };
        rows.push(json!({"id":id,"name":name,"status":status,"modelStatus":outcome,"base":app["base"],
            "check":claim["check"],"kind":claim["kind"].as_str().unwrap_or("safety"),"witnesses":coverage,"witnessReached":witnessed,"assumptions":dependencies,"refutedAssumptions":failed}));
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multi_claim_witnesses_require_an_explicit_trigger_for_each_claim() {
        let names = ["Paid", "Refund"];
        for bad in [
            "NeverPaid",
            "Paid=NeverPaid",
            "Paid,Typo=NeverPaid",
            "Paid,Paid,Refund=NeverPaid",
            "Paid,Refund=Paid",
            "Paid,Refund=NeverPaid=Other",
            "Paid,Refund=NeverPaid\nINIT Bad",
        ] {
            assert!(witnesses(&names, &[bad.into()]).is_err(), "{bad}");
        }
        assert!(
            witnesses(
                &names,
                &["Paid=NeverPaid".into(), "Refund=NeverPaid".into()]
            )
            .is_err()
        );
        assert!(witnesses(&["Paid"], &["Paid".into()]).is_err());
        assert!(witnesses(&["Paid"], &["NeverPaid".into()]).is_ok());
        assert_eq!(
            witnesses(&names, &["Paid,Refund=NeverSettled".into()]).unwrap(),
            vec![("NeverSettled", names.to_vec())]
        );
    }

    #[test]
    fn payment_does_not_witness_an_unreachable_refund() {
        let app = json!({"base":"Composed","claims":[
            {"name":"Paid","check":"Application"},{"name":"Refund","check":"Progress1","kind":"temporal"}],
            "witnesses":[{"name":"NeverPaid","check":"Coverage","claims":["Paid"]},
                         {"name":"NeverRefund","check":"Coverage2","claims":["Refund"]}]});
        let mut results = vec![
            json!({"name":"Application","status":"bounded"}),
            json!({"name":"Progress1","status":"bounded"}),
            json!({"name":"Coverage","status":"bounded","violation":"NeverPaid"}),
            json!({"name":"Coverage2","status":"unresolved"}),
        ];
        let rows = application(&app, &results, &[], true).unwrap();
        assert_eq!(rows[0]["status"], "bounded");
        assert_eq!(rows[1]["status"], "unresolved");
        assert_eq!(rows[1]["witnessReached"], false);
        assert_eq!(rows[1]["witnesses"], json!([app["witnesses"][1]]));
        results[3] = json!({"name":"Coverage2","status":"bounded","violation":"NeverRefund"});
        assert_eq!(
            application(&app, &results, &[], true).unwrap()[1]["status"],
            "bounded"
        );
    }

    #[test]
    fn separate_claims_inherit_only_relevant_retention_obligations() {
        let graph = json!({"obligations":[{"id":"receipt","kind":"receipt-retention","pointer":"/States/Send/Contract"}]});
        let app = json!({"base":"BoundSafety","witnesses":[{"name":"NeverFirst","check":"Coverage","claims":["Correct","Wrong"]},{"name":"NeverSecond","check":"Coverage2","claims":["Correct"]}],"claims":[{"name":"Correct","check":"Application"},{"name":"Wrong","check":"Application2"}]});
        let rows = json!([{"pointer":"/States/Send","safety":"Idempotent"}]);
        let open = assumptions(&graph, rows.as_array().unwrap(), &app, &Value::Null).unwrap();
        let mut results = vec![
            json!({"name":"Application","status":"bounded"}),
            json!({"name":"Application2","status":"refuted"}),
            json!({"name":"Coverage","status":"bounded","violation":"NeverFirst"}),
            json!({"name":"Coverage2","status":"bounded","violation":"NeverSecond"}),
        ];
        let claims = application(&app, &results, &open, true).unwrap();
        assert_eq!(claims[0]["status"], "conditional");
        assert_eq!(claims[1]["status"], "refuted");
        for claim in &claims {
            assert!(
                claim["assumptions"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("receipt"))
            );
        }
        let mut disproved = open.clone();
        disproved.iter_mut().find(|r| r["id"] == "receipt").unwrap()["status"] = json!("refuted");
        let dependent = application(&app, &results, &disproved, true).unwrap();
        assert_eq!(dependent[0]["status"], "unresolved");
        assert_eq!(dependent[0]["modelStatus"], "bounded");
        assert_eq!(dependent[0]["refutedAssumptions"], json!(["receipt"]));
        assert_eq!(dependent[1]["status"], "refuted");
        results.pop();
        assert_eq!(
            application(&app, &results, &open, true).unwrap()[0]["status"],
            "unresolved"
        );
        let open = assumptions(
            &graph,
            &[json!({"pointer":"/States/Send","safety":"Reconcile"})],
            &app,
            &Value::Null,
        )
        .unwrap();
        assert!(!open.iter().any(|a| a["id"] == "receipt"));
    }

    #[test]
    fn terminal_local_and_fault_pruning_remain_visible_to_the_claim() {
        let workflow = json!({"obligations":[],"states":[{"kind":"Local"}]});
        let app = json!({"graph":"Composed","base":"Operations","claims":[{"name":"PaidOnce"}]});
        for limit in [None, Some(1)] {
            let bounds = json!({"unsettledSiblingsPerFork":1,"faultOutcomesPerExecution":limit});
            let rows = assumptions(&workflow, &[], &app, &bounds).unwrap();
            let applies = |id: &str| {
                rows.iter().any(|a| {
                    a["id"] == id
                        && a["claims"]
                            .as_array()
                            .unwrap()
                            .contains(&json!("application:PaidOnce"))
                })
            };
            assert!(applies("local-resolution"));
            assert_eq!(applies("composed-fault-limit"), limit.is_some());
        }
    }
}
