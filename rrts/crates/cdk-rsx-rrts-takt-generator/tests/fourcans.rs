//! Authoring coverage for the seven current persistent Fourcans graphs.
//! Their actual generated connections also compile in the Fourcans application;
//! this test checks deterministic output, origins and library-owned boundaries.
#![feature(arbitrary_self_types_pointers)]
use cdk_rsx_takt_generator::{OperationPorts, RustBindings, generate};
use std::collections::BTreeMap;
#[test]
fn all_seven_json_graphs_generate_deterministic_typed_definitions_and_source_maps() {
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
        assert_eq!(
            first.source_map.iter().map(|line| (line.line, &line.path)).collect::<Vec<_>>(),
            second.source_map.iter().map(|line| (line.line, &line.path)).collect::<Vec<_>>(),
            "{name}: generation must preserve source origins too",
        );
        let lines = first.code.lines().collect::<Vec<_>>();
        assert_eq!(first.source_map.len(), lines.len());
        for (index, origin) in first.source_map.iter().enumerate() {
            assert_eq!(origin.line, index + 1, "{name}: source map lines are one-based and contiguous");
        }
        assert!(first.code.contains("use cdk_rsx_takt::{self as flow"));
        assert!(
            first
                .code
                .contains("pub type Engine = flow::Engine<Progress,Error>")
        );
        // The graph delegates durable state and installation to the library.
        // Cold typed migration references belong here; manual storage owners do not.
        for forbidden in [
            "cdk_rsx_store::StoreWrite",
            "MemoryHandle",
            "struct Persistent",
            "enum Persistent",
            "type Persistent",
            "flow::memory::evolve(",
        ] {
            assert!(!first.code.contains(forbidden), "{name}: {forbidden}");
        }
        let graph: serde_json::Value = serde_json::from_str(&source).unwrap();
        let memory = graph["Types"]["Memory"].as_str().unwrap().replace('.', "::");
        let witness = format!("check_memory(value:{memory}) -> flow::memory::current::Workflow<Progress,Error>");
        assert!(first.source_map.iter().any(|origin|
            origin.path == "/Types/Memory" && lines[origin.line - 1].contains(&witness)),
            "{name}: the selected memory carrier needs a compiler witness");
        let states = graph["States"].as_object().unwrap();
        assert_eq!(lines.iter().filter(|line| line.contains("flow::migration::Node::from_compiled(")).count(), states.len());
        for (id, (state, node)) in states.iter().enumerate() {
            let path = format!("/States/{}", state.replace('~', "~0").replace('/', "~1"));
            let reference = format!("flow::migration::Node::from_compiled({id},ports::");
            let compiled = first.source_map.iter().find_map(|origin|
                (origin.path == path && lines[origin.line - 1].contains(&reference))
                    .then_some(lines[origin.line - 1]))
                .unwrap_or_else(|| panic!("{name}: missing typed reference for {state}"));
            let shape = match node["Type"].as_str().unwrap() {
                "Local" | "ScheduleWorkflow" => "Local",
                "Remote" => "Remote",
                "AwaitEvent" => "Await",
                "Wait" => "Wait",
                "Parallel" => "Parallel",
                _ => "Plain",
            };
            assert!(compiled.contains(&format!("flow::migration::Shape::{shape}")),
                "{name}: wrong compiled shape for {state}");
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
