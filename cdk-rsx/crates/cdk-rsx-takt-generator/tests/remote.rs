#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables)]
use cdk_rsx_takt::{self as flow, Definition};
mod support;
mod generated {
    include!("fixtures/remote.rs");

    #[test]
    fn participant_record_uses_definition_and_compiled_contract() {
        let record = &__TAKT_PARTICIPANT_0;
        let signature = <Workflow<crate::operations::Operations> as flow::Definition>::SIGNATURE;
        assert_eq!(record[..32], signature.unwrap());
        assert_eq!(record[32..36], START.to_le_bytes());
        assert_eq!(record[36..38], [0, 0]);
        assert_eq!(record[38..42], 12u32.to_le_bytes());
        assert_eq!(&record[42..], b"fixture.read");
    }
}
const EXPIRES: u64 = 90_000_000_000;
fn peer() -> flow::Principal {
    flow::Principal::from_slice(&[2, 1])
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

    impl cdk_rsx_takt::PayloadSize for Progress {
        fn payload_bytes(&self) -> usize {
            16 + match self {
                Self::Request(v) | Self::Result(v) => *v as usize * 0 + 8,
            }
        }
    }
    impl cdk_rsx_takt::PayloadSize for Error {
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
    pub type Memory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
}
mod rules {
    use super::*;
    pub type Status = bool;
    #[allow(non_upper_case_globals)]
    pub const contract: flow::ParticipantContract = flow::ParticipantContract {
        id: "fixture.read",
        safety: flow::Safety::ReadOnly,
        evidence: flow::Evidence::ReadOnly,
    };
    pub fn dataBytes(value: &memory::Progress) -> usize {
        cdk_rsx_takt::PayloadSize::payload_bytes(value)
    }
    pub fn errorBytes(value: &memory::Error) -> usize {
        cdk_rsx_takt::PayloadSize::payload_bytes(value)
    }
    pub const policy: flow::Policy<memory::Error> = flow::Policy {
        task: flow::TaskPolicy {
            safety: flow::Safety::Reconcile,
            timeout_millis: 99,
            call_timeout_millis: 42,
            on_exhausted: flow::Exhausted::Pause,
        },
        retry: Some(flow::RetryPolicy {
            when: all,
            backoff: flow::Backoff {
                interval_millis: 1,
                max_delay_millis: 2,
                max_retries: 3,
                multiplier: 2,
            },
        }),
    };

    pub fn all(_: &memory::Error) -> bool {
        true
    }
    pub fn authorize(
        caller: flow::Principal,
        _: &flow::Snapshot<memory::Progress, memory::Error>,
    ) -> bool {
        caller == flow::Principal::anonymous()
    }
    pub fn details(_: &memory::Progress) -> Vec<flow::InspectionField> {
        vec![flow::InspectionField {
            name: "redacted".into(),
            text: "present".into(),
        }]
    }
    pub fn error(_: &memory::Error) -> String {
        "rejected".into()
    }
    pub fn status(snapshot: &flow::Snapshot<memory::Progress, memory::Error>) -> Status {
        matches!(snapshot.status, flow::Status::Succeeded(_))
    }
}
mod operations {
    use super::*;
    pub struct Operations {
        pub preparations: std::cell::Cell<usize>,
    }
    pub struct Send<'a>(&'a Operations);
    impl generated::Bindings for Operations {
        type OperationSend<'a> = Send<'a>;
        fn send(&self) -> Send<'_> {
            Send(self)
        }
    }
    impl flow::RemoteOperation<memory::Progress, memory::Error> for Send<'_> {
        const SAFETY: flow::Safety = flow::Safety::ReadOnly;
        type Input = u64;
        type Output = u64;
        fn input(&self) -> flow::Port<memory::Progress, u64> {
            flow::Port {
                put: memory::Progress::Request,
                get: |data| {
                    if let memory::Progress::Request(value) = data {
                        Some(value)
                    } else {
                        None
                    }
                },
            }
        }
        fn output(&self) -> flow::Port<memory::Progress, u64> {
            flow::Port {
                put: memory::Progress::Result,
                get: |data| {
                    if let memory::Progress::Result(value) = data {
                        Some(value)
                    } else {
                        None
                    }
                },
            }
        }
        fn prepare(
            &self,
            _: &flow::Context,
            input: &u64,
        ) -> flow::RemotePreparation<u64, memory::Error> {
            self.0.preparations.set(self.0.preparations.get() + 1);
            if *input == 0 {
                return flow::RemotePreparation::Reply(flow::Reply::Ok(12));
            }
            flow::RemotePreparation::Request(flow::Request {
                canister: peer(),
                caller: flow::Principal::anonymous(),
                route: "test.read".try_into().unwrap(),
                reader_version: 1,
                args: vec![*input as u8].try_into().unwrap(),
                expires_at: Some(EXPIRES),
                transport: flow::Transport::Reactor,
                priority: flow::Priority::Interactive,
            })
        }
        fn reply(
            &self,
            input: &u64,
            bytes: &[u8],
            _: &flow::Context,
        ) -> flow::Reply<u64, memory::Error> {
            match bytes.first() {
                Some(b) => flow::Reply::Resolved(flow::Known::Ok(*input + u64::from(*b))),
                None => flow::Reply::Unknown,
            }
        }
        fn safe_until(&self, _: &u64) -> Option<u64> {
            Some(EXPIRES)
        }
    }
}
fn workflow() -> generated::Workflow<operations::Operations> {
    generated::Workflow::new(operations::Operations {
        preparations: std::cell::Cell::new(0),
    })
}
fn context() -> flow::Context {
    flow::Context {
        key: flow::Key::default(),
        attempt: 1,
        now: 10,
        call_timeout_millis: 10000,
        next_event: None,
    }
}
#[test]
fn remote_preparation_and_authoritative_reply_keep_concrete_types() {
    let w = workflow();
    let flow::Step::Remote {
        request,
        next: Some(1),
    } = w.step(0, &memory::Progress::Request(7), &context())
    else {
        panic!("remote")
    };
    assert_eq!(request.args.as_ref(), &[7]);
    assert_eq!(w.operations.preparations.get(), 1);
    assert!(matches!(
        w.reply(0, &memory::Progress::Request(7), &[9], &context()),
        flow::Reply::Resolved(flow::Known::Ok(memory::Progress::Result(16)))
    ));
    assert_eq!(w.operations.preparations.get(), 1);
    assert_eq!(
        w.safe_until(0, &memory::Progress::Request(7)),
        Some(EXPIRES)
    );
    assert!(matches!(
        w.step(0, &memory::Progress::Request(0), &context()),
        flow::Step::RemoteReply {
            reply: flow::Reply::Ok(memory::Progress::Result(12)),
            next: Some(1)
        }
    ));
}
#[test]
fn read_only_timeout_preserves_address_and_refuses_retry_with_remaining_budget() -> flow::Result<()>
{
    use flow::{BlockReason, Exhausted, Failure, Phase, Problem, Safety};
    let w = workflow();
    let policy = w.policy(generated::START);
    assert_eq!(policy.safety, Safety::ReadOnly);
    assert_eq!(policy.on_exhausted, Exhausted::Fail);
    assert_eq!(policy.timeout_millis, 30_000);
    assert_eq!(
        w.retry_rule(generated::START, &Failure::Timeout)
            .unwrap()
            .1
            .max_retries,
        3
    );
    let timeout = policy.timeout_millis * 1_000_000;
    let host = support::Harness::new()?;
    host.with_reactor(
        |_| memory::Error::Rejected,
        |engine, reactor| {
            reactor.add_peer(peer(), 0)?;
            let id = engine
                .send(&w, memory::Progress::Request(7), 0, 1)?
                .unwrap();
            let before = engine.snapshot(id)?.unwrap();
            let saved = &before.nodes[0];
            assert_eq!(saved.phase, Phase::Calling);
            assert_eq!(saved.attempt, 1);
            assert!(saved.external.is_some());
            assert_eq!(saved.request.as_ref().unwrap().expires_at, Some(EXPIRES));
            assert_eq!(saved.wake_at, Some(timeout));
            assert!(engine.run_due(timeout)?);
            for now in [timeout, timeout + 1] {
                let after = engine.snapshot(id)?.unwrap();
                let node = &after.nodes[0];
                assert_eq!(node.phase, Phase::Blocked(BlockReason::Unknown));
                assert!(!node.uncertain);
                assert_eq!(node.wake_at, None);
                assert_eq!(node.attempt, saved.attempt);
                assert_eq!(node.operation_key, saved.operation_key);
                assert_eq!(node.external, saved.external);
                assert_eq!(node.request, saved.request);
                assert_eq!(engine.retry_execution(id, now)?, Err(Problem::Pending));
            }
            assert_eq!(reactor.stats()?.outgoing, 1);
            assert_eq!(w.operations.preparations.get(), 1);
            Ok(())
        },
    )
}
#[test]
fn query_profile_has_no_executable_operation_dependency() {
    use flow::inspector::Profile;
    let profile = generated::profile();
    let snapshot = flow::Snapshot {
        id: 7,
        version: 1,
        signature: <generated::Workflow<operations::Operations> as Definition>::SIGNATURE,
        input: memory::Progress::Request(7),
        status: flow::Status::Succeeded(memory::Progress::Result(9)),
        created_at: 0,
        finished_at: Some(1),
        expires_at: Some(100),
        nodes: vec![],
    };
    assert!(!profile.authorize(flow::Principal::management_canister(), &snapshot));
    assert!(profile.authorize(flow::Principal::anonymous(), &snapshot));
    assert!(profile.status(&snapshot));
    assert_eq!(profile.details(&snapshot.input)[0].name, "redacted");
    assert_eq!(
        profile.authorize_archive(flow::Principal::anonymous(), 7),
        None
    );
    assert!(profile.archive_access_current());
    let graph = profile.graph().unwrap();
    assert_eq!(graph.workflowId, "fixture.remote");
    assert_eq!(graph.states.len(), 2);
    assert_eq!(graph.edges.len(), 1);
    assert_eq!(graph.states[0].stableId, "Send");
    let flow::inspector::Kind::Task(task) = &graph.states[0].kind else {
        panic!("task metadata")
    };
    assert_eq!(task.retry.len(), 1);
    assert_eq!(task.retry[0].intervalMillis.try_to_u64(), Some(1));
    assert!(matches!(task.safety, flow::inspector::Safety::ReadOnly));
    assert!(
        graph.states[0].callTimeoutMillis.is_none(),
        "opaque preparation must not run while inspecting"
    );
}
#[test]
fn remote_fixture_is_reproducible() {
    let bindings = serde_json::from_str(include_str!("fixtures/remote-bindings.json")).unwrap();
    let output =
        cdk_rsx_takt_generator::generate(include_str!("fixtures/remote.takt.json"), &bindings)
            .unwrap();
    assert_eq!(output.code, include_str!("fixtures/remote.rs"));
}

mod policy_generated {
    include!("fixtures/policy.rs");
}
impl policy_generated::Bindings for operations::Operations {
    type OperationSend<'a> = operations::Send<'a>;
    fn send(&self) -> Self::OperationSend<'_> {
        <Self as generated::Bindings>::send(self)
    }
}
#[test]
fn named_policy_overrides_and_custom_estimators_are_applied() {
    let w = policy_generated::Workflow::new(operations::Operations {
        preparations: std::cell::Cell::new(0),
    });
    assert_eq!(w.policy(0).timeout_millis, 77);
    assert_eq!(w.policy(0).call_timeout_millis, 42);
    assert_eq!(w.policy(0).safety, flow::Safety::ReadOnly);
    assert_eq!(w.policy(0).on_exhausted, flow::Exhausted::Pause);
    assert_eq!(
        w.retry_rule(0, &flow::Failure::Unknown)
            .unwrap()
            .1
            .max_retries,
        3
    );
    assert!(w.retry_rule(0, &flow::Failure::Capacity).is_none());
    assert_eq!(
        <policy_generated::Workflow<operations::Operations> as Definition>::DATA_BYTES.unwrap()(
            &memory::Progress::Request(5)
        ),
        24
    );
    assert_eq!(
        <policy_generated::Workflow<operations::Operations> as Definition>::ERROR_BYTES.unwrap()(
            &memory::Error::Rejected
        ),
        16
    );
    let bindings = serde_json::from_str(include_str!("fixtures/remote-bindings.json")).unwrap();
    let output =
        cdk_rsx_takt_generator::generate(include_str!("fixtures/policy.takt.json"), &bindings)
            .unwrap();
    assert_eq!(output.code, include_str!("fixtures/policy.rs"));
}
