#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables, non_upper_case_globals)]
include!("../fixtures/module-plan-domain.rs");
// ActionType and every stored stage remain u64. The free planner returns u32
// and the generic submit accepts it; only the declared plan check rejects it.
module_plan_memory!(u32);
mod generated {
    include!("../fixtures/module-dispatch-plan.rs");
}
impl generated::Bindings for operations::Operations {
    type DispatchError0 = bool;
}
fn main() {}
