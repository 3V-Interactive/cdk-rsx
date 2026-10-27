#![feature(arbitrary_self_types_pointers)]
#[test]
fn rustc_checks_real_owned_carriers_and_generated_connections() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/valid.rs");
    tests.pass("tests/ui/module_remote_plan.rs");
    tests.pass("tests/ui/module_dispatch_plan.rs");
    tests.compile_fail("tests/ui/module_remote_plan_mismatch.rs");
    tests.compile_fail("tests/ui/module_dispatch_plan_mismatch.rs");
    tests.pass("tests/ui/reused_remote_carrier.rs");
    tests.compile_fail("tests/ui/reused_remote_carrier_mismatch.rs");
    tests.pass("tests/ui/reused_carrier.rs");
    tests.compile_fail("tests/ui/reused_carrier_mismatch.rs");
    tests.compile_fail("tests/ui/carrier_extra.rs");
    tests.compile_fail("tests/ui/memory_contract.rs");
    tests.compile_fail("tests/ui/incompatible_edge.rs");
    tests.compile_fail("tests/ui/handler_scope_escape.rs");
    tests.compile_fail("tests/ui/participant_safety.rs");
}
