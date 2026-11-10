#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables, non_upper_case_globals)]
include!("../fixtures/module-plan-domain.rs");
module_plan_memory!(u64);
mod generated {
    include!("../fixtures/module-dispatch-plan.rs");
}
impl generated::Bindings for operations::Operations {
    type DispatchError0 = bool;
}
fn main() {
    use cdk_rsx_takt::{Definition, Known, Step};
    let workflow = generated::Workflow::new(operations::Operations);
    assert!(matches!(
        workflow.step(generated::START, &memory::Progress::Request(7), &context()),
        Step::Local {
            reply: Known::Ok(memory::Progress::Result(107)),
            next: Some(1)
        }
    ));
}
