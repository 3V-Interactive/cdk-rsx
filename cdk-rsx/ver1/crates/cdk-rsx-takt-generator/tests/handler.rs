#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
include!("fixtures/handler-domain.rs");
use cdk_rsx_takt::{self as flow, Definition};
use std::{
    cell::RefCell,
    future::Future,
    rc::Rc,
    task::{Context, Poll, Waker},
};
struct Operations<'a>(&'a u64);
impl generated::Bindings for Operations<'_> {
    fn send(
        &self,
        context: flow::Context,
        value: u64,
    ) -> impl Future<Output = flow::Reply<u64, memory::Error>> + 'static {
        let adjustment = *self.0;
        async move {
            if value == 0 {
                flow::Reply::Unknown
            } else {
                flow::Reply::Resolved(flow::Known::Ok(value + adjustment + context.attempt as u64))
            }
        }
    }
}
fn context() -> flow::Context {
    flow::Context {
        key: flow::Key::default(),
        attempt: 2,
        now: 0,
        call_timeout_millis: 1000,
        next_event: None,
    }
}
#[test]
fn handler_is_owned_outside_the_scope_and_repacks_authoritative_reply() {
    let output = Rc::new(RefCell::new(None));
    let mut future = {
        let adjustment = 7;
        let definition = generated::Workflow::new(Operations(&adjustment));
        assert!(matches!(
            definition.step(0, &memory::Progress::Request(10), &context()),
            flow::Step::Handler { next: Some(1) }
        ));
        assert_eq!(definition.kind(0), flow::NodeKind::Remote);
        let output = output.clone();
        definition
            .handler(
                0,
                memory::Progress::Request(10),
                context(),
                Rc::new(move |reply| {
                    *output.borrow_mut() = Some(reply);
                }),
            )
            .unwrap()
    };
    let mut cx = Context::from_waker(Waker::noop());
    assert!(matches!(future.as_mut().poll(&mut cx), Poll::Ready(())));
    assert!(matches!(
        *output.borrow(),
        Some(flow::Reply::Resolved(flow::Known::Ok(
            memory::Progress::Result(19)
        )))
    ));
}
#[test]
fn uncertain_handler_reply_remains_unknown() {
    let definition = generated::Workflow::new(Operations(&0));
    let output = Rc::new(RefCell::new(None));
    let sink = output.clone();
    let mut future = definition
        .handler(
            0,
            memory::Progress::Request(0),
            context(),
            Rc::new(move |reply| {
                *sink.borrow_mut() = Some(reply);
            }),
        )
        .unwrap();
    assert!(
        future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
            .is_ready()
    );
    assert!(matches!(*output.borrow(), Some(flow::Reply::Unknown)));
}
#[test]
fn generated_handler_fixture_is_current() {
    let bindings = serde_json::from_str(include_str!("fixtures/bindings.json")).unwrap();
    assert_eq!(
        cdk_rsx_takt_generator::generate(include_str!("fixtures/handler.takt.json"), &bindings)
            .unwrap()
            .code,
        include_str!("fixtures/handler.rs")
    );
}
