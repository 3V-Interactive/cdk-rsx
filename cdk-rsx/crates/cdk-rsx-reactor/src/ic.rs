//! One coalesced controller, serial fresh-message continuations and parallel peer I/O.
//! Host callbacks operate directly on the canister-local heap services.
use crate::Result;
use crate::transport::TransportKind as Kind;
use crate::{
    Acknowledgement, Exchange, Priority, QueuedReply, Reactor, Runtime,
    scheduler::{Driver, Readiness, Step, WakePlan},
};
use cdk_rsx::dispatch;
use cdk_rsx_store::{ReadScope, Scope, Store};
use cdk_rsx_timers::TimerId;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::Duration,
};

/// Evidence about physical delivery, separate from a usable transport ACK.
///
/// `SYS_UNKNOWN` and abandonment retain possible late request/callee work even
/// though the IC delivers at most one response callback to the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalDisposition {
    NotDispatched,
    ReplyReceived,
    DefiniteReject,
    UnknownOrAbandoned,
}
impl PhysicalDisposition {
    /// Whether this event proves the current delivery reservation may retire.
    /// This does not acknowledge a frame or establish its business outcome.
    pub const fn retires_delivery_debt(self) -> bool {
        matches!(
            self,
            Self::NotDispatched | Self::ReplyReceived | Self::DefiniteReject
        )
    }

    /// Classify the raw call result before decoding can erase its provenance.
    pub fn from_call_failure(error: &cdk_rsx::call::CallFailed) -> Self {
        use cdk_rsx::call::CallFailed;
        match error {
            CallFailed::ResponseLimitExceeded(_) => Self::ReplyReceived,
            CallFailed::DispatchPaused(_)
            | CallFailed::InsufficientLiquidCycleBalance(_)
            | CallFailed::CallPerformFailed(_) => Self::NotDispatched,
            CallFailed::CallRejected(rejection) => {
                rejected_disposition(rejection.raw_reject_code(), rejection.is_cleanup())
            }
        }
    }
}
fn rejected_disposition(code: u32, cleanup: bool) -> PhysicalDisposition {
    if !cleanup && matches!(code, 1..=5) {
        PhysicalDisposition::DefiniteReject
    } else {
        PhysicalDisposition::UnknownOrAbandoned
    }
}
fn decode_reply(bytes: &[u8]) -> (Option<Acknowledgement>, PhysicalDisposition) {
    #[cfg(feature = "tripwire")]
    let ack = crate::tripwire::decode_ack(bytes);
    #[cfg(not(feature = "tripwire"))]
    let ack = crate::wire::decode_ack(bytes).ok();
    (ack, PhysicalDisposition::ReplyReceived)
}

/// Host integration over one borrowed actor frame. No callback retains it.
pub trait Host: 'static {
    fn receive(
        &self,
        scope: &Scope<'_>,
        sender: cdk_rsx::Principal,
        batch: crate::wire::BatchRef<'_>,
        now: u64,
    ) -> Result<Acknowledgement>;
    fn process(&self, scope: &Scope<'_>, priority: Priority, now: u64) -> Result<bool>;
    fn fanout(&self, scope: &Scope<'_>, now: u64) -> Result<bool>;
    fn prepare(&self, scope: &Scope<'_>, priority: Priority, now: u64) -> Result<Option<Exchange>>;
    fn finish(
        &self,
        scope: &Scope<'_>,
        exchange: &mut Exchange,
        ack: Option<Acknowledgement>,
        disposition: PhysicalDisposition,
        now: u64,
    ) -> Result<()>;
}
thread_local! {static CONTROLLER:RefCell<Option<Rc<Controller>>>=const{RefCell::new(None)};}
struct Controller {
    store: Store,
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
// The only frame-opening boundaries are controller entry and callback completion.
// Driver/Host calls below reuse the supplied capability and never open a frame.
fn write_frame<R>(store: &Store, f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
    store.with(|scope| Ok(f(scope)))?
}
fn read_frame<R>(store: &Store, f: impl for<'s> FnOnce(&ReadScope<'s>) -> Result<R>) -> Result<R> {
    store.read(|scope| Ok(f(scope)))?
}
// IC time is constant during one physical execution, including DTS slices.
// Keep this lazy clock local to the synchronous scheduler invocation: logical
// methods and their continuations can span different physical executions.
pub(super) fn turn_clock(mut read: impl FnMut() -> u64) -> impl FnMut() -> u64 {
    let mut now = None;
    move || *now.get_or_insert_with(&mut read)
}
pub fn start(store: Store, host: Rc<dyn Host>, runtime: Rc<Runtime>) {
    let c = Rc::new(Controller {
        store,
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
    dispatch::set_resume_hook(Some(resume_dispatch));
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
    c.arm(checked(read_frame(&c.store, |scope| {
        Ok(c.runtime.scheduler.refresh(scope, cdk_rsx::api::time()))
    })));
}
pub fn receive(sender: cdk_rsx::Principal, batch: crate::wire::BatchRef<'_>) -> Acknowledgement {
    let c = controller();
    checked(write_frame(&c.store, |scope| {
        c.host.receive(scope, sender, batch, cdk_rsx::api::time())
    }))
}
#[cfg(not(feature = "tripwire"))]
pub fn receive_wire(sender: cdk_rsx::Principal, bytes: &[u8]) -> Vec<u8> {
    let batch = crate::wire::peer::decode_receive_batch(bytes)
        .unwrap_or_else(|_| cdk_rsx::trap("Invalid Reactor Wire batch"));
    let ack = receive(sender, batch);
    crate::wire::encode_ack(&ack)
        .unwrap_or_else(|_| cdk_rsx::trap("Reactor Wire acknowledgement encoding failed"))
}
#[cfg(not(feature = "tripwire"))]
pub fn turn_wire(bytes: &[u8]) -> Vec<u8> {
    crate::wire::peer::decode_turn_request(bytes)
        .unwrap_or_else(|_| cdk_rsx::trap("Invalid Reactor Wire continuation"));
    crate::wire::peer::encode_turn_reply(turn())
        .unwrap_or_else(|_| cdk_rsx::trap("Reactor Wire continuation encoding failed"))
}

#[cfg(feature = "tripwire")]
pub fn receive_tripwire(
    sender: cdk_rsx::Principal,
    packet: crate::tripwire::EnvelopePacket<'_>,
) -> Vec<u8> {
    let batch =
        crate::wire::BatchRef::from_envelope(packet).expect("bounded Tripwire peer envelope");
    crate::tripwire::encode_ack(&receive(sender, batch))
}
#[cfg(feature = "tripwire")]
pub fn turn_tripwire(_: crate::tripwire::TurnPacket<'_>) -> Vec<u8> {
    crate::tripwire::encode_turn_reply(turn())
}
fn encode_turn_request() -> Vec<u8> {
    #[cfg(feature = "tripwire")]
    {
        crate::tripwire::encode_turn()
    }
    #[cfg(not(feature = "tripwire"))]
    {
        crate::wire::peer::encode_turn_request().expect("Reactor continuation request")
    }
}
fn decode_turn_response(bytes: &[u8]) -> bool {
    #[cfg(feature = "tripwire")]
    {
        crate::tripwire::decode_turn_reply(bytes).unwrap_or(false)
    }
    #[cfg(not(feature = "tripwire"))]
    {
        crate::wire::peer::decode_turn_reply(bytes).unwrap_or(false)
    }
}
fn encode_batch_request(batch: &crate::SharedBatch) -> Vec<u8> {
    #[cfg(feature = "tripwire")]
    {
        crate::tripwire::encode_envelope(batch)
    }
    #[cfg(not(feature = "tripwire"))]
    {
        crate::wire::encode_receive_batch(batch).expect("bounded Reactor Wire batch")
    }
}
/// Only the installed controller's guarded self-call endpoint invokes this.
pub fn turn() -> bool {
    !dispatch::is_paused() && controller().run_turn()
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
/// Detach the old controller and its scheduled futures before service Drop.
pub fn shutdown() -> Result<()> {
    shutdown_checked(|controller| {
        read_frame(&controller.store, |scope| controller.runtime.view(scope).assert_drained())
    })
}
/// Opt-in teardown after `ReactorView::assert_reader_upgrade_ready` and the
/// host's business-drain check. Only future-reader inbox work may remain.
pub fn shutdown_for_reader_upgrade() -> Result<()> {
    shutdown_checked(|controller| {
        read_frame(&controller.store, |scope| {
            controller.runtime.view(scope).assert_reader_upgrade_ready()
        })
    })
}

/// Detach a controller whose only pending transport is the composing owner's
/// exact queued replies. The root must also run its normal executor and callback
/// admission checks before teardown.
pub fn shutdown_for_queued_reply_upgrade(
    reactor: &Reactor,
    expected: impl FnOnce(&ReadScope<'_>) -> Result<Vec<QueuedReply>>,
) -> Result<()> {
    if is_shutdown() {
        return Err(crate::Error::InvalidInput("queued-reply KEEP needs a bound Reactor controller"));
    }
    shutdown_checked(|controller| {
        if !Rc::ptr_eq(&reactor.runtime_handle(), &controller.runtime) {
            return Err(crate::Error::InvalidInput("queued-reply KEEP uses another Reactor controller"));
        }
        read_frame(&controller.store, |scope| {
            let replies = expected(scope)?;
            if !replies.is_empty() && !dispatch::is_paused() {
                return Err(crate::Error::InvalidInput("queued-reply KEEP requires paused dispatch"));
            }
            reactor.view(scope).check_queued_reply_upgrade(&replies)
        })?;
        controller.runtime.clear_watches();
        Ok(())
    })
}

fn shutdown_checked(check: impl FnOnce(&Controller) -> Result<()>) -> Result<()> {
    let state = stats();
    if state.pumping || state.continuing {
        return Err(crate::Error::InvalidInput(
            "Reactor controller is physically active",
        ));
    }
    CONTROLLER.with_borrow(|saved| -> Result<()> {
        if let Some(controller) = saved {
            check(controller)?;
        }
        Ok(())
    })?;
    let controller = CONTROLLER.with_borrow_mut(Option::take);
    if let Some(controller) = controller {
        dispatch::set_resume_hook(None);
        controller.runtime.scheduler.clear_wake();
        controller.cancel_immediate();
        controller.cancel_deadline();
        controller.runtime.shutdown()?;
    }
    Ok(())
}
/// Allocation-free inspection for the root's explicit transient inventory.
pub fn is_shutdown() -> bool {
    CONTROLLER.with_borrow(Option::is_none)
}
fn controller() -> Rc<Controller> {
    CONTROLLER.with_borrow(|v| v.as_ref().expect("Reactor runtime not restored").clone())
}
fn resume_dispatch() {
    let controller = controller();
    controller.runtime.scheduler.dispatch_resumed();
    // A pre-pause delayed retry must not postpone the first turn after resume.
    controller.cancel_immediate();
    controller.request_wake();
}
/// How long the controller waits to pump again after the SDK discarded one
/// of its timers without running it.
const LOST_WAKE_RETRY: Duration = Duration::from_secs(60);

/// Captured by each controller timer. The SDK drops a timer unrun when its
/// message traps or its self-call is rejected for good. Rollback restores the
/// saved handle in both cases, so the controller must forget it here.
struct Wake<const DEADLINE: bool>(Option<Rc<Controller>>);
impl<const DEADLINE: bool> Wake<DEADLINE> {
    fn begin(mut self) -> Rc<Controller> {
        self.0.take().expect("a controller wake starts once")
    }
}
impl<const DEADLINE: bool> Drop for Wake<DEADLINE> {
    fn drop(&mut self) {
        let Some(controller) = self.0.take() else {
            return;
        };
        // The controller's own cancellations take the handle before clearing
        // the timer. A handle that is still saved names this discarded timer.
        let stale = if DEADLINE {
            controller.deadline.borrow_mut().take().is_some()
        } else {
            controller.immediate.borrow_mut().take().is_some()
        };
        if stale && controller.immediate.borrow().is_none() && !dispatch::is_paused() {
            controller.wake_after(LOST_WAKE_RETRY);
        }
    }
}
impl Controller {
    fn request_wake(self: &Rc<Self>) {
        if self.pumping.get()
            || self.continuing.get()
            || self.immediate.borrow().is_some()
            || dispatch::is_paused()
        {
            return;
        }
        self.wake_after(Duration::ZERO);
    }
    fn wake_after(self: &Rc<Self>, delay: Duration) {
        let wake = Wake::<false>(Some(self.clone()));
        let id = cdk_rsx_timers::set_timer(delay, async move {
            let c = wake.begin();
            c.immediate.borrow_mut().take();
            c.pump().await;
        });
        *self.immediate.borrow_mut() = Some(id);
    }
    // Release the handle borrow before the timer drops its captured wake.
    fn cancel_immediate(&self) {
        let id = self.immediate.borrow_mut().take();
        if let Some(id) = id {
            cdk_rsx_timers::clear_timer(id);
        }
    }
    fn cancel_deadline(&self) {
        let saved = self.deadline.borrow_mut().take();
        if let Some((_, id)) = saved {
            cdk_rsx_timers::clear_timer(id);
        }
    }
    fn arm(self: &Rc<Self>, plan: WakePlan) {
        if dispatch::is_paused() {
            return;
        }
        if plan.immediate && !self.continuing.get() {
            self.request_wake();
        } else {
            self.cancel_immediate();
        }
        if self.deadline.borrow().as_ref().map(|v| v.0) == plan.deadline {
            return;
        }
        self.cancel_deadline();
        if let Some(at) = plan.deadline {
            let wake = Wake::<true>(Some(self.clone()));
            let id = cdk_rsx_timers::set_timer(
                Duration::from_nanos(at.saturating_sub(cdk_rsx::api::time())),
                async move {
                    let c = wake.begin();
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
                write_frame(&self.store, |scope| {
                    self.runtime
                        .scheduler
                        .run(scope, turn_clock(cdk_rsx::api::time), || {
                            cdk_rsx::api::performance_counter(0)
                        })
                })
            },
        ));
        self.pumping.set(false);
        self.arm(plan);
        plan.immediate
    }
    async fn pump(self: Rc<Self>) {
        if dispatch::is_paused() || self.continuing.replace(true) {
            return;
        }
        let mut reset = ControllerReset {
            controller: self.clone(),
            active: true,
        };
        let mut full = self.run_turn();
        while full && !dispatch::is_paused() {
            let bytes = encode_turn_request();
            let call = cdk_rsx::call::Call::bounded_wait(self.runtime.canister, "reactor_turn")
                .with_raw_args(&bytes)
                .with_response_limits(crate::wire::TURN_LIMITS);
            full = match call.await {
                Ok(response) => decode_turn_response(&response.into_bytes()),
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
        self.controller
            .arm(checked(read_frame(&self.controller.store, |scope| {
                Ok(self
                    .controller
                    .runtime
                    .scheduler
                    .refresh(scope, cdk_rsx::api::time()))
            })));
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
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness {
        let Some(c) = self.controller.upgrade() else {
            return Readiness::default();
        };
        checked(c.runtime.view(scope).readiness(self.kind, now))
    }
    fn step(&self, scope: &Scope<'_>, p: Priority, now: u64) -> Result<Step> {
        let Some(c) = self.controller.upgrade() else {
            return Ok(Step::done(Readiness::default()));
        };
        let mut launched = false;
        match self.kind {
            Kind::Receive => {
                c.host.process(scope, p, now)?;
            }
            Kind::Publish => {
                c.host.fanout(scope, now)?;
            }
            Kind::Send => {
                if let Some(exchange) = c.host.prepare(scope, p, now)? {
                    launched = true;
                    let host = c.host.clone();
                    let store = c.store.clone();
                    cdk_rsx::futures::spawn_migratory(async move {
                        let mut guard = ExchangeGuard {
                            store,
                            host,
                            exchange: Some(exchange),
                        };
                        let exchange = guard.exchange.as_ref().unwrap();
                        let packet =
                            crate::profile::measure(crate::profile::Phase::WireEncode, || {
                                encode_batch_request(&exchange.batch)
                            });
                        let call = cdk_rsx::call::Call::bounded_wait(
                            exchange.destination,
                            "reactor_receive",
                        )
                        .change_timeout(exchange.timeout_millis.div_ceil(1000))
                        .take_raw_args(packet)
                        .with_response_limits(crate::wire::ACK_LIMITS);
                        #[cfg(feature = "tripwire")]
                        let result = call
                            .into_future_with_response_buffer::<{
                                crate::tripwire::AckPacket::FIXED_LEN
                                    + 3 * (1 + std::mem::size_of::<u64>())
                            }>()
                            .await;
                        #[cfg(not(feature = "tripwire"))]
                        let result = call.await;
                        let (ack, disposition) = match result {
                            Ok(response) => {
                                crate::profile::measure(crate::profile::Phase::WireDecode, || {
                                    decode_reply(response.as_ref())
                                })
                            }
                            Err(error) => (None, PhysicalDisposition::from_call_failure(&error)),
                        };
                        guard.finish(ack, disposition);
                    });
                }
            }
        }
        Ok(Step {
            readiness: self.readiness(&scope.read_only(), now),
            launched,
        })
    }
}
struct ExchangeGuard {
    store: Store,
    host: Rc<dyn Host>,
    exchange: Option<Exchange>,
}
impl ExchangeGuard {
    fn finish(&mut self, ack: Option<Acknowledgement>, disposition: PhysicalDisposition) {
        if let Some(exchange) = self.exchange.as_mut() {
            checked(write_frame(&self.store, |scope| {
                self.host
                    .finish(scope, exchange, ack, disposition, cdk_rsx::api::time())
            }));
            self.exchange.take();
        }
    }
}
impl Drop for ExchangeGuard {
    fn drop(&mut self) {
        self.finish(None, PhysicalDisposition::UnknownOrAbandoned);
    }
}

#[cfg(test)]
mod physical_completion_tests {
    use super::*;
    use cdk_rsx::call::{
        CallFailed, CallPerformFailed, CallRejected, DispatchPaused,
        InsufficientLiquidCycleBalance, ResponseLimitExceeded,
    };

    #[test]
    fn known_rejects_finish_delivery_without_becoming_business_acks() {
        for code in 1..=5 {
            let error =
                CallFailed::CallRejected(CallRejected::with_rejection(code, "peer reject".into()));
            assert_eq!(
                PhysicalDisposition::from_call_failure(&error),
                PhysicalDisposition::DefiniteReject
            );
        }
    }

    #[test]
    fn unknown_rejects_keep_the_delivery_tail_reservation() {
        for code in [0, 6, 7, u32::MAX] {
            let error =
                CallFailed::CallRejected(CallRejected::with_rejection(code, "unclassified".into()));
            assert_eq!(
                PhysicalDisposition::from_call_failure(&error),
                PhysicalDisposition::UnknownOrAbandoned
            );
        }
    }

    #[test]
    fn cleanup_origin_never_turns_a_placeholder_code_into_a_terminal_reject() {
        for code in [0, 1, 2, 3, 4, 5, 6, 7, u32::MAX] {
            assert_eq!(
                rejected_disposition(code, true),
                PhysicalDisposition::UnknownOrAbandoned
            );
        }
    }

    #[test]
    fn failures_before_dispatch_can_retire_the_reserved_delivery() {
        for error in [
            CallFailed::DispatchPaused(DispatchPaused),
            CallFailed::InsufficientLiquidCycleBalance(InsufficientLiquidCycleBalance {
                available: 1,
                required: 2,
            }),
            CallFailed::CallPerformFailed(CallPerformFailed),
        ] {
            assert_eq!(
                PhysicalDisposition::from_call_failure(&error),
                PhysicalDisposition::NotDispatched
            );
        }
    }

    #[test]
    fn local_response_size_rejection_still_means_a_reply_was_received() {
        let error = CallFailed::ResponseLimitExceeded(ResponseLimitExceeded {
            actual: 1024,
            limit: 512,
        });
        assert_eq!(
            PhysicalDisposition::from_call_failure(&error),
            PhysicalDisposition::ReplyReceived
        );
    }

    #[test]
    fn valid_ack_variants_preserve_transport_meaning_independently_of_delivery() {
        for ack in [
            Acknowledgement::Accepted(Vec::new()),
            Acknowledgement::Accepted(vec![crate::wire::Prefix {
                priority: Priority::Interactive,
                accepted: 17,
            }]),
            Acknowledgement::Rejected(crate::wire::Rejection::Unauthorized),
        ] {
            #[cfg(feature = "tripwire")]
            let bytes = crate::tripwire::encode_ack(&ack);
            #[cfg(not(feature = "tripwire"))]
            let bytes = crate::wire::encode_ack(&ack).unwrap();
            #[cfg(feature = "tripwire")]
            if matches!(&ack, Acknowledgement::Accepted(prefixes) if prefixes.is_empty()) {
                assert_eq!(bytes, [0]);
            }
            assert_eq!(
                decode_reply(&bytes),
                (Some(ack), PhysicalDisposition::ReplyReceived)
            );
        }
    }

    #[test]
    fn malformed_replies_retire_delivery_without_an_ack() {
        #[cfg(feature = "tripwire")]
        let malformed = [Vec::new(), vec![255], vec![0, 0], vec![1, 0]];
        #[cfg(not(feature = "tripwire"))]
        let malformed = {
            let ack = Acknowledgement::Accepted(Vec::new());
            let mut trailing = crate::wire::encode_ack(&ack).unwrap();
            let mut wrong_method = trailing.clone();
            wrong_method[2..10].copy_from_slice(&crate::wire::TURN_METHOD_ID.to_le_bytes());
            trailing.push(0);
            [Vec::new(), vec![0], wrong_method, trailing]
        };
        for bytes in malformed {
            assert_eq!(
                decode_reply(&bytes),
                (None, PhysicalDisposition::ReplyReceived)
            );
        }
    }

    #[test]
    fn delivery_retirement_requires_positive_classification() {
        for disposition in [
            PhysicalDisposition::NotDispatched,
            PhysicalDisposition::ReplyReceived,
            PhysicalDisposition::DefiniteReject,
        ] {
            assert!(disposition.retires_delivery_debt());
        }
        assert!(!PhysicalDisposition::UnknownOrAbandoned.retires_delivery_debt());
    }
}
