#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables, non_upper_case_globals)]
include!("../fixtures/module-plan-domain.rs");
// Endpoint/RequestType and every stored stage remain u64. Only the free
// request planner returns u32; generic encoding must not hide that mismatch.
module_plan_memory!(u32);
mod generated {
    include!("../fixtures/module-remote-plan.rs");
}
fn main() {}
