//! One test definition drives the ordinary production Takt callback driver.
use crate::probe::Probe;
use cdk_rsx_store::{Scope, Store};
use cdk_rsx_takt::*;
use std::rc::Rc;
pub struct Factory {
    pub store: Store,
    pub probe: Rc<Probe>,
}
pub struct Flow<'a, 's> {
    scope: &'a Scope<'s>,
    factory: &'a Factory,
}
impl DefinitionFactory for Factory {
    type Data = u64;
    type Error = u32;
    type View<'a, 's>
        = Flow<'a, 's>
    where
        Self: 'a,
        's: 'a;
    fn view<'a, 's>(&'a self, scope: &'a Scope<'s>) -> Flow<'a, 's> {
        Flow {
            scope,
            factory: self,
        }
    }
}
impl Definition for Flow<'_, '_> {
    type Data = u64;
    type Error = u32;
    const ID: &'static str = "probe.callback";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, input: &u64, _: &Context) -> Step<u64, u32> {
        if *input >= 3 {
            return Step::Handler { next: None };
        }
        let peer = crate::checked(self.factory.probe.read(self.scope)).peer;
        Step::Remote {
            request: Request {
                canister: peer,
                caller: cdk_rsx::api::canister_self(),
                route: "native_echo".into(),
                reader_version: 1,
                args: input.to_le_bytes().to_vec().into(),
                expires_at: None,
                transport: Transport::NativeUpdate,
                priority: Priority::Interactive,
            },
            next: None,
        }
    }
    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: Safety::Reconcile,
            timeout_millis: 86_400_000,
            call_timeout_millis: 300_000,
            on_exhausted: Exhausted::Pause,
        }
    }
    fn reply(&self, _: u32, input: &u64, bytes: &[u8], _: &Context) -> Reply<u64, u32> {
        if *input == 1 && crate::checked(self.factory.probe.read(self.scope)).fault_native {
            crate::checked(self.factory.probe.write(self.scope)).sentinel = 0xabad;
            cdk_rsx::trap("intentional real native mapper callback trap");
        }
        Reply::Ok(u64::from_le_bytes(bytes.try_into().unwrap()) + 100)
    }
    fn handler(
        &self,
        _: u32,
        input: u64,
        _: Context,
        sink: ReplySink<u64, u32>,
    ) -> Option<HandlerFuture> {
        let store = self.factory.store.clone();
        let probe = self.factory.probe.clone();
        let peer = crate::checked(probe.read(self.scope)).peer;
        Some(Box::pin(async move {
            let _drop = HandlerDrop {
                store: store.clone(),
                probe: probe.clone(),
            };
            if input == 4 {
                sink(Reply::Ok(104));
            }
            let response = cdk_rsx::call::Call::unbounded_wait(peer, "native_echo")
                .with_raw_args(&input.to_le_bytes())
                .await;
            assert!(response.is_ok());
            if input == 3 || input == 4 {
                let _: () = crate::checked(store.with(|scope| {
                    probe.write(scope)?.sentinel = 0xbeef;
                    cdk_rsx::trap("intentional real handler callback trap");
                }));
            }
            // input5 deliberately returns without a sink; the real finalizer
            // must report Unknown and release the physical slot once.
        }))
    }
}
struct HandlerDrop {
    store: Store,
    probe: Rc<Probe>,
}
impl Drop for HandlerDrop {
    fn drop(&mut self) {
        if cdk_rsx::futures::is_recovering_from_trap() {
            crate::checked(self.store.with(|scope| {
                let mut saved = self.probe.write(scope)?;
                assert_eq!(
                    saved.sentinel, 0,
                    "callback mutation rolled back before cleanup"
                );
                saved.handler_cleanups += 1;
                Ok(())
            }));
        }
    }
}
