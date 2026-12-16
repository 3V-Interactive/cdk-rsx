use cdk_rsx_takt_generator::{Proof, Workflow};
use serde_json::{Value, json};

const DOCUMENT: &str = "src/workflows/delivery/delivery.takt.json";
const MANUAL: &str = include_str!("fixtures/contract.takt.json");
const AUTOMATIC: &str = include_str!("fixtures/remote.takt.json");

fn project(source: &str) -> Proof {
    Workflow::new(DOCUMENT, source).proof().unwrap()
}

fn checks(proof: &Proof) -> Vec<&str> {
    proof.manifest["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|check| {
            assert_eq!(check["module"], "WorkflowData");
            assert_eq!(
                check["config"],
                format!("{}.cfg", check["name"].as_str().unwrap())
            );
            assert_eq!(
                check["kind"] == "positive",
                check["expectedViolation"].is_null()
            );
            check["name"].as_str().unwrap()
        })
        .collect()
}

#[test]
fn manual_retry_requires_participant_and_retention_evidence() {
    let proof = project(MANUAL);
    assert_eq!(proof.manifest, project(MANUAL).manifest);
    assert_eq!(proof.module, project(MANUAL).module);
    assert_eq!(
        checks(&proof),
        [
            "Safety",
            "ReachBlocked",
            "BlindRetry",
            "ReachBeforeExpiry",
            "ReachAtExpiry",
            "ReachAfterExpiry",
            "ShortReceipt",
        ]
    );
    let send = &proof.manifest["states"][0];
    assert_eq!(
        send["edges"],
        json!([{"target":1,"pointer":"/States/Send/Next"}])
    );
    assert_eq!(send["policy"]["automatic"], false);
    assert_eq!(send["policy"]["safeUntil"], "operation.safe_until");
    assert_eq!(send["policy"]["timeoutMillis"], 30_000);
    assert_eq!(send["policy"]["callTimeoutMillis"], 10_000);
    assert_eq!(send["policy"]["onExhausted"], "Fail");
    let obligations = proof.manifest["obligations"].as_array().unwrap();
    let obligation = |kind| {
        obligations
            .iter()
            .find(|item| item["kind"] == kind)
            .unwrap()
    };
    assert_eq!(
        obligation("participant")["binding"],
        "crate::workflows::delivery::rules::contract"
    );
    assert_eq!(
        obligation("operation")["binding"],
        "crate::workflows::delivery::operations::Operations::send"
    );
    assert_eq!(obligation("expiry")["pointer"], "/States/Send/Operation");
    assert_eq!(
        obligation("receipt-retention")["pointer"],
        "/States/Send/Contract"
    );
    assert_eq!(obligation("participant")["state"], "Send");
    let line = obligation("participant")["line"].as_u64().unwrap() as usize;
    let column = obligation("participant")["column"].as_u64().unwrap() as usize;
    assert!(MANUAL.lines().nth(line - 1).unwrap()[column - 1..].starts_with("\"R.contract\""));
}

#[test]
fn automatic_retry_uses_the_first_unknown_rule_and_effective_limits() {
    let proof = project(AUTOMATIC);
    let policy = &proof.manifest["states"][0]["policy"];
    assert_eq!(policy["retry"][0]["pointer"], "/Defaults/Retry/0");
    assert_eq!(policy["retry"][0]["backoff"]["MaxRetries"], 3);
    assert_eq!(policy["retry"][0]["backoff"]["Backoff"], 2);
    assert!(checks(&proof).contains(&"ReachAutomatic"));
    assert!(checks(&proof).contains(&"RetryAtExpiry"));
    assert!(proof.module.contains("automatic |-> \"enabled\""));
    let mut doc: Value = serde_json::from_str(AUTOMATIC).unwrap();
    doc["States"]["Send"]["Retry"] = json!([]);
    assert!(!checks(&project(&doc.to_string())).contains(&"ReachAutomatic"));
    let rule = &doc["Defaults"]["Retry"][0];
    doc["States"]["Send"]["Retry"] = json!([rule, rule]);
    doc["States"]["Send"]["Retry"][0]["Backoff"]["MaxRetries"] = json!(0);
    doc["States"]["Send"]["CallTimeoutMillis"] = json!(123);
    doc["States"]["Send"]["TimeoutMillis"] = json!(9007199254740991u64);
    let proof = project(&doc.to_string());
    assert!(!checks(&proof).contains(&"ReachAutomatic"));
    assert_eq!(
        proof.manifest["states"][0]["policy"]["callTimeoutMillis"],
        123
    );
    assert!(
        proof
            .module
            .contains("timeoutMillis |-> \"9007199254740991\"")
    );
    assert!(
        proof
            .module
            .contains("pointer |-> \"/States/Send/Retry/1\"")
    );
}

#[test]
fn opaque_rust_values_and_absent_expiry_are_distinct() {
    let mut doc: Value = serde_json::from_str(AUTOMATIC).unwrap();
    doc["Defaults"]["Retry"][0]["Backoff"] = "R.delay".into();
    let proof = project(&doc.to_string());
    assert!(proof.manifest["states"][0]["policy"]["automatic"].is_null());
    assert_eq!(
        proof.manifest["unsupported"][0]["pointer"],
        "/Defaults/Retry/0/Backoff"
    );
    assert!(!checks(&proof).contains(&"ReachAutomatic"));
    doc["Defaults"] = "R.policy".into();
    doc["States"]["Send"]["TimeoutMillis"] = json!(234);
    let proof = project(&doc.to_string());
    assert_eq!(proof.manifest["unsupported"][0]["pointer"], "/Defaults");
    assert_eq!(proof.manifest["states"][0]["policy"]["timeoutMillis"], 234);
    assert!(proof.manifest["states"][0]["policy"]["callTimeoutMillis"].is_null());
    let recipes = project(include_str!("fixtures/recipes.takt.json"));
    assert!(!checks(&recipes).contains(&"ReachAtExpiry"));
    assert!(checks(&recipes).contains(&"ReachAutomatic"));
    assert!(
        recipes.manifest["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| {
                entry["pointer"] == "/States/Native/Call/Request"
                    && entry["binding"]
                        == "crate::workflows::delivery::operations::Operations::request"
            })
    );
    let local = project(include_str!("fixtures/controls.takt.json"));
    assert!(checks(&local).is_empty());
    assert_eq!(local.manifest["unsupported"][0]["pointer"], "/States");
}

#[test]
fn source_order_and_json_pointers_survive_tla_encoding() {
    let mut doc: Value = serde_json::from_str(MANUAL).unwrap();
    let name = "送/~\"%";
    doc["StartAt"] = name.into();
    doc["States"] = json!({"Done":doc["States"]["Done"], (name):doc["States"]["Send"]});
    let proof = project(&doc.to_string());
    assert_ne!(
        proof.manifest["workflow"]["signature"],
        project(MANUAL).manifest["workflow"]["signature"]
    );
    assert_eq!(proof.manifest["states"][1]["id"], 1);
    assert_eq!(proof.manifest["states"][1]["edges"][0]["target"], 0);
    assert!(
        proof
            .module
            .contains("id |-> 1, name |-> \"%E9%80%81/~%22%25\"")
    );
    assert!(
        proof.manifest["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| {
                item["state"] == name && item["pointer"] == "/States/送~1~0\"%/Operation"
            })
    );
}

#[test]
fn rust_and_proof_reject_the_same_target_errors() {
    let mut doc: Value = serde_json::from_str(AUTOMATIC).unwrap();
    doc["Defaults"]["Retry"][0]["Backoff"]["MaxRetries"] = json!(u64::from(u32::MAX) + 1);
    let source = doc.to_string();
    let workflow = Workflow::new(DOCUMENT, &source);
    let error = workflow.generate().unwrap_err().error;
    assert_eq!(workflow.proof().unwrap_err().error, error);
}
