#![feature(arbitrary_self_types_pointers)]
pub use transport::memory::v1::{Address, CompletionKind};
mod wire;
mod transport {
    pub mod memory {
        pub mod v1;
    }
    pub fn wire_checks() {
        use memory::v1::*;
        let caller = cdk_rsx::Principal::from_slice(&[1; 29]);
        let issuer = cdk_rsx::Principal::anonymous();
        let operation = vec![0, 1, 2, 255];
        let body = vec![0, 255, 32, 17];
        let route = "route/µ";
        let bytes = || srrt_arena::SharedSlice::from_slice(&body);
        let saved_route = || srrt_arena::SharedString::from(route);
        let cases = vec![
            (
                crate::wire::Payload::Request {
                    id: 8,
                    route: route.into(),
                    body: body.clone(),
                    expires_at: None,
                },
                SharedPayload::Request {
                    id: 8,
                    route: saved_route(),
                    body: bytes(),
                    expires_at: SavedOption::None,
                },
            ),
            (
                crate::wire::Payload::Request {
                    id: 8,
                    route: route.into(),
                    body: body.clone(),
                    expires_at: Some(99),
                },
                SharedPayload::Request {
                    id: 8,
                    route: saved_route(),
                    body: bytes(),
                    expires_at: SavedOption::Some(99),
                },
            ),
            (
                crate::wire::Payload::Response {
                    id: 8,
                    route: route.into(),
                    outcome: crate::wire::Outcome::Reply(body.clone()),
                },
                SharedPayload::Response {
                    id: 8,
                    route: saved_route(),
                    outcome: SharedOutcome::Reply(bytes()),
                },
            ),
            (
                crate::wire::Payload::Response {
                    id: 8,
                    route: route.into(),
                    outcome: crate::wire::Outcome::Expired,
                },
                SharedPayload::Response {
                    id: 8,
                    route: saved_route(),
                    outcome: SharedOutcome::Expired,
                },
            ),
            (
                crate::wire::Payload::Notify {
                    route: route.into(),
                    body: body.clone(),
                },
                SharedPayload::Notify {
                    route: saved_route(),
                    body: bytes(),
                },
            ),
            (
                crate::wire::Payload::Event {
                    id: 8,
                    body: body.clone(),
                },
                SharedPayload::Event {
                    id: 8,
                    body: bytes(),
                },
            ),
        ];
        for (plain, payload) in cases {
            let plain = crate::wire::Frame {
                sequence: 17,
                origin: crate::wire::Origin {
                    caller,
                    issuer,
                    operation: operation.clone(),
                },
                required_reader: 5,
                payload: plain,
            };
            let saved = SharedFrame {
                sequence: 17,
                origin: srrt_arena::Rc::new(SavedOrigin {
                    caller,
                    issuer,
                    operation: srrt_arena::Vec::from_transient(operation.clone()),
                }),
                required_reader: 5,
                payload,
                wire_bytes: 999,
            };
            assert_eq!(
                cdk_rsx_wire::encode(&plain, crate::wire::PAYLOAD_LIMITS).unwrap(),
                cdk_rsx_wire::encode(&saved, crate::wire::PAYLOAD_LIMITS).unwrap()
            );
        }
        for (saved, expected) in Priority::ALL.into_iter().zip([0u8, 1, 2]) {
            assert_eq!(
                cdk_rsx_wire::encode(&saved, crate::wire::PAYLOAD_LIMITS).unwrap(),
                vec![expected]
            );
        }
        let mut value = SavedOption::Some(bytes());
        assert!(value.is_some());
        let snapshot = value.snapshot().unwrap();
        let taken = value.take().unwrap();
        assert!(value.is_none());
        assert!(srrt_arena::SharedSlice::ptr_eq(&snapshot, &taken));
        println!(
            "6 exact frame byte comparisons,3 priority golden bytes,retained optional Rc identity passed"
        );
    }
}
fn main() {
    use srrt_store::ModuleMemory;
    println!(
        "runtime={:02x?}",
        transport::memory::v1::RuntimeMemory::physical_contract()
    );
    println!(
        "transport={:02x?}",
        transport::memory::v1::ReactorMemory::physical_contract()
    );
    transport::wire_checks();
}
