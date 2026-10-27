#![feature(arbitrary_self_types_pointers)]
use cdk_rsx_takt_generator::{check, generated_name, parse};
use serde_json::{Value, json};
use std::path::Path;

#[test]
fn source_validation_corpus() {
    let corpus: Value =
        serde_json::from_str(include_str!("fixtures/source-validation.json")).unwrap();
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
fn all_registered_source_workflows_remain_valid_format_one() {
    let corpus: Value =
        serde_json::from_str(include_str!("fixtures/source-projects.json")).unwrap();
    for document in corpus["documents"].as_array().unwrap() {
        let result = check(document["source"].as_str().unwrap());
        assert!(result.is_ok(), "{}: {result:?}", document["path"]);
    }
}

#[test]
fn target_bindings_reject_unused_ports() {
    let source = include_str!("fixtures/remote.takt.json");
    let mut bindings: cdk_rsx_takt_generator::RustBindings =
        serde_json::from_str(include_str!("fixtures/remote-bindings.json")).unwrap();
    bindings.operation_ports.insert(
        "ops.typo".into(),
        cdk_rsx_takt_generator::OperationPorts {
            input: "Request".into(),
            output: "Result".into(),
        },
    );
    assert!(
        cdk_rsx_takt_generator::generate(source, &bindings)
            .unwrap_err()
            .to_string()
            .contains("unused Rust operation_ports")
    );
}

#[test]
fn payload_bounds_reject_scoped_operation_callbacks_at_build_time() {
    let bindings = serde_json::from_str(include_str!("fixtures/remote-bindings.json")).unwrap();
    for field in ["DataBytes", "ErrorBytes"] {
        let mut document = parse(include_str!("fixtures/policy.takt.json")).unwrap();
        document["Storage"][field] = json!("ops.size");
        assert!(check(&document.to_string()).is_ok(), "the graph is language-neutral");
        let error = cdk_rsx_takt_generator::generate(&document.to_string(), &bindings).unwrap_err();
        assert!(error.0.iter().any(|diagnostic|
            diagnostic.path == format!("/Storage/{field}")
                && diagnostic.message.contains("pure module functions")), "{error}");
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
    // Independent @noble/hashes 1.8.0 BLAKE3 vector for the frozen 888-byte frame.
    assert_eq!(
        expected,
        "const SIGNATURE:Option<[u8;32]>=Some([126, 24, 39, 53, 105, 248, 163, 58, 126, 206, 222, 7, 62, 229, 233, 249, 155, 128, 144, 160, 162, 254, 109, 24, 2, 198, 117, 200, 221, 229, 67, 69]);"
    );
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
