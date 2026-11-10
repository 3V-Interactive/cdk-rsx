//! Exact source-framing boundaries; sizing never serializes an admission value.
use cdk_rsx_reactor::Result;
use cdk_rsx_takt::PayloadSize;
use cdk_rsx_takt::*;
mod support;
fn request() -> Request {
    Request {
        canister: Principal::anonymous(),
        caller: Principal::anonymous(),
        route: "effect".into(),
        reader_version: 1,
        args: vec![1, 2, 3, 4].into(),
        expires_at: Some(9_000_000),
        transport: Transport::Reactor,
        priority: Priority::Interactive,
    }
}
struct Remote;
impl Definition for Remote {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "test.framed-request";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, _: &u64, _: &Context) -> Step<u64, u32> {
        Step::Remote {
            request: request(),
            next: None,
        }
    }
}
#[test]
fn full_request_envelope_counts_all_source_enum_schema_prefixes() -> Result<()> {
    // Record12+8*8; padded Principal2*30; route6; reader4; args4;
    // Some expiry1+8; Transport16; Priority16.
    assert_eq!(request().payload_bytes(), 191);
    let mut absent = request();
    absent.expires_at = None;
    assert_eq!(absent.payload_bytes(), 183);
    for limit in [198, 199] {
        let harness = support::Engines::new(
            Settings {
                max_data_bytes: limit,
                ..Default::default()
            },
            Default::default(),
        )?;
        harness.with(|scope| {
            let engine = harness.first.view(scope);
            assert_eq!(engine.send(&Remote, 7, 0, 1)?, Ok(0));
            let saved = engine.snapshot(0)?.unwrap();
            assert_eq!(
                saved.nodes[0].phase,
                if limit == 199 {
                    Phase::QueuedCall
                } else {
                    Phase::Blocked(BlockReason::StorageLimit)
                }
            );
            if limit == 199 {
                assert!(matches!(engine.run_one(&Remote, 0)?, Run::Call(_)));
            } else {
                assert!(matches!(engine.run_one(&Remote, 0)?, Run::Idle));
            }
            Ok(())
        })?;
    }
    Ok(())
}
