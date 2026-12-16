//! Keep the result of a finite check separate from its interpretation as an
//! application claim. Unknown Rust dependencies are included conservatively.
use super::{array, field};
use anyhow::Result;
use serde_json::{Value, json};

pub(super) fn assumptions(
    workflow: &Value,
    participants: &[Value],
    app: &Value,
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
    // A user predicate may call another operator. Conservatively inherit every
    // dependency of its model, without guessing semantics from the predicate name.
    for row in &mut rows {
        if row["claims"].as_array().unwrap().contains(&app["base"]) {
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
    let coverage = check(&json!("Coverage"));
    let mut rows = Vec::new();
    for claim in array(app, "claims")? {
        let name = field(claim, "name")?;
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
        let witnessed = coverage.is_some_and(|r| r["status"] == "bounded");
        let status = match outcome {
            "refuted" => "refuted",
            "bounded" if !failed.is_empty() => "unresolved",
            "bounded" if supported && witnessed && dependencies.is_empty() => "bounded",
            "bounded" if supported && witnessed => "conditional",
            _ => "unresolved",
        };
        rows.push(json!({"id":id,"name":name,"status":status,"modelStatus":outcome,"base":app["base"],
            "check":claim["check"],"witness":app["witness"],"witnessReached":witnessed,"assumptions":dependencies,"refutedAssumptions":failed}));
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_claims_inherit_only_relevant_retention_obligations() {
        let graph = json!({"obligations":[{"id":"receipt","kind":"receipt-retention","pointer":"/States/Send/Contract"}]});
        let app = json!({"base":"BoundSafety","claims":[{"name":"Correct","check":"Application"},{"name":"Wrong","check":"Application2"}]});
        let rows = json!([{"pointer":"/States/Send","safety":"Idempotent"}]);
        let open = assumptions(&graph, rows.as_array().unwrap(), &app).unwrap();
        let mut results = vec![
            json!({"name":"Application","status":"bounded"}),
            json!({"name":"Application2","status":"refuted"}),
            json!({"name":"Coverage","status":"bounded"}),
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
        )
        .unwrap();
        assert!(!open.iter().any(|a| a["id"] == "receipt"));
    }
}
