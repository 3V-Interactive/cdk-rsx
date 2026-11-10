#[test]
fn payload_types_come_from_the_selected_enum() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/concrete.rs");
    tests.pass("tests/ui/generic.rs");
    tests.pass("tests/ui/raw_names.rs");
    tests.pass("tests/ui/private_owner.rs");
    tests.compile_fail("tests/ui/not_enum.rs");
    tests.compile_fail("tests/ui/empty.rs");
    tests.compile_fail("tests/ui/invalid_stages.rs");
    tests.compile_fail("tests/ui/missing_stage.rs");
    tests.compile_fail("tests/ui/wrong_payload.rs");
    tests.compile_fail("tests/ui/extra_stage.rs");
}
