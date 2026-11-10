#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/domain.rs");
fixture_memory!(u64;);
mod generated {
    include!("../fixtures/controls.rs");
}
fn main() {
    use cdk_rsx_takt::{Context, Definition, Key, Step};
    let workflow = generated::Workflow::new(operations::Operations);
    let context = Context {
        key: Key::default(),
        attempt: 0,
        now: 10,
        call_timeout_millis: 10000,
        next_event: None,
    };
    assert!(matches!(
        workflow.step(0, &memory::Progress::Start(1), &context),
        Step::Next {
            node: 1,
            data: memory::Progress::Intermediate(2)
        }
    ));
}
