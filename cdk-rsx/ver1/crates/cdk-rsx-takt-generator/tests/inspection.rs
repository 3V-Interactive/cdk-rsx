#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("fixtures/domain.rs");
fixture_memory!(u64;);
mod generated {
    include!("fixtures/inspection.rs");
}
use cdk_rsx_takt::inspector::{EdgeKind, ExecutionMode, Kind, Profile};
#[test]
fn query_profile_has_the_compiled_definition_signature() {
    use cdk_rsx_takt::Definition;
    assert_eq!(
        <generated::Profile as Profile<memory::Progress, memory::Error>>::SIGNATURE,
        <generated::Workflow<operations::Operations> as Definition>::SIGNATURE
    );
}
#[test]
fn graph_export_preserves_source_control_and_branch_metadata() {
    let graph = generated::profile().graph().unwrap();
    assert_eq!(graph.states.len(), 12);
    assert_eq!(graph.edges.len(), 14);
    assert_eq!(graph.states[0].stableId, "Prepare");
    assert!(matches!(graph.states[0].kind, Kind::Pass(_)));
    assert!(matches!(
        graph.states[1].execution,
        Some(ExecutionMode::Local)
    ));
    let Kind::Task(task) = &graph.states[1].kind else {
        panic!("Local is a task")
    };
    assert_eq!(task.catch_.len(), 1);
    assert_eq!(task.catch_[0].try_to_u64(), Some(11));
    assert!(matches!(graph.states[2].kind, Kind::Select(_)));
    assert!(matches!(graph.states[3].kind, Kind::Wait(_)));
    let Kind::Parallel(parallel) = &graph.states[4].kind else {
        panic!("parallel")
    };
    assert_eq!(
        parallel
            .branches
            .iter()
            .map(|value| value.try_to_u64().unwrap())
            .collect::<Vec<_>>(),
        [5, 7]
    );
    assert!(
        matches!(graph.states[9].kind, Kind::Wait(_)),
        "event wait uses source Wait descriptor"
    );
    let joins = graph
        .edges
        .iter()
        .filter(|edge| matches!(edge.kind, EdgeKind::Join))
        .map(|edge| {
            (
                edge.from.try_to_u64().unwrap(),
                edge.to.try_to_u64().unwrap(),
                edge.order.try_to_u64().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(joins, [(6, 4, 0), (8, 4, 1)]);
}
#[test]
fn graph_fixture_is_reproducible() {
    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    let generated =
        cdk_rsx_takt_generator::generate(include_str!("fixtures/inspection.takt.json"), &bindings)
            .unwrap();
    assert_eq!(generated.code, include_str!("fixtures/inspection.rs"));
}

#[test]
fn graph_edge_order_matches_source_recursive_inspection() {
    use serde_json::json;
    let mut doc: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/inspection.takt.json")).unwrap();
    doc["States"]["BranchOne"] = json!({"Type":"Local","Input":"First","Output":"Second","Handler":"ops.branch","Capabilities":["State"],"Next":"ReturnOne","Catch":[{"When":"R.all","Map":"R.failure","Next":"BranchError"}]});
    doc["States"]["BranchError"] = json!({"Type":"Fail","Input":"Failure","Error":"R.error"});
    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    let generated = cdk_rsx_takt_generator::generate(&doc.to_string(), &bindings).unwrap();
    let edges = generated
        .code
        .lines()
        .filter(|line| line.starts_with("edges.push"))
        .collect::<Vec<_>>();
    let branches = edges
        .iter()
        .filter(|line| line.contains("from:4u32"))
        .collect::<Vec<_>>();
    assert!(branches[0].contains("EdgeKind::Success"));
    assert!(branches[1].contains("EdgeKind::Branch"));
    assert!(branches[2].contains("EdgeKind::Branch"));
    assert_eq!(branches.len(), 3);
    let returns = edges
        .iter()
        .filter(|line| line.contains("EdgeKind::Join") && line.contains("order:0u32"))
        .collect::<Vec<_>>();
    assert_eq!(returns.len(), 3);
    assert!(returns[0].contains("from:5u32"), "task failure return");
    assert!(returns[1].contains("from:6u32"), "successor before catch");
    assert!(returns[2].contains("from:12u32"), "catch terminal return");
}
