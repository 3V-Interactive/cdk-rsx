#![feature(arbitrary_self_types_pointers)]
use cdk_rsx_takt_generator::{OperationPorts, RustBindings, generate};
use std::collections::BTreeMap;
#[test]
fn all_seven_json_graphs_generate_heap_definitions_and_exact_source_maps() {
    for name in [
        "local",
        "parallel",
        "sequence",
        "scheduled",
        "child",
        "fanout",
        "relay",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../bench/fourcans/src/workflows")
            .join(name)
            .join(format!("{name}.takt.json"));
        let source = std::fs::read_to_string(path).unwrap();
        let modules = [
            ("M", format!("crate::workflows::{name}::data")),
            ("R", format!("crate::workflows::{name}::rules")),
            ("O", format!("crate::workflows::{name}::operations")),
        ]
        .into_iter()
        .map(|(k, v)| (k.into(), v))
        .collect();
        let operation_ports = match name {
            "parallel" | "fanout" => BTreeMap::from([(
                "ops.branch".into(),
                OperationPorts {
                    input: "Branch".into(),
                    output: "Reply".into(),
                },
            )]),
            "relay" => BTreeMap::from([(
                "ops.branch".into(),
                OperationPorts {
                    input: "Branch".into(),
                    output: "Request".into(),
                },
            )]),
            _ => BTreeMap::new(),
        };
        let bindings = RustBindings {
            modules,
            operation_ports,
        };
        let first = generate(&source, &bindings).unwrap();
        let second = generate(&source, &bindings).unwrap();
        assert_eq!(first.code, second.code);
        assert_eq!(first.source_map.len(), first.code.lines().count());
        assert!(
            first
                .code
                .contains("pub type Engine = flow::Engine<Progress,Error>")
        );
        for forbidden in [
            "cdk_rsx_store::StoreWrite",
            "migration::",
            "MemoryHandle",
            "Persistent",
            "Native",
        ] {
            assert!(!first.code.contains(forbidden), "{name}: {forbidden}");
        }
        let graph: serde_json::Value = serde_json::from_str(&source).unwrap();
        for state in graph["States"].as_object().unwrap().keys() {
            assert!(
                first
                    .source_map
                    .iter()
                    .any(|line| line.path == format!("/States/{state}")),
                "missing {state}"
            );
        }
        if name == "child" {
            assert!(first.code.contains("fn next_event"));
            assert!(first.code.contains("flow::coordination::Coordination"));
        }
        if name == "scheduled" {
            assert!(first.code.contains("flow::coordination::Receiver"));
        }
    }
}
