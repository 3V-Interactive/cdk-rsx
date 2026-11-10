#![feature(arbitrary_self_types_pointers)]
#![allow(dead_code, unused_variables, non_upper_case_globals)]
use cdk_rsx_takt::{self as flow, Definition};
mod generated {
    include!("fixtures/coordination.rs");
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
    pub type Memory = cdk_rsx_takt::memory::v1::Workflow<Progress, Error>;
}
mod rules {
    use super::*;
    pub type Wire = u32;
    pub fn all(_: &memory::Error) -> bool {
        true
    }
    pub fn map(value: Wire) -> memory::Request {
        u64::from(value)
    }
    pub fn authorize(context: &cdk_rsx_reactor::Context, _: &Wire) -> bool {
        context.peer == flow::Principal::management_canister()
    }
    pub fn topic(value: &Wire) -> flow::coordination::Topic {
        flow::coordination::Topic {
            chain: 0,
            key: value.to_le_bytes().to_vec(),
        }
    }
    pub const event: flow::Event<u64, u64> = flow::Event {
        source: |_| flow::Principal::management_canister(),
        receive: |value, bytes| Some(*value + u64::from(*bytes.first()?)),
    };
}
mod operations {
    use super::*;
    pub struct Operations;
    pub struct Coordinator;
    impl generated::Bindings for Operations {
        type ReactorCoordinator<'a> = Coordinator;
        fn coordinator(&self) -> Coordinator {
            Coordinator
        }
        fn child(&self) -> flow::coordination::Child<'_, u64, memory::Error> {
            flow::coordination::Child {
                request: Box::new(|value| flow::coordination::Plan {
                    destination: flow::Principal::management_canister(),
                    caller: flow::Principal::anonymous(),
                    workflow: "fixture.child".into(),
                    version: 1,
                    input: flow::encode_message(value).unwrap(),
                    topic: flow::coordination::Topic {
                        chain: 0,
                        key: vec![1],
                    },
                    priority: cdk_rsx_reactor::WorkPriority::Interactive,
                }),
                error: Box::new(|_| memory::Error::Rejected),
            }
        }
    }
    impl flow::coordination::ReactorBinding for Coordinator {
        fn context(&self) -> flow::ReactorContext {
            flow::ReactorContext {
                reader_version: 1,
                priority: flow::Priority::Interactive,
                caller: flow::Principal::anonymous(),
            }
        }
    }
    impl flow::coordination::Coordination for Coordinator {
        fn schedule<I: Clone, E>(
            &self,
            context: &flow::Context,
            child: &flow::coordination::Child<'_, I, E>,
            input: &I,
            producer: flow::Principal,
        ) -> cdk_rsx_common::Result<flow::Known<I, E>> {
            assert!(context.next_event.is_some());
            assert_eq!((child.request)(input).destination, producer);
            Ok(flow::Known::Ok(input.clone()))
        }
    }
}
#[test]
fn generated_child_uses_real_successor_visit_and_authenticates_event() {
    let w = generated::Workflow::new(operations::Operations);
    assert_eq!(w.policy(0).safety, flow::Safety::Idempotent);
    assert_eq!(
        generated::nodes::Schedule::<operations::Operations>().shape(),
        flow::migration::Shape::Local
    );
    assert_eq!(
        generated::nodes::Await::<operations::Operations>().shape(),
        flow::migration::Shape::Await
    );
    let context = flow::Context {
        key: flow::Key::default(),
        attempt: 1,
        now: 0,
        call_timeout_millis: 1000,
        next_event: Some(flow::Key {
            node: 1,
            visit: 3,
            ..Default::default()
        }),
    };
    assert_eq!(
        w.event_source(1, &memory::Progress::Request(10)),
        Some(flow::Principal::management_canister())
    );
    assert!(w.next_event(0));
    assert!(!w.next_event(1));
    assert!(matches!(
        w.step(0, &memory::Progress::Request(10), &context),
        flow::Step::Local {
            reply: flow::Known::Ok(memory::Progress::Request(10)),
            next: Some(1)
        }
    ));
    assert!(
        w.event(
            1,
            &memory::Progress::Request(10),
            flow::Principal::anonymous(),
            &[5]
        )
        .is_none()
    );
    assert!(matches!(
        w.event(
            1,
            &memory::Progress::Request(10),
            flow::Principal::management_canister(),
            &[5]
        ),
        Some(memory::Progress::Result(15))
    ));
    assert_eq!(
        flow::decode_message::<u32>(&generated::client::CLIENT.encode(&5).unwrap()).unwrap(),
        5
    );
}
#[test]
fn generated_coordination_fixture_is_current() {
    let bindings =
        serde_json::from_str(include_str!("fixtures/coordination-bindings.json")).unwrap();
    let output = cdk_rsx_takt_generator::generate(
        include_str!("fixtures/coordination.takt.json"),
        &bindings,
    )
    .unwrap();
    assert_eq!(output.code, include_str!("fixtures/coordination.rs"));
}
