//! One shard hosts all seven original generated graphs on one shared runtime.
#![feature(arbitrary_self_types_pointers, allocator_ext)]

mod admissions;
pub mod api;
mod config;
pub mod flows;
#[cfg(feature = "tripwire-workload")]
pub mod ingress;
pub mod ledger;
mod metrics;
#[cfg(feature = "tripwire-workload")]
pub mod protocol;
pub mod root;
pub mod wire;
pub mod workflows;

#[cfg(feature = "instruction-profile")]
#[cdk_rsx::query(evolution)]
fn instruction_profile() -> cdk_rsx_reactor::profile::Snapshot {
    cdk_rsx_reactor::profile::snapshot()
}

mod page_scopes {
    cdk_rsx::page_profile::declare_scope!(pub const START_BODY = 32, "app.start.body");
    cdk_rsx::page_profile::declare_scope!(pub const START_INPUT = 33, "app.start.input");
    cdk_rsx::page_profile::declare_scope!(pub const START_ADMISSION = 34, "app.start.admission");
    cdk_rsx::page_profile::declare_scope!(pub const START_REPLY = 35, "app.start.reply");
}

#[cfg(feature = "tripwire-workload")]
use crate::protocol::Endpoint;
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx_reactor::Result;
#[cfg(not(feature = "tripwire-workload"))]
use cdk_rsx_reactor::typed::Endpoint;
use cdk_rsx_reactor::{Context, Decision};
use cdk_rsx_takt as flow;
#[cfg(feature = "tripwire-workload")]
type ObserveAdmission = protocol::ObserveAdmission;
#[cfg(not(feature = "tripwire-workload"))]
type ObserveAdmission = wire::ObserveInput;
#[cfg(feature = "tripwire-workload")]
type ObserveResponse = protocol::ObserveOutputNumbers;
#[cfg(not(feature = "tripwire-workload"))]
type ObserveResponse = wire::reactor::Response<Nat>;

fn route(
    app: &root::RootView<'_, cdk_rsx_store::Scope<'_>>,
    context: Context,
    route: &str,
    bytes: &[u8],
) -> Result<Decision<Vec<u8>>> {
    let now = cdk_rsx::api::time();
    if route == flow::coordination::ROUTE {
        return app.flows().scheduled_receive(context, bytes, now);
    }
    if route == "work.dispatch" {
        let dispatch = |context: Context, command: wire::CommandRef<'_>| {
            let enabled = app.config().telemetry()?;
            let before = enabled.then(|| cdk_rsx::api::performance_counter(0));
            let result = if app.config().should_reject(command)? {
                Err(wire::DispatchError::App(wire::BusinessError::Unavailable))
            } else {
                app.commands()
                    .dispatch(context.origin.caller, now, command)?
            };
            let metrics = before.map(|before| wire::Metrics {
                instructions: cdk_rsx::api::performance_counter(0) - before,
                elapsed_nanos: 0,
            });
            Ok(Decision::Reply(wire::DispatchOutput {
                result,
                caller: context.origin.caller,
                metrics,
            }))
        };
        #[cfg(feature = "tripwire-workload")]
        return protocol::dispatch_command(context, bytes, dispatch);
        #[cfg(not(feature = "tripwire-workload"))]
        return wire::reactor::dispatch(context, bytes, dispatch);
    }
    if route == "work.observe" {
        let endpoint = Endpoint::<ObserveAdmission, ObserveResponse>::new("work.observe");
        let observe = |context: Context, _| {
            let before = app
                .config()
                .telemetry()?
                .then(|| cdk_rsx::api::performance_counter(0));
            #[cfg(feature = "tripwire-workload")]
            let total = app.select().total_value()?;
            #[cfg(not(feature = "tripwire-workload"))]
            let total = app.select().total()?;
            let metrics = before.map(|before| wire::Metrics {
                instructions: cdk_rsx::api::performance_counter(0) - before,
                elapsed_nanos: 0,
            });
            #[cfg(feature = "tripwire-workload")]
            let reply = ObserveResponse {
                total,
                caller: context.origin.caller,
                metrics,
            };
            #[cfg(not(feature = "tripwire-workload"))]
            let reply = ObserveResponse::new(total, context.origin.caller, metrics);
            Ok(Decision::Reply(reply))
        };
        #[cfg(feature = "tripwire-workload")]
        return endpoint.dispatch(context, bytes, observe);
        #[cfg(not(feature = "tripwire-workload"))]
        return endpoint.dispatch_evolving(context, bytes, &mut [], observe);
    }
    Ok(Decision::Blocked)
}

#[cdk_rsx::update(evolution, name = "addPeer")]
fn add_peer(peer: Principal) -> bool {
    root::with(|app| {
        if cdk_rsx::api::msg_caller() != app.select().owner()? || peer == Principal::anonymous() {
            return Ok(false);
        }
        app.reactor().add_peer(peer, cdk_rsx::api::time())?;
        Ok(true)
    })
}
#[cdk_rsx::update(evolution, name = "setEndpointTelemetry")]
fn set_endpoint_telemetry(enabled: bool) -> bool {
    root::with(|app| {
        if cdk_rsx::api::msg_caller() != app.select().owner()? {
            return Ok(false);
        }
        app.config().set_telemetry(enabled)?;
        Ok(true)
    })
}
#[cdk_rsx::update(evolution)]
fn test_reject_next(count: Nat) -> bool {
    root::with(|app| {
        let Some(count) = count.try_to_u64().and_then(|n| u8::try_from(n).ok()) else {
            return Ok(false);
        };
        if cdk_rsx::api::msg_caller() != app.select().owner()? || count > 10 {
            return Ok(false);
        }
        app.config().reject_next(count)?;
        Ok(true)
    })
}
#[cfg(not(feature = "tripwire-workload"))]
#[cdk_rsx::update(evolution)]
fn start(kind: api::Workflow, #[evolve] args: api::Start) -> api::Admission {
    match start_workflow(kind, args.into()) {
        Ok(id) => api::Admission::Ok(id.into()),
        Err(error) => api::Admission::Err(error),
    }
}
#[cfg(feature = "tripwire-workload")]
#[cdk_rsx::update(tripwire, max_arg_bytes=2*1024*1024)]
fn start(packet: ingress::StartPacket<'_>) -> cdk_rsx::tripwire::StackEncoded<10> {
    let (kind, args) = ingress::request(packet)
        .unwrap_or_else(|error| cdk_rsx::trap(format!("Tripwire admission: {error}")));
    ingress::response(start_workflow(kind, args))
}
#[inline]
fn start_workflow(
    kind: api::Workflow,
    args: admissions::Input,
) -> std::result::Result<u64, flow::Problem> {
    cdk_rsx::page_profile::scope_block!(page_scopes::START_BODY, {
        let caller = cdk_rsx::api::msg_caller();
        let now = cdk_rsx::api::time();
        root::with(|app| {
            let result = cdk_rsx::page_profile::scope_block!(
                page_scopes::START_ADMISSION,
                app.admissions().enqueue(caller, kind, args, now)
            )?;
            cdk_rsx::page_profile::scope_block!(page_scopes::START_REPLY, Ok(result))
        })
    })
}
#[cdk_rsx::query(evolution)]
fn request_status(request: Nat) -> Option<api::RequestStatus> {
    let Some(id) = request.try_to_u64() else {
        return None;
    };
    let caller = cdk_rsx::api::msg_caller();
    root::read(|app| app.admissions().status(caller, id))
}
#[cdk_rsx::query(evolution)]
fn state() -> metrics::Stats {
    let flags = cdk_rsx_reactor::ic::stats();
    root::read(|app| {
        let (admitted, rejected) = app.config().admissions()?;
        let reactor = app.reactor_runtime();
        Ok(metrics::Stats::from_snapshot(metrics::Snapshot {
            admitted,
            rejected,
            queued_requests: app.admissions().queued()?,
            reclaim_pending: false,
            event_waits: app.coordinator().pending()?,
            counts: app.select().counts()?,
            total: app.select().total()?,
            last_caller: app.select().last_caller()?,
            fingerprints: app.commands().retained()?,
            retry_bytes_match: app.config().retry_bytes_match()?,
            runtime: app.flows().runtime().stats()?,
            workflow: app.flows().runtime().workflow_metrics()?,
            transport: app.reactor().stats()?,
            metrics: reactor.metrics(),
            scheduler: reactor.scheduler.stats(),
            immediate_armed: u64::from(flags.immediate_armed || flags.pumping || flags.continuing),
        }))
    })
}

#[cdk_rsx::query(evolution)]
fn takt_inspect(request: flows::InspectionRequest) -> flows::InspectionResponse {
    let caller = cdk_rsx::api::msg_caller();
    root::read(|app| app.flows().inspect(caller, request, cdk_rsx::api::time()))
}

#[cdk_rsx::update(evolution, name = "setWorkflowTracing")]
fn set_workflow_tracing(kind: flows::Workflow, enabled: bool) -> bool {
    root::with(|app| {
        if cdk_rsx::api::msg_caller() != app.select().owner()? {
            return Ok(false);
        }
        app.flows().configure_tracing(kind, enabled)?;
        Ok(true)
    })
}

#[cfg(target_family = "wasm")]
fn start_runtime(app: std::rc::Rc<root::Root>) -> Result<()> {
    use std::rc::Rc;
    let runtime = app.reactor().runtime_handle();
    cdk_rsx_reactor::ic::start(
        app.store().clone(),
        Rc::new(ReactorHost(app.clone())),
        runtime.clone(),
    );
    app.flows().start_drivers(app.store().clone())?;
    let admissions = app.admissions().clone();
    let app_admission = app.clone();
    admissions.start(runtime.scheduler.clone(), move |scope, now| {
        let app_admission = app_admission.view(scope);
        if let Some(admitted) = app_admission
            .admissions()
            .process_one(now, |workflow, seed, now| {
                app_admission.flows().start(workflow, seed, now)
            })?
        {
            app_admission.config().record_admission(admitted)?;
        }
        Ok(())
    });
    cdk_rsx_takt::coordination::start(
        Rc::new(CoordinationHost(app.clone())),
        app.coordinator().runtime_handle(),
    )?;
    app.read(|view| {
        cdk_rsx_rechain::ic::start(view.rechain(), runtime.scheduler.clone());
        Ok(())
    })?;
    let commands = app.commands().clone();
    let prune = commands.clone();
    let cleanup = commands.cleanup_handle();
    cleanup.start(
        runtime.scheduler.clone(),
        move |scope| commands.view(scope).next_expiry(),
        move |scope, now| prune.view(scope).collect(now),
    );
    Ok(())
}
#[cfg(target_family = "wasm")]
struct ReactorHost(std::rc::Rc<root::Root>);
#[cfg(target_family = "wasm")]
impl cdk_rsx_reactor::ic::Host for ReactorHost {
    fn receive(
        &self,
        cap: &cdk_rsx_store::Scope<'_>,
        sender: Principal,
        batch: cdk_rsx_reactor::wire::BatchRef<'_>,
        now: u64,
    ) -> Result<cdk_rsx_reactor::Acknowledgement> {
        cdk_rsx_reactor::profile::scoped(cdk_rsx_reactor::profile::Operation::Receive, |scope| {
            scope.body(|| {
                self.0
                    .view(cap)
                    .reactor()
                    .receive(sender, batch, now, || cdk_rsx::api::performance_counter(0))
            })
        })
    }
    fn process(
        &self,
        cap: &cdk_rsx_store::Scope<'_>,
        p: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<bool> {
        cdk_rsx_reactor::profile::scoped(cdk_rsx_reactor::profile::Operation::Process, |scope| {
            scope.body(|| {
                self.0
                    .view(cap)
                    .reactor()
                    .process_one(p, now, |context, name, bytes| {
                        cdk_rsx_reactor::profile::measure(
                            cdk_rsx_reactor::profile::Phase::Router,
                            || route(&self.0.view(cap), context, name, bytes),
                        )
                    })
            })
        })
    }
    fn fanout(&self, cap: &cdk_rsx_store::Scope<'_>, now: u64) -> Result<bool> {
        cdk_rsx_reactor::profile::scoped(cdk_rsx_reactor::profile::Operation::Fanout, |scope| {
            scope.body(|| self.0.view(cap).reactor().fanout_one(now))
        })
    }
    fn prepare(
        &self,
        cap: &cdk_rsx_store::Scope<'_>,
        p: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<Option<cdk_rsx_reactor::Exchange>> {
        cdk_rsx_reactor::profile::scoped(cdk_rsx_reactor::profile::Operation::Prepare, |scope| {
            scope.body(|| self.0.view(cap).reactor().prepare_exchange(p, now))
        })
    }
    fn finish(
        &self,
        cap: &cdk_rsx_store::Scope<'_>,
        exchange: &mut cdk_rsx_reactor::Exchange,
        ack: Option<cdk_rsx_reactor::Acknowledgement>,
        _disposition: cdk_rsx_reactor::ic::PhysicalDisposition,
        now: u64,
    ) -> Result<()> {
        cdk_rsx_reactor::profile::scoped(cdk_rsx_reactor::profile::Operation::Finish, |scope| {
            scope.body(|| {
                self.0
                    .view(cap)
                    .reactor()
                    .finish_exchange(exchange, ack, now)
            })
        })
    }
}
#[cfg(target_family = "wasm")]
struct CoordinationHost(std::rc::Rc<root::Root>);
#[cfg(target_family = "wasm")]
impl cdk_rsx_takt::coordination::Host for CoordinationHost {
    fn step(&self, cap: &cdk_rsx_store::Scope<'_>, now: u64) -> Result<()> {
        self.0
            .view(cap)
            .coordinator()
            .process_one(now, |key, producer, bytes| {
                self.0.view(cap).flows().signal(key, producer, bytes, now)
            })?;
        Ok(())
    }
}
#[cfg(not(feature = "tripwire"))]
#[cdk_rsx::update(raw, max_arg_bytes=cdk_rsx_reactor::wire::MAX_WIRE_BYTES)]
fn reactor_receive(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::receive_wire(cdk_rsx::api::msg_caller(), &bytes)
}
#[cfg(not(feature = "tripwire"))]
#[cdk_rsx::update(raw, max_arg_bytes=cdk_rsx_reactor::wire::MAX_TURN_WIRE_BYTES, guard=reactor_self)]
fn reactor_turn(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::turn_wire(&bytes)
}
#[cfg(feature = "tripwire")]
#[cdk_rsx::update(tripwire, max_arg_bytes=cdk_rsx_reactor::tripwire::MAX_ENVELOPE_BYTES)]
fn reactor_receive(packet: cdk_rsx_reactor::tripwire::EnvelopePacket<'_>) -> Vec<u8> {
    cdk_rsx_reactor::ic::receive_tripwire(cdk_rsx::api::msg_caller(), packet)
}
#[cfg(feature = "tripwire")]
#[cdk_rsx::update(tripwire, max_arg_bytes=cdk_rsx_reactor::wire::MAX_TURN_WIRE_BYTES, guard=reactor_self)]
fn reactor_turn(packet: cdk_rsx_reactor::tripwire::TurnPacket<'_>) -> Vec<u8> {
    cdk_rsx_reactor::ic::turn_tripwire(packet)
}
fn reactor_self() -> std::result::Result<(), String> {
    if cdk_rsx::api::msg_caller() == cdk_rsx::api::canister_self() {
        Ok(())
    } else {
        Err("Reactor continuation is private".into())
    }
}
#[cdk_rsx::query(evolution)]
fn get_blocks(
    requests: Vec<cdk_rsx_rechain::wire::TransactionRange>,
    chain: Option<u8>,
) -> cdk_rsx_rechain::wire::GetBlocksResponse {
    root::read(|app| {
        app.rechain().wire_get_blocks(
            &requests,
            chain,
            &cdk_rsx_rechain::ReadContext::from_system(),
        )
    })
}
#[cdk_rsx::query(evolution)]
fn get_chain_info(
    request: cdk_rsx_rechain::wire::GetChainInfoArgs,
    chain: Option<u8>,
) -> std::result::Result<cdk_rsx_rechain::wire::ChainInfo, cdk_rsx_rechain::wire::ChainError> {
    root::read(|app| {
        app.rechain()
            .wire_chain_info(cdk_rsx::api::canister_self(), &request, chain)
    })
}
#[cdk_rsx::query(evolution)]
fn get_format() -> cdk_rsx_rechain::wire::Format {
    cdk_rsx_rechain::wire::format()
}
#[cdk_rsx::query(evolution)]
fn get_tip_certificate(
    chain: Option<u8>,
) -> std::result::Result<
    Option<cdk_rsx_rechain::wire::DataCertificate>,
    cdk_rsx_rechain::wire::ChainError,
> {
    cdk_rsx_rechain::ic::get_tip_certificate(chain)
}
#[cdk_rsx::update(evolution, guard=cdk_rsx::guards::controller)]
fn rechain_retry_maintenance() {
    cdk_rsx_rechain::ic::retry_maintenance()
}

#[cfg(test)]
mod tests;
