use cdk_rsx_wire::{Registry, WireType, typescript::validate_payload_schema};
use serde_json::{Value, json};

struct First;
struct Copy;
struct Changed;
fn record(name: &str, value: Value) -> Value {
    json!({"k":"record","fields":[{"name":name,"value":value}]})
}
fn register<T>(registry: &mut Registry, schema: Value) -> Value {
    registry.define::<T>(|_| schema)
}

#[test]
fn exact_definitions_share_existing_refs_and_preserve_payload_names() {
    let mut registry = Registry::default();
    let schema = record("number", json!({"k":"u","bits":64}));
    let first = register::<First>(&mut registry, schema.clone());
    let copy = register::<Copy>(&mut registry, schema.clone());
    registry.types.insert("PublicPayload".into(), copy.clone());
    let mut roots = [json!({"k":"tuple","items":[first.clone(),copy]})];
    registry.deduplicate(&mut roots);
    assert_eq!(registry.types.len(), 2);
    assert_eq!(registry.types["Type0"], schema);
    assert_eq!(registry.types["PublicPayload"], first);
    assert_eq!(roots[0]["items"][0], roots[0]["items"][1]);
    // Reuse after finalization refers directly to the retained definition.
    assert_eq!(
        registry.define::<Copy>(|_| panic!("already defined")),
        first
    );
    validate_payload_schema(&registry.types, &roots[0]).unwrap();
}

#[test]
fn every_metadata_property_and_order_prevents_accidental_merging() {
    let original = record("amount", json!({"k":"u","bits":64,"max":10}));
    let variants = [
        record("renamed", json!({"k":"u","bits":64,"max":10})),
        record("amount", json!({"k":"u","bits":32,"max":10})),
        record("amount", json!({"k":"u","bits":64,"max":11})),
        record(
            "amount",
            json!({"k":"u","bits":64,"max":10,"check":"other"}),
        ),
        {
            let mut s = original.clone();
            s["docs"] = json!("different documentation");
            s
        },
        {
            let mut s = original.clone();
            s["extra"] = json!({"k":"ref","name":"Type0"});
            s
        },
        json!({"k":"record","fields":[{"name":"b","value":{"k":"bool"}},{"name":"a","value":{"k":"bool"}}]}),
        json!({"k":"enum","variants":[{"name":"A","id":0,"value":{"k":"unit"}}]}),
        json!({"k":"enum","variants":[{"name":"B","id":0,"value":{"k":"unit"}}]}),
    ];
    for changed in variants {
        let mut registry = Registry::default();
        register::<First>(&mut registry, original.clone());
        register::<Changed>(&mut registry, changed.clone());
        registry.deduplicate(std::iter::empty());
        assert_eq!(registry.types.len(), 2);
        assert_eq!(registry.types["Type1"], changed);
    }
    for (a, b) in [
        (
            json!({"k":"tuple","items":[{"k":"u","bits":8},{"k":"bool"}]}),
            json!({"k":"tuple","items":[{"k":"bool"},{"k":"u","bits":8}]}),
        ),
        (
            json!({"k":"record","fields":[{"name":"a","value":{"k":"unit"}},{"name":"b","value":{"k":"unit"}}]}),
            json!({"k":"record","fields":[{"name":"b","value":{"k":"unit"}},{"name":"a","value":{"k":"unit"}}]}),
        ),
    ] {
        let mut registry = Registry::default();
        register::<First>(&mut registry, a);
        register::<Changed>(&mut registry, b);
        registry.deduplicate(std::iter::empty());
        assert_eq!(registry.types.len(), 2);
    }
}

#[test]
fn schema_children_rewrite_without_interpreting_extension_metadata() {
    let mut registry = Registry::default();
    register::<First>(&mut registry, json!({"k":"bool"}));
    register::<Copy>(&mut registry, json!({"k":"bool"}));
    let mut roots = [
        json!({"k":"record","fields":[{"name":"item","value":{"k":"option","item":{"k":"ref","name":"Type1"}}}],"extra":{"k":"ref","name":"Type1"}}),
    ];
    registry.deduplicate(&mut roots);
    assert_eq!(roots[0]["fields"][0]["value"]["item"]["name"], "Type0");
    assert_eq!(roots[0]["extra"]["name"], "Type1");
}

#[derive(WireType)]
#[allow(dead_code)]
struct Tree {
    children: Vec<Tree>,
}
#[derive(WireType)]
#[allow(dead_code)]
struct OtherTree {
    children: Vec<OtherTree>,
}
#[test]
fn recursive_records_stay_finite_and_distinct_self_cycles_are_not_inferred_equal() {
    let mut registry = Registry::default();
    let mut roots = [
        Tree::wire_type(&mut registry),
        OtherTree::wire_type(&mut registry),
    ];
    registry.deduplicate(&mut roots);
    assert_eq!(registry.types.len(), 2);
    assert_ne!(roots[0], roots[1]);
    for root in &roots {
        validate_payload_schema(&registry.types, root).unwrap();
    }
}

#[test]
fn reference_only_cycles_still_reject_after_compaction() {
    let mut registry = Registry::default();
    let mut roots = [
        register::<First>(&mut registry, json!({"k":"ref","name":"Type1"})),
        register::<Copy>(&mut registry, json!({"k":"ref","name":"Type0"})),
    ];
    registry.deduplicate(&mut roots);
    assert!(validate_payload_schema(&registry.types, &roots[0]).is_err());
}

#[test]
fn explicit_payloads_remain_even_when_their_definitions_are_identical() {
    let mut registry = Registry::default();
    for i in 0..11 {
        registry
            .types
            .insert(format!("Payload{i}"), json!({"k":"u","bits":8}));
    }
    let mut roots = [
        register::<First>(&mut registry, json!({"k":"bool"})),
        register::<Copy>(&mut registry, json!({"k":"bool"})),
    ];
    registry.deduplicate(&mut roots);
    assert_eq!(registry.types.len(), 12); // Explicit aliases are retained.
    assert_eq!(roots[0], roots[1]);
    assert_eq!(roots[0]["name"], "Type0");
}

#[test]
fn one_pass_preserves_parent_distinctions_instead_of_inferring_graph_equivalence() {
    struct Parent;
    struct OtherParent;
    let mut registry = Registry::default();
    register::<First>(&mut registry, json!({"k":"bool"}));
    register::<Copy>(&mut registry, json!({"k":"bool"}));
    register::<Parent>(
        &mut registry,
        record("item", json!({"k":"ref","name":"Type0"})),
    );
    register::<OtherParent>(
        &mut registry,
        record("item", json!({"k":"ref","name":"Type1"})),
    );
    registry.deduplicate(std::iter::empty());
    assert_eq!(registry.types.len(), 3);
    assert_eq!(registry.types["Type2"], registry.types["Type3"]);
}

#[test]
fn earliest_numeric_registration_wins_over_lexical_order() {
    let mut registry = Registry::default();
    macro_rules! add { ($($n:literal),*) => {$(register::<[();$n]>(&mut registry,json!({"k":"u","bits":64,"max":$n}));)*} }
    add!(0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
    let mut roots = [register::<[(); 10]>(
        &mut registry,
        json!({"k":"u","bits":64,"max":2}),
    )];
    registry.deduplicate(&mut roots);
    assert_eq!(roots[0]["name"], "Type2");
    assert!(registry.types.contains_key("Type2"));
    assert!(!registry.types.contains_key("Type10"));
}
