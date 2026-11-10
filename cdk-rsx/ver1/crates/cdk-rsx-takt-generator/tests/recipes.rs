#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables, non_snake_case, non_upper_case_globals)]
use cdk_rsx_takt::{self as flow, Definition};
mod support;
mod generated {
    include!("fixtures/recipes.rs");
}
mod memory {
    use cdk_rsx_collections::nyxus::NyxusData;
    pub type Request = u64;
    pub type Result = u64;
    #[repr(C, u8)]
    #[derive(
        Clone, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged, cdk_rsx_takt::Progress,
    )]
    pub enum Progress {
        Request(Request) = 0,
        Result(Result) = 1,
    }
    #[repr(u8)]
    #[derive(Clone, Debug, PartialEq, Eq, NyxusData, cdk_rsx_memory_abi::Tagged)]
    pub enum Error {
        Rejected = 0,
    }

    impl cdk_rsx_common::PayloadSize for Progress {
        fn payload_bytes(&self) -> usize {
            16 + match self {
                Self::Request(v) | Self::Result(v) => *v as usize * 0 + 8,
            }
        }
    }
    impl cdk_rsx_common::PayloadSize for Error {
        fn payload_bytes(&self) -> usize {
            16
        }
    }
    unsafe impl cdk_rsx_takt::memory::PayloadContract for Progress {
        const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
            concat!("generator-test/", module_path!(), "/Progress"),
            &[],
        );
    }
    unsafe impl cdk_rsx_takt::memory::PayloadContract for Error {
        const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
            concat!("generator-test/", module_path!(), "/Error"),
            &[],
        );
    }
    pub type Memory = flow::memory::v1::Workflow<Progress, Error>;
    use super::flow;
}
mod interface {
    pub struct Service;
    impl Service {
        pub const read: super::flow::Endpoint<u64, u64> =
            super::flow::Endpoint::new("read", super::flow::MethodKind::Update);
    }
    pub const endpoint: cdk_rsx_reactor::typed::Endpoint<u64, u64> =
        cdk_rsx_reactor::typed::Endpoint::new("counter.read");
}
mod rules {
    use super::*;
    pub const contract: flow::ParticipantContract = flow::ParticipantContract {
        id: "fixture.read",
        safety: flow::Safety::ReadOnly,
        evidence: flow::Evidence::ReadOnly,
    };
    pub fn all(_: &memory::Error) -> bool {
        true
    }
    pub fn safe_until(_: &u64) -> Option<u64> {
        Some(1_000_000_000)
    }
    pub fn reply(value: &u64, result: u64) -> flow::Reply<u64, memory::Error> {
        flow::Reply::Resolved(flow::Known::Ok(*value + result))
    }
    pub fn caller(_: &u64) -> flow::Principal {
        flow::Principal::anonymous()
    }
    pub fn sendError(_: cdk_rsx_reactor::wire::SendError) -> memory::Error {
        memory::Error::Rejected
    }
}
mod operations {
    use super::*;
    #[derive(Default)]
    pub struct Operations {
        pub prepared: std::cell::Cell<u32>,
        pub submitted: std::cell::Cell<u32>,
        pub plans: std::cell::Cell<u32>,
    }
    pub struct Local;
    pub struct Read;
    pub struct Transform;
    impl generated::Bindings for Operations {
        type DispatchError2 = bool;
        type ReactorReactor<'a> = flow::ReactorContext;
        type OperationLocal<'a> = Local;
        type OperationRead<'a> = Read;
        type OperationTransform<'a> = Transform;
        fn local(&self) -> Local {
            Local
        }
        fn read(&self) -> Read {
            Read
        }
        fn transform(&self) -> Transform {
            Transform
        }
        fn plan(
            &self,
            _: &flow::Context,
            value: &u64,
        ) -> flow::DispatchPlan<u64, u64, memory::Error> {
            self.plans.set(self.plans.get() + 1);
            match *value {
                0 => flow::DispatchPlan::Done(77),
                1 => flow::DispatchPlan::Reject(memory::Error::Rejected),
                value => flow::DispatchPlan::Dispatch {
                    action: value,
                    on_success: Box::new(move |block| value + block),
                },
            }
        }
        fn submit(&self, action: u64) -> cdk_rsx_common::Result<Result<u64, bool>> {
            self.submitted.set(self.submitted.get() + 1);
            Ok(if action == 2 { Err(false) } else { Ok(100) })
        }
        fn dispatchError(&self, _: bool) -> memory::Error {
            memory::Error::Rejected
        }
        fn reactor(&self) -> flow::ReactorContext {
            flow::ReactorContext {
                caller: flow::Principal::anonymous(),
                reader_version: 3,
                priority: flow::Priority::Interactive,
            }
        }
        fn request(&self, value: &u64) -> flow::RemotePlan<u64, u64, memory::Error> {
            self.prepared.set(self.prepared.get() + 1);
            if *value == 0 {
                flow::RemotePlan::Reply(flow::Reply::Ok(55))
            } else {
                flow::RemotePlan::Call {
                    canister: flow::Principal::management_canister(),
                    args: *value + 5,
                }
            }
        }
    }
    impl flow::LocalOperation<memory::Progress, memory::Error> for Local {
        type Input = u64;
        type Output = u64;
        fn input(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::request()
        }
        fn output(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::result()
        }
        fn run(&self, _: &flow::Context, v: &u64) -> flow::Known<u64, memory::Error> {
            flow::Known::Ok(v + 1)
        }
    }
    impl flow::ReadOperation<memory::Progress> for Read {
        type Input = u64;
        type Output = u64;
        fn input(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::request()
        }
        fn output(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::result()
        }
        fn run(&self, v: &u64) -> u64 {
            v + 2
        }
    }
    impl flow::ReadOperation<memory::Progress> for Transform {
        type Input = u64;
        type Output = u64;
        fn input(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::request()
        }
        fn output(&self) -> flow::Port<memory::Progress, u64> {
            generated::ports::result()
        }
        fn run(&self, v: &u64) -> u64 {
            v + 3
        }
    }
}
fn workflow() -> generated::Workflow<operations::Operations> {
    generated::Workflow::new(Default::default())
}
fn context() -> flow::Context {
    flow::Context {
        key: flow::Key::default(),
        attempt: 1,
        now: 0,
        call_timeout_millis: 1000,
        next_event: None,
    }
}
#[test]
fn exact_native_and_reactor_requests_are_prepared_once_by_the_step() {
    let w = workflow();
    for (node, transport, route, reader, priority) in [
        (
            0,
            flow::Transport::NativeUpdate,
            "read",
            0,
            flow::Priority::Interactive,
        ),
        (
            1,
            flow::Transport::Reactor,
            "counter.read",
            3,
            flow::Priority::Maintenance,
        ),
    ] {
        let flow::Step::Remote { request, .. } =
            w.step(node, &memory::Progress::Request(7), &context())
        else {
            panic!()
        };
        assert_eq!(request.route.as_str(), route);
        assert_eq!(request.transport, transport);
        assert_eq!(request.reader_version, reader);
        assert_eq!(request.priority, priority);
        assert_eq!(
            request.args.as_ref(),
            flow::encode_message(&(12u64,)).unwrap()
        );
        let decoded = flow::decode_message::<u64>(request.args.as_ref()).unwrap();
        let bytes = flow::encode_message(&20u64).unwrap();
        assert_eq!(decoded, 12);
        assert!(matches!(
            w.reply(node, &memory::Progress::Request(7), &bytes, &context()),
            flow::Reply::Resolved(flow::Known::Ok(memory::Progress::Request(27)))
        ));
        assert!(matches!(
            w.reply(node, &memory::Progress::Request(7), b"broken", &context()),
            flow::Reply::Unknown
        ));
    }
    assert_eq!(w.operations.prepared.get(), 2);
    assert!(matches!(
        w.step(0, &memory::Progress::Request(0), &context()),
        flow::Step::RemoteReply {
            reply: flow::Reply::Ok(memory::Progress::Request(55)),
            ..
        }
    ));
}
#[test]
fn dispatch_only_submits_dispatch_branch_and_preserves_typed_error() {
    let w = workflow();
    assert!(matches!(
        w.step(2, &memory::Progress::Request(0), &context()),
        flow::Step::Local {
            reply: flow::Known::Ok(memory::Progress::Request(77)),
            ..
        }
    ));
    assert!(matches!(
        w.step(2, &memory::Progress::Request(1), &context()),
        flow::Step::Local {
            reply: flow::Known::Err(memory::Error::Rejected),
            ..
        }
    ));
    assert_eq!(w.operations.submitted.get(), 0);
    assert!(matches!(
        w.step(2, &memory::Progress::Request(2), &context()),
        flow::Step::Local {
            reply: flow::Known::Err(memory::Error::Rejected),
            ..
        }
    ));
    assert!(matches!(
        w.step(2, &memory::Progress::Request(3), &context()),
        flow::Step::Local {
            reply: flow::Known::Ok(memory::Progress::Request(103)),
            ..
        }
    ));
    assert_eq!(w.operations.submitted.get(), 2);
}
#[test]
fn prebuilt_local_read_transform_use_their_typed_ports() {
    let w = workflow();
    assert!(matches!(
        w.step(3, &memory::Progress::Request(7), &context()),
        flow::Step::Local {
            reply: flow::Known::Ok(memory::Progress::Request(8)),
            ..
        }
    ));
    assert!(matches!(
        w.step(4, &memory::Progress::Request(7), &context()),
        flow::Step::Next {
            data: memory::Progress::Request(9),
            ..
        }
    ));
    assert!(matches!(
        w.step(5, &memory::Progress::Request(7), &context()),
        flow::Step::Next {
            data: memory::Progress::Result(10),
            ..
        }
    ));
}
#[test]
fn generated_recipe_fixture_is_current() {
    let bindings = serde_json::from_str(include_str!("fixtures/recipes-bindings.json")).unwrap();
    let generated =
        cdk_rsx_takt_generator::generate(include_str!("fixtures/recipes.takt.json"), &bindings)
            .unwrap();
    assert_eq!(generated.code, include_str!("fixtures/recipes.rs"));
}

#[test]
fn generated_dispatch_checks_deadline_before_first_plan_and_retry() -> cdk_rsx_common::Result<()> {
    const DEADLINE: u64 = 1_000_000_000;
    for first_at in [DEADLINE, DEADLINE - 100_000_000] {
        let host = support::Harness::new()?;
        let workflow = workflow();
        assert_eq!(workflow.policy(2).safety, flow::Safety::Idempotent);
        host.with(|engine| {
            let id = engine
                .send(&workflow, memory::Progress::Request(2), 0, 20)?
                .unwrap();
            for step in 0..2 {
                let mut ticket = None;
                for _ in 0..32 {
                    if let flow::Run::Call(next) = engine.run_one(&workflow, 0)? {
                        ticket = Some(next);
                        break;
                    }
                }
                let ticket = ticket.expect("generated remote predecessor must launch");
                assert!(engine.reply(&ticket, flow::Reply::Ok(memory::Progress::Request(2)), 0)?);
                assert_eq!(
                    engine.physical_exit(&ticket)?,
                    ticket.request.transport() != flow::Transport::Reactor
                );
                assert!(matches!(engine.run_one(&workflow, 0)?, flow::Run::Progress));
                assert_eq!(engine.snapshot(id)?.unwrap().nodes[0].step, step + 1);
            }
            assert_eq!(workflow.operations.plans.get(), 0);
            assert_eq!(workflow.operations.submitted.get(), 0);
            engine.run_one(&workflow, first_at)?;
            let first = engine.snapshot(id)?.unwrap();
            if first_at < DEADLINE {
                assert_eq!(workflow.operations.submitted.get(), 1);
                assert_eq!(first.nodes[0].phase, flow::Phase::RetryWait);
                let retry_at = first.nodes[0].wake_at.unwrap();
                assert_eq!(retry_at, first_at + 1_000_000);
                assert!(
                    retry_at < DEADLINE,
                    "retry is admitted within the saved horizon"
                );
                // The scheduler turn arrives late; admission before expiry is
                // not permission to run the same effect after its deadline.
                support::pump(&engine, &workflow, DEADLINE)?;
            }
            assert_eq!(
                workflow.operations.plans.get(),
                u32::from(first_at < DEADLINE)
            );
            assert_eq!(
                workflow.operations.submitted.get(),
                u32::from(first_at < DEADLINE)
            );
            let blocked = engine.snapshot(id)?.unwrap();
            assert_eq!(
                blocked.nodes[0].phase,
                flow::Phase::Blocked(flow::BlockReason::RetryExhausted)
            );
            assert_eq!(
                engine.resume(blocked.nodes[0].key, DEADLINE + 1_000_000)?,
                Err(flow::Problem::UnsafeRetry)
            );
            Ok(())
        })?;
    }
    Ok(())
}
