#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/reused-domain.rs");
reused_memory!(u64);

fn main() {
    use cdk_rsx_takt::{Context, Definition, Key, Known, Step};
    let workflow = generated::Workflow::new(operations::Operations);
    let context = Context {
        key: Key::default(),
        attempt: 0,
        now: 10,
        call_timeout_millis: 10000,
        next_event: None,
    };
    let Step::Local {
        reply: Known::Ok(result @ memory::Progress::Result(2)),
        next: Some(second),
    } = workflow.step(generated::START, &memory::Progress::Request(1), &context)
    else {
        panic!("first reuse must produce its declared Result stage")
    };
    let Step::Local {
        reply: Known::Ok(request @ memory::Progress::Request(3)),
        next: Some(done),
    } = workflow.step(second, &result, &context)
    else {
        panic!("second reuse must produce its declared Request stage")
    };
    assert!(matches!(
        workflow.step(done, &request, &context),
        Step::Succeed(memory::Progress::Request(3))
    ));
}
