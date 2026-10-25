//! One coalesced controller, serial fresh-message continuations and parallel peer I/O.
//! Host callbacks operate directly on the canister-local heap services.
use crate::transport::TransportKind as Kind;
use crate::{
    Acknowledgement, Exchange, Priority, Runtime,
    scheduler::{Driver, Readiness, Step, WakePlan},
};
use cdk_rsx_timers::TimerId;
use hrrt_common::Result;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::Duration,
};

/// Host integration for ordinary canister-local heap services.
pub trait Host: 'static {
    fn receive(
        &self,
        sender: cdk_rsx::Principal,
        batch: crate::wire::BatchRef<'_>,
        now: u64,
    ) -> Result<Acknowledgement>;
    fn process(&self, priority: Priority, now: u64) -> Result<bool>;
    fn fanout(&self, now: u64) -> Result<bool>;
    fn prepare(&self, priority: Priority, now: u64) -> Result<Option<Exchange>>;
    fn finish(&self, exchange: &mut Exchange, ack: Option<Acknowledgement>, now: u64)
    -> Result<()>;
}
thread_local! {static CONTROLLER:RefCell<Option<Rc<Controller>>>=const{RefCell::new(None)};}
struct Controller {
    host: Rc<dyn Host>,
    runtime: Rc<Runtime>,
    immediate: RefCell<Option<TimerId>>,
    deadline: RefCell<Option<(u64, TimerId)>>,
    pumping: Cell<bool>,
    continuing: Cell<bool>,
}
fn checked<T>(r: Result<T>) -> T {
    r.unwrap_or_else(|e| cdk_rsx::trap(format!("Reactor failure: {e:?}")))
}
pub fn start(host: Rc<dyn Host>, runtime: Rc<Runtime>) {
    let c = Rc::new(Controller {
        host,
        runtime,
        immediate: RefCell::new(None),
        deadline: RefCell::new(None),
        pumping: Cell::new(false),
        continuing: Cell::new(false),
    });
    CONTROLLER.with_borrow_mut(|slot| {
        assert!(slot.is_none(), "Reactor controller already installed");
        *slot = Some(c.clone());
    });
    let weak = Rc::downgrade(&c);
    c.runtime.scheduler.set_wake(Rc::new(move || {
        if let Some(c) = weak.upgrade() {
            c.request_wake();
        }
    }));
    for kind in [Kind::Receive, Kind::Send, Kind::Publish] {
        let lease = c.runtime.scheduler.register(
            Rc::new(TransportDriver {
                controller: Rc::downgrade(&c),
                kind,
            }),
            matches!(kind, Kind::Send),
        );
        c.runtime.add_lease(kind, lease);
    }
    c.arm(c.runtime.scheduler.refresh(cdk_rsx::api::time()));
}
pub fn receive(sender: cdk_rsx::Principal, batch: crate::wire::BatchRef<'_>) -> Acknowledgement {
    let c = controller();
    checked(c.host.receive(sender, batch, cdk_rsx::api::time()))
}
pub fn receive_wire(sender: cdk_rsx::Principal, bytes: &[u8]) -> Vec<u8> {
    let batch = cdk_rsx::wire::decode_request(
        crate::wire::RECEIVE_METHOD_ID,
        bytes,
        crate::wire::PAYLOAD_LIMITS,
    )
    .unwrap_or_else(|_| cdk_rsx::trap("Invalid Reactor Wire batch"));
    let ack = receive(sender, batch);
    cdk_rsx::wire::encode_response(
        crate::wire::RECEIVE_METHOD_ID,
        &ack,
        crate::wire::ACK_LIMITS,
    )
    .unwrap_or_else(|_| cdk_rsx::trap("Reactor Wire acknowledgement encoding failed"))
}
pub fn turn_wire(bytes: &[u8]) -> Vec<u8> {
    cdk_rsx::wire::decode_request::<()>(
        crate::wire::TURN_METHOD_ID,
        bytes,
        crate::wire::TURN_LIMITS,
    )
    .unwrap_or_else(|_| cdk_rsx::trap("Invalid Reactor Wire continuation"));
    cdk_rsx::wire::encode_response(
        crate::wire::TURN_METHOD_ID,
        &turn(),
        crate::wire::TURN_LIMITS,
    )
    .unwrap_or_else(|_| cdk_rsx::trap("Reactor Wire continuation encoding failed"))
}
/// Only the installed controller's guarded self-call endpoint invokes this.
pub fn turn() -> bool {
    controller().run_turn()
}
/// Actual controller state, including scheduled timer and in-flight continuation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControllerStats {
    pub immediate_armed: bool,
    pub deadline_armed: bool,
    pub pumping: bool,
    pub continuing: bool,
}
pub fn stats() -> ControllerStats {
    CONTROLLER.with_borrow(|slot| {
        slot.as_ref()
            .map_or_else(ControllerStats::default, |c| ControllerStats {
                immediate_armed: c.immediate.borrow().is_some(),
                deadline_armed: c.deadline.borrow().is_some(),
                pumping: c.pumping.get(),
                continuing: c.continuing.get(),
            })
    })
}
fn controller() -> Rc<Controller> {
    CONTROLLER.with_borrow(|v| v.as_ref().expect("Reactor runtime not restored").clone())
}
impl Controller {
    fn request_wake(self: &Rc<Self>) {
        if self.pumping.get() || self.continuing.get() || self.immediate.borrow().is_some() {
            return;
        }
        let c = self.clone();
        let id = cdk_rsx_timers::set_timer(Duration::ZERO, async move {
            c.immediate.borrow_mut().take();
            c.pump().await;
        });
        *self.immediate.borrow_mut() = Some(id);
    }
    fn arm(self: &Rc<Self>, plan: WakePlan) {
        if plan.immediate && !self.continuing.get() {
            self.request_wake();
        } else if let Some(id) = self.immediate.borrow_mut().take() {
            cdk_rsx_timers::clear_timer(id);
        }
        if self.deadline.borrow().as_ref().map(|v| v.0) == plan.deadline {
            return;
        }
        if let Some((_, id)) = self.deadline.borrow_mut().take() {
            cdk_rsx_timers::clear_timer(id);
        }
        if let Some(at) = plan.deadline {
            let c = self.clone();
            let id = cdk_rsx_timers::set_timer(
                Duration::from_nanos(at.saturating_sub(cdk_rsx::api::time())),
                async move {
                    c.deadline.borrow_mut().take();
                    if !c.continuing.get() {
                        c.pump().await;
                    }
                },
            );
            *self.deadline.borrow_mut() = Some((at, id));
        }
    }
    fn run_turn(self: &Rc<Self>) -> bool {
        if self.pumping.replace(true) {
            return false;
        }
        let plan = checked(crate::profile::measure(
            crate::profile::Phase::ControllerTurn,
            || {
                self.runtime
                    .scheduler
                    .run(cdk_rsx::api::time, || cdk_rsx::api::performance_counter(0))
            },
        ));
        self.pumping.set(false);
        self.arm(plan);
        plan.immediate
    }
    async fn pump(self: Rc<Self>) {
        if self.continuing.replace(true) {
            return;
        }
        let mut reset = ControllerReset {
            controller: self.clone(),
            active: true,
        };
        let mut full = self.run_turn();
        while full {
            let bytes = cdk_rsx::wire::encode_request(
                crate::wire::TURN_METHOD_ID,
                &(),
                crate::wire::TURN_LIMITS,
            )
            .expect("Reactor Wire continuation request");
            let call = cdk_rsx::call::Call::bounded_wait(self.runtime.canister, "reactor_turn")
                .with_raw_args(&bytes);
            full = match call.await {
                Ok(response) => cdk_rsx::wire::decode_response::<bool>(
                    crate::wire::TURN_METHOD_ID,
                    &response.into_bytes(),
                    crate::wire::TURN_LIMITS,
                )
                .unwrap_or(false),
                Err(_) => false,
            };
        }
        reset.finish();
    }
}
struct ControllerReset {
    controller: Rc<Controller>,
    active: bool,
}
impl ControllerReset {
    fn finish(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        self.controller.continuing.set(false);
        self.controller.pumping.set(false);
        self.controller.arm(
            self.controller
                .runtime
                .scheduler
                .refresh(cdk_rsx::api::time()),
        );
    }
}
impl Drop for ControllerReset {
    fn drop(&mut self) {
        self.finish();
    }
}
struct TransportDriver {
    controller: Weak<Controller>,
    kind: Kind,
}
impl Driver for TransportDriver {
    fn owner(&self) -> bool {
        self.controller.strong_count() > 0
    }
    fn readiness(&self, now: u64) -> Readiness {
        let Some(c) = self.controller.upgrade() else {
            return Readiness::default();
        };
        c.runtime.readiness(self.kind, now)
    }
    fn step(&self, p: Priority, now: u64) -> Result<Step> {
        let Some(c) = self.controller.upgrade() else {
            return Ok(Step::done(Readiness::default()));
        };
        let mut launched = false;
        match self.kind {
            Kind::Receive => {
                c.host.process(p, now)?;
            }
            Kind::Publish => {
                c.host.fanout(now)?;
            }
            Kind::Send => {
                if let Some(exchange) = c.host.prepare(p, now)? {
                    launched = true;
                    let host = c.host.clone();
                    cdk_rsx::futures::spawn_migratory(async move {
                        let mut guard = ExchangeGuard {
                            host,
                            exchange: Some(exchange),
                        };
                        let exchange = guard.exchange.as_ref().unwrap();
                        let packet =
                            crate::profile::measure(crate::profile::Phase::WireEncode, || {
                                cdk_rsx::wire::encode_request(
                                    crate::wire::RECEIVE_METHOD_ID,
                                    &exchange.batch,
                                    crate::wire::PAYLOAD_LIMITS,
                                )
                                .expect("bounded Reactor Wire batch")
                            });
                        let call = cdk_rsx::call::Call::bounded_wait(
                            exchange.destination,
                            "reactor_receive",
                        )
                        .change_timeout(exchange.timeout_millis.div_ceil(1000))
                        .with_raw_args(&packet);
                        let ack = match call.await {
                            Ok(r) => {
                                crate::profile::measure(crate::profile::Phase::WireDecode, || {
                                    cdk_rsx::wire::decode_response::<Acknowledgement>(
                                        crate::wire::RECEIVE_METHOD_ID,
                                        &r.into_bytes(),
                                        crate::wire::ACK_LIMITS,
                                    )
                                    .ok()
                                })
                            }
                            Err(_) => None,
                        };
                        guard.finish(ack);
                    });
                }
            }
        }
        Ok(Step {
            readiness: self.readiness(now),
            launched,
        })
    }
}
struct ExchangeGuard {
    host: Rc<dyn Host>,
    exchange: Option<Exchange>,
}
impl ExchangeGuard {
    fn finish(&mut self, ack: Option<Acknowledgement>) {
        if let Some(exchange) = self.exchange.as_mut() {
            checked(self.host.finish(exchange, ack, cdk_rsx::api::time()));
            self.exchange.take();
        }
    }
}
impl Drop for ExchangeGuard {
    fn drop(&mut self) {
        self.finish(None);
    }
}
