#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("../fixtures/reused-remote-domain.rs");
reused_remote_memory!(u64);

fn main() {
    use cdk_rsx_takt::{Context, Definition, Key, Known, Reply, Step};
    use std::{cell::RefCell, rc::Rc, task};

    let workflow = generated::Workflow::new(operations::Operations);
    let context = Context {
        key: Key::default(),
        attempt: 0,
        now: 10,
        call_timeout_millis: 10000,
        next_event: None,
    };
    let Step::Handler { next: Some(second) } =
        workflow.step(generated::START, &memory::Progress::Request(1), &context)
    else {
        panic!("first remote node must enter its handler")
    };

    // This node declares Result but its next node accepts Request. Their payload
    // types may be equal, and the generated bridge must check both declarations.
    let output = Rc::new(RefCell::new(None));
    let sink = output.clone();
    let mut future = workflow
        .handler(
            second,
            memory::Progress::Request(2),
            context,
            Rc::new(move |reply| *sink.borrow_mut() = Some(reply)),
        )
        .unwrap();
    let mut task_context = task::Context::from_waker(task::Waker::noop());
    assert!(future.as_mut().poll(&mut task_context).is_ready());
    assert!(matches!(
        *output.borrow(),
        Some(Reply::Resolved(Known::Ok(memory::Progress::Request(3))))
    ));
}
