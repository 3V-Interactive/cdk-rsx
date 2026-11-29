//! Exact source/configuration contract for the retained local definition.
use crate::probe::Probe;
use cdk_rsx_store::Scope;
use cdk_rsx_takt::*;
use std::rc::Rc;
pub const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "pending-local/definition/v1",
    &[
        include_str!("flow.rs"),
        include_str!("probe.rs"),
        include_str!("lib.rs"),
        if cfg!(feature = "bad-definition") {
            "bad"
        } else {
            "local"
        },
    ],
);
pub const GRAPH: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "pending-local/graph/v1",
    &["0:Wait->1 or Next->2; 2:Remote->1; 1:Succeed"],
);
pub struct Factory {
    pub probe: Rc<Probe>,
}
pub struct Flow<'a, 's> {
    factory: &'a Factory,
    scope: &'a Scope<'s>,
}
impl DefinitionFactory for Factory {
    type Data = u64;
    type Error = u32;
    type View<'a, 's>
        = Flow<'a, 's>
    where
        Self: 'a,
        's: 'a;
    fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Self::View<'a, 's> {
        Flow {
            factory: self,
            scope,
        }
    }
}
impl Definition for Flow<'_, '_> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "probe.pending-local";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some(GRAPH);
    const LOCAL_UPGRADE_SOURCE: Option<[u8; 32]> = Some(CONTRACT);
    const START: u32 = 0;
    fn kind(&self, node: u32) -> NodeKind {
        if node == 2 {
            NodeKind::Remote
        } else {
            NodeKind::Control
        }
    }
    fn step(&self, node: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        match node {
            0 if *input == u64::MAX => Step::Next {
                node: 2,
                data: *input,
            },
            2 => Step::Remote {
                request: Request {
                    canister: crate::checked(self.factory.probe.read(self.scope)).peer,
                    caller: crate::self_id(),
                    route: "native_echo".into(),
                    reader_version: 1,
                    args: 700u64.to_le_bytes().to_vec().into(),
                    expires_at: None,
                    transport: Transport::NativeUpdate,
                    priority: Priority::Interactive,
                },
                next: Some(1),
            },
            0 => Step::Wait {
                until: *input,
                next: Some(1),
                data: *input,
            },
            _ => Step::Succeed(if cfg!(feature = "bad-definition") {
                input.wrapping_add(1)
            } else {
                *input
            }),
        }
    }
    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: Safety::Reconcile,
            timeout_millis: 300_000,
            call_timeout_millis: 300_000,
            on_exhausted: Exhausted::Pause,
        }
    }
    fn reply(&self, _: u32, _: &u64, bytes: &[u8], _: &Context) -> Reply<u64, u32> {
        if crate::checked(self.factory.probe.read(self.scope)).fault_reply {
            crate::checked(self.factory.probe.write(self.scope)).sentinel = 999;
            cdk_rsx::trap("intentional pending-local mapper rollback");
        }
        Reply::Ok(u64::from_le_bytes(bytes.try_into().unwrap()))
    }
}
