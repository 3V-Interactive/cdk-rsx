#![feature(arbitrary_self_types_pointers)]
use cdk_rsx_takt_generator::{check, generated_name, parse};
use serde_json::{Value, json};
use std::path::Path;

#[test]
fn adapted_validation_corpus() {
    let corpus: Value =
        serde_json::from_str(include_str!("fixtures/adapted-validation.json")).unwrap();
    for (index, case) in corpus["cases"].as_array().unwrap().iter().enumerate() {
        let result = check(case["source"].as_str().unwrap());
        assert_eq!(
            result.is_ok(),
            case["valid"].as_bool().unwrap(),
            "case {index} {}: {result:?}",
            case["name"]
        );
    }
}

#[test]
fn strict_json_and_duplicate_decoded_keys() {
    for source in [
        "{\"a\":1,}",
        "{/*x*/\"a\":1}",
        "{} {}",
        "",
        "{\"a\":1,\"a\":2}",
        "{\"name\":1,\"na\\u006de\":2}",
        "{\"a\":[{\"b/c~d\":1,\"b/c~d\":2}]}",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
    let duplicate = parse("{\"a\":[{\"b/c~d\":1,\"b/c~d\":2}]}").unwrap_err();
    assert!(duplicate.to_string().contains("/a/0/b~1c~0d"));
    assert_eq!(
        parse("{\"a\":[1,true,null,\"ok\"]}").unwrap(),
        json!({"a":[1,true,null,"ok"]})
    );
}

#[test]
fn exact_workflow_filename_contract() {
    for name in ["purchase", "purchase-v2", "purchase.v2", "purchase_v2"] {
        assert_eq!(
            generated_name(Path::new(&format!("dir/{name}.takt.json"))).unwrap(),
            name
        );
    }
    for name in [
        "purchase.json",
        ".takt.json",
        "purchase.takt.JSON",
        "purchase.TAKT.json",
        "purchase.takt.json.bak",
        "purchase",
    ] {
        assert!(generated_name(Path::new(name)).is_err());
    }
}

#[test]
fn adapted_upstream_workflows_use_the_current_authoring_contract() {
    let corpus: Value =
        serde_json::from_str(include_str!("fixtures/adapted-projects.json")).unwrap();
    for document in corpus["documents"].as_array().unwrap() {
        let result = check(document["source"].as_str().unwrap());
        assert!(result.is_ok(), "{}: {result:?}", document["path"]);
    }
}

#[test]
fn parallel_branch_entries_respect_ownership() {
    let mut graph = json!({
        "FormatVersion": 1,
        "Workflow": {"Id": "fixture.branch.ownership", "Version": 1},
        "Modules": {"M": "./Memory", "R": "./Rules", "O": "./Operations"},
        "Types": {"Data": "M.Progress", "Error": "M.Error", "Memory": "M.Memory", "Operations": "O.Operations"},
        "Progress": ["Input", "First", "Second"],
        "StartAt": "Outer",
        "States": {
            "Outer": {
                "Type": "Parallel", "Input": "Input", "Next": "Done",
                "Branches": [{"StartAt": "Inner", "Result": "First", "Merge": "R.first"}]
            },
            "Inner": {
                "Type": "Parallel", "Input": "Input", "Next": "OuterResult",
                "Branches": [{"StartAt": "InnerResult", "Result": "Second", "Merge": "R.second"}]
            },
            "OuterResult": {"Type": "Succeed", "Input": "Input"},
            "InnerResult": {"Type": "Succeed", "Input": "Input"},
            "Done": {"Type": "Succeed", "Input": "Input"}
        }
    });
    check(&graph.to_string()).expect("nested parallel branches have distinct owners");

    let states = &mut graph["States"];
    states["Outer"]["Next"] = json!("Inner");
    states["Outer"]["Branches"][0]["StartAt"] = json!("OuterResult");
    states["Inner"]["Next"] = json!("Done");
    check(&graph.to_string()).expect("sequential parallel branches can be disjoint");

    let states = &mut graph["States"];
    states["Inner"]["Branches"][0]["StartAt"] = json!("OuterResult");
    states
        .as_object_mut()
        .unwrap()
        .shift_remove("InnerResult")
        .unwrap();
    let error = check(&graph.to_string()).unwrap_err();
    assert!(
        error.0.iter().any(
            |diagnostic| diagnostic.path == "/States/Inner/Branches/0/StartAt"
                && diagnostic.message.contains("isolated branch of Outer")
        ),
        "{error}"
    );
}

#[test]
fn target_bindings_reject_undeclared_modules() {
    let source = include_str!("fixtures/remote.takt.json");
    let mut bindings: cdk_rsx_takt_generator::RustBindings =
        serde_json::from_str(include_str!("fixtures/remote-bindings.json")).unwrap();
    bindings
        .modules
        .insert("Unused".into(), "crate::typo".into());
    assert!(
        cdk_rsx_takt_generator::generate(source, &bindings)
            .unwrap_err()
            .to_string()
            .contains("does not name a declared module")
    );
}

#[test]
fn payload_bounds_reject_scoped_operation_callbacks_at_build_time() {
    let bindings = serde_json::from_str(include_str!("fixtures/remote-bindings.json")).unwrap();
    for field in ["DataBytes", "ErrorBytes"] {
        let mut document = parse(include_str!("fixtures/policy.takt.json")).unwrap();
        document["Storage"][field] = json!("ops.size");
        assert!(
            check(&document.to_string()).is_ok(),
            "the graph is language-neutral"
        );
        let error = cdk_rsx_takt_generator::generate(&document.to_string(), &bindings).unwrap_err();
        assert!(
            error
                .0
                .iter()
                .any(|diagnostic| diagnostic.path == format!("/Storage/{field}")
                    && diagnostic.message.contains("pure module functions")),
            "{error}"
        );
    }
}

#[test]
fn definition_fingerprint_tracks_semantic_graph_and_target_binding_changes() {
    use cdk_rsx_takt_generator::{RustBindings, generate};
    let bindings: RustBindings =
        serde_json::from_str(include_str!("fixtures/remote-bindings.json")).unwrap();
    let original: Value = parse(include_str!("fixtures/remote.takt.json")).unwrap();
    let signature = |document: &Value, bindings: &RustBindings| {
        generate(&serde_json::to_string(document).unwrap(), bindings)
            .unwrap()
            .code
            .lines()
            .find(|line| line.starts_with("const SIGNATURE:"))
            .unwrap()
            .to_owned()
    };
    let expected = signature(&original, &bindings);
    let formatted = generate(&serde_json::to_string_pretty(&original).unwrap(), &bindings).unwrap();
    assert!(formatted.code.contains(&expected));
    let mut reordered = original.clone();
    let workflow = reordered["Workflow"].as_object_mut().unwrap();
    let id = workflow.shift_remove("Id").unwrap();
    workflow.insert("Id".into(), id);
    assert_eq!(
        signature(&reordered, &bindings),
        expected,
        "non-ID property ordering is not semantic"
    );
    let states = reordered["States"].as_object_mut().unwrap();
    let first = states.shift_remove("Send").unwrap();
    states.insert("Send".into(), first);
    assert_ne!(
        signature(&reordered, &bindings),
        expected,
        "state order assigns installed node IDs"
    );
    let mut policy = original.clone();
    policy["States"]["Send"]["TimeoutMillis"] = json!(9000);
    assert_ne!(signature(&policy, &bindings), expected);
    let mut target = bindings.clone();
    target.modules.insert("M".into(), "crate::v2".into());
    assert_ne!(
        signature(&original, &target),
        expected,
        "frozen target carrier path is part of contract"
    );
}

#[test]
fn integer_spellings_generate_the_same_retry_policy() {
    let source = include_str!("fixtures/controls.takt.json")
        .replace("\"MaxRetries\": 3", "\"MaxRetries\": 0");
    let alternative = source
        .replace("\"MaxRetries\": 0", "\"MaxRetries\": 0.0")
        .replace("\"MaxDelayMillis\": 100", "\"MaxDelayMillis\": 1e2")
        .replace("\"Version\": 1", "\"Version\": 1.0");
    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    let generate = |s| cdk_rsx_takt_generator::generate(s, &bindings).unwrap().code;
    assert_eq!(generate(&alternative), generate(&source));
    assert!(check(&alternative.replace("\"MaxRetries\": 0.0", "\"MaxRetries\": 0.5")).is_err());
}
