#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("fixtures/domain.rs");
fixture_memory!(u64;);
mod generated {
    include!("fixtures/state-names.rs");
}

#[test]
fn arbitrary_state_names_compile_without_identifier_collisions() {
    assert_eq!(generated::NODES[0].id, 0); // Unicode
    assert_eq!(generated::NODES[1].id, 1); // Foo and foo would collide
    assert_eq!(generated::NODES[2].id, 2);
    assert_eq!(generated::NODES[3].id, 3); // self cannot be a raw identifier
    assert_eq!(generated::NODES[4].id, 4); // n0 is reserved for index fallback
    assert_eq!(generated::NODES[5].id, 5); // spaces
    assert_eq!(generated::NODES[6].id, 6);
    assert_eq!(generated::NODES[7].id, 7);
    assert_eq!(generated::NODES[8].id, 8);
    assert_eq!(generated::NODES[9].id, 9);
    assert_eq!(generated::NODES[10].id, 10);
    assert_eq!(generated::NODES[11].id, 11);
    assert_eq!(
        generated::NODES
            .iter()
            .map(|node| node.name)
            .collect::<Vec<_>>(),
        [
            "开始",
            "Foo",
            "foo",
            "self",
            "n0",
            "with spaces",
            "type",
            "lower",
            "大小",
            "async",
            "crate",
            "9zero"
        ]
    );
    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    let output =
        cdk_rsx_takt_generator::generate(include_str!("fixtures/state-names.takt.json"), &bindings)
            .unwrap();
    assert_eq!(output.code, include_str!("fixtures/state-names.rs"));
    assert!(
        output
            .source_map
            .iter()
            .any(|line| line.path == "/States/开始")
    );
}
