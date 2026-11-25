//! Test-only observation and deliberate callback failures.
use crate::memory::current as Mem;
use cdk_rsx::Principal;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Access, ModuleRef, Scope, binding::Memory};
use std::rc::Rc;
pub struct Probe {
    memory: Memory<Mem::Memory>,
}
impl Probe {
    pub fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: Memory::bind(reference, &Mem::KEY),
        }
    }
    pub(crate) fn read<'a, A: Access>(
        &'a self,
        scope: &'a A,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::Data<'a, Mem::State>> {
        self.memory.view(scope).read()
    }
    pub(crate) fn write<'a, 's>(
        &'a self,
        scope: &'a Scope<'s>,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::DataMut<'a, Mem::State>> {
        self.memory.view(scope).write()
    }
}
thread_local! {
    // Heap-only so a trapped pump cannot clear it.
    pub(crate) static PUMP_FAULT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
pub struct Adapter {
    pub reactor: Rc<cdk_rsx_reactor::Reactor>,
    pub probe: Rc<Probe>,
}
impl cdk_rsx_reactor::ic::Host for Adapter {
    fn receive(
        &self,
        scope: &Scope<'_>,
        sender: Principal,
        batch: cdk_rsx_reactor::wire::BatchRef<'_>,
        now: u64,
    ) -> Result<cdk_rsx_reactor::Acknowledgement> {
        self.reactor
            .view(scope)
            .receive(sender, batch, now, || cdk_rsx::api::performance_counter(0))
    }
    fn process(
        &self,
        scope: &Scope<'_>,
        priority: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<bool> {
        self.reactor
            .view(scope)
            .process_one(priority, now, |_, route, body| {
                assert_eq!(route, "probe.notify");
                let mut saved = self.probe.write(scope)?;
                saved.deliveries += 1;
                saved.delivered.extend_from_slice(body);
                Ok(cdk_rsx_reactor::Decision::Reply(vec![]))
            })
    }
    fn fanout(&self, scope: &Scope<'_>, now: u64) -> Result<bool> {
        self.reactor.view(scope).fanout_one(now)
    }
    fn prepare(
        &self,
        scope: &Scope<'_>,
        priority: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<Option<cdk_rsx_reactor::Exchange>> {
        if PUMP_FAULT.get() {
            cdk_rsx::trap("intentional Reactor pump trap");
        }
        let exchange = self.reactor.view(scope).prepare_exchange(priority, now)?;
        if let Some(exchange) = &exchange {
            #[cfg(feature = "tripwire")]
            let packet = cdk_rsx_reactor::tripwire::encode_envelope(&exchange.batch);
            #[cfg(not(feature = "tripwire"))]
            let packet = cdk_rsx::wire::encode_request(
                cdk_rsx_reactor::wire::RECEIVE_METHOD_ID,
                &exchange.batch,
                cdk_rsx_reactor::wire::PAYLOAD_LIMITS,
            )
            .unwrap();
            let mut saved = self.probe.write(scope)?;
            if saved.packet.is_empty() {
                saved.packet.extend_from_slice(&packet);
            } else {
                assert_eq!(
                    saved.packet.as_slice(),
                    packet.as_slice(),
                    "retry preserves exact sequence/origin/request bytes"
                );
            }
            saved.prepared += 1;
        }
        Ok(exchange)
    }
    fn finish(
        &self,
        scope: &Scope<'_>,
        exchange: &mut cdk_rsx_reactor::Exchange,
        ack: Option<cdk_rsx_reactor::Acknowledgement>,
        disposition: cdk_rsx_reactor::ic::PhysicalDisposition,
        now: u64,
    ) -> Result<()> {
        if ack.is_some() {
            assert_eq!(
                disposition,
                cdk_rsx_reactor::ic::PhysicalDisposition::ReplyReceived
            );
        }
        if cdk_rsx::futures::is_recovering_from_trap() {
            assert_eq!(
                disposition,
                cdk_rsx_reactor::ic::PhysicalDisposition::UnknownOrAbandoned
            );
        }
        if ack.is_some() && self.probe.read(scope)?.fault_exchange {
            self.probe.write(scope)?.sentinel = 0xdead;
            cdk_rsx::trap("intentional real Reactor finalization callback trap");
        }
        {
            let mut saved = self.probe.write(scope)?;
            use cdk_rsx_reactor::ic::PhysicalDisposition;
            match disposition {
                PhysicalDisposition::ReplyReceived => saved.reply_received += 1,
                PhysicalDisposition::DefiniteReject => saved.definite_rejects += 1,
                PhysicalDisposition::UnknownOrAbandoned => saved.unknown_or_abandoned += 1,
                PhysicalDisposition::NotDispatched => saved.not_dispatched += 1,
            }
            if ack.is_some() {
                saved.decoded_acks += 1;
            }
            if ack.is_none() {
                saved.rejected_exchanges += 1;
            }
            if cdk_rsx::futures::is_recovering_from_trap() {
                assert_eq!(
                    saved.sentinel, 0,
                    "callback state restored before fresh cleanup scope"
                );
                saved.exchange_cleanups += 1;
            }
        }
        self.reactor.view(scope).finish_exchange(exchange, ack, now)
    }
}
