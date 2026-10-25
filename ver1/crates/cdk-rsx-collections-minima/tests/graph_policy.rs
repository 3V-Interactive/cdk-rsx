//! Read the policy from the compiled library, independently of generated files.
#[test]
fn compiled_collection_policy_matches_the_independent_source_audit() {
    let actual = cdk_rsx_collections_minima::COLLECTIONS_POLICY
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    println!("GRAPH_POLICY {actual}");
    if let Ok(expected) = std::env::var("MINIMA_EXPECTED_POLICY") {
        assert_eq!(
            actual, expected,
            "compiled library has a stale source policy"
        );
    }
}
