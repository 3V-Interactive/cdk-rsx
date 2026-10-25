//! One shard hosts all seven original generated graphs on one shared runtime.

#[cfg(feature = "admission-profile")]
mod admission_profile;
#[cfg(feature = "codec-qualification")]
mod codec_qualification;
#[cfg(feature = "codec-diagnostics")]
#[cdk_rsx::query]
fn codec_pool_profile() -> cdk_rsx::CodecHeapProfile {
    cdk_rsx::codec_heap_profile()
}
pub mod api;
#[cfg(feature = "admission-profile")]
#[cdk_rsx::query]
fn start_phase_profile() -> admission_profile::Phases {
    admission_profile::snapshot()
}
mod config;
pub mod flows;
pub mod ledger;
mod metrics;
pub mod root;
pub mod wire;
pub mod workflows;

#[cfg(feature = "instruction-profile")]
#[cdk_rsx::query]
fn instruction_profile() -> hrrt_reactor::profile::Snapshot {
    hrrt_reactor::profile::snapshot()
}

mod page_scopes {
    cdk_rsx::page_profile::declare_scope!(pub const START_BODY = 32, "app.start.body");
    cdk_rsx::page_profile::declare_scope!(pub const START_INPUT = 33, "app.start.input");
    cdk_rsx::page_profile::declare_scope!(pub const START_ADMISSION = 34, "app.start.admission");
    cdk_rsx::page_profile::declare_scope!(pub const START_REPLY = 35, "app.start.reply");
}

use cdk_rsx::{Principal, wire::Nat};
use hrrt_common::Result;
use hrrt_reactor::{Context, Decision, typed::Endpoint};
use hrrt_takt as flow;

cdk_rsx::heap_canister! { init=crate::root::initialize, arguments=(Principal,Nat,u64,Nat,Nat,Nat) }

fn route(
    app: &root::Root,
    context: Context,
    route: &str,
    bytes: &[u8],
) -> Result<Decision<Vec<u8>>> {
    let now = cdk_rsx::api::time();
    if route == flow::coordination::ROUTE {
        return app.flows().scheduled_receive(context, bytes, now);
    }
    if route == "work.dispatch" {
        return Endpoint::<wire::Command, wire::DispatchOutput>::new("work.dispatch").dispatch(
            context,
            bytes,
            |context, command| {
                let enabled = app.config().telemetry()?;
                let before = enabled.then(|| cdk_rsx::api::performance_counter(0));
                let result = if app.config().should_reject(&command) {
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
            },
        );
    }
    if route == "work.observe" {
        return Endpoint::<wire::ObserveInput, wire::ObserveOutput>::new("work.observe").dispatch(
            context,
            bytes,
            |context, _| {
                let before = app
                    .config()
                    .telemetry()?
                    .then(|| cdk_rsx::api::performance_counter(0));
                let total = app.select().total()?;
                let metrics = before.map(|before| wire::Metrics {
                    instructions: cdk_rsx::api::performance_counter(0) - before,
                    elapsed_nanos: 0,
                });
                Ok(Decision::Reply(wire::ObserveOutput {
                    total,
                    caller: context.origin.caller,
                    metrics,
                }))
            },
        );
    }
    Ok(Decision::Blocked)
}

#[cdk_rsx::update(name = "addPeer")]
fn add_peer(peer: Principal) -> bool {
    root::with(|app| {
        if cdk_rsx::api::msg_caller() != app.select().owner()? || peer == Principal::anonymous() {
            return Ok(false);
        }
        app.reactor().add_peer(peer, cdk_rsx::api::time())?;
        Ok(true)
    })
}
#[cdk_rsx::update(name = "setEndpointTelemetry")]
fn set_endpoint_telemetry(enabled: bool) -> bool {
    root::with(|app| {
        if cdk_rsx::api::msg_caller() != app.select().owner()? {
            return Ok(false);
        }
        app.config().set_telemetry(enabled)?;
        Ok(true)
    })
}
#[cdk_rsx::update]
fn test_reject_next(count: Nat) -> bool {
    root::with(|app| {
        let Some(count) = count.try_to_u64().and_then(|n| u8::try_from(n).ok()) else {
            return Ok(false);
        };
        if cdk_rsx::api::msg_caller() != app.select().owner()? || count > 10 {
            return Ok(false);
        }
        app.config().reject_next(count);
        Ok(true)
    })
}
#[cfg_attr(
    any(not(target_family = "wasm"), not(feature = "admission-profile")),
    cdk_rsx::update
)]
fn start(kind: api::Workflow, args: api::Start) -> api::Admission {
    cdk_rsx::page_profile::scope_block!(page_scopes::START_BODY, {
        let caller = cdk_rsx::api::msg_caller();
        let now = cdk_rsx::api::time();
        let (Some(run), Some(job), Some(units), Some(delay)) = (
            args.run.try_to_u64(),
            args.job.try_to_u64(),
            args.units.try_to_u64(),
            args.delay_millis.try_to_u64(),
        ) else {
            return api::Admission::Err(flow::Problem::Busy);
        };
        root::with(|app| {
            if caller != app.select().owner()?
                || delay > 60_000
                || run > 1_000_000
                || job > 1_000_000
            {
                return Ok(api::Admission::Err(flow::Problem::Busy));
            }
            let result = cdk_rsx::page_profile::scope_block!(page_scopes::START_ADMISSION, {
                app.flows().start(
                    kind,
                    cdk_rsx::page_profile::scope_block!(
                        page_scopes::START_INPUT,
                        workflows::Seed {
                            caller,
                            run,
                            job,
                            left: args.left,
                            right: args.right,
                            child: args.child,
                            units,
                            wake_at: now + delay * 1_000_000,
                            created_at: now,
                            expires_at: now + 23 * 60 * 60 * 1_000_000_000,
                            topic: vec![],
                        }
                    ),
                    now,
                )
            })?;
            cdk_rsx::page_profile::scope_block!(page_scopes::START_REPLY, {
                app.config().record_admission(result.is_ok());
                Ok(match result {
                    Ok(id) => api::Admission::Ok(id.into()),
                    Err(error) => api::Admission::Err(error),
                })
            })
        })
    })
}
#[cdk_rsx::query]
fn state() -> metrics::Stats {
    let flags = hrrt_reactor::ic::stats();
    root::read(|app| {
        let (admitted, rejected) = app.config().admissions();
        let reactor = app.reactor().runtime_handle();
        Ok(metrics::Stats::from_snapshot(metrics::Snapshot {
            admitted,
            rejected,
            event_waits: app.coordinator().pending()?,
            counts: app.select().counts()?,
            total: app.select().total()?,
            last_caller: app.select().last_caller()?,
            fingerprints: app.commands().retained()?,
            retry_bytes_match: app.config().retry_bytes_match(),
            runtime: app.flows().runtime().stats()?,
            workflow: app.flows().runtime().workflow_metrics(),
            transport: app.reactor().stats()?,
            metrics: reactor.metrics(),
            scheduler: reactor.scheduler.stats(),
            immediate_armed: u64::from(flags.immediate_armed || flags.pumping || flags.continuing),
        }))
    })
}

#[cdk_rsx::query]
fn takt_inspect(request: flows::InspectionRequest) -> flows::InspectionResponse {
    let caller = cdk_rsx::api::msg_caller();
    root::read(|app| app.flows().inspect(caller, request, cdk_rsx::api::time()))
}

#[cdk_rsx::update(name = "setWorkflowTracing")]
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
    hrrt_reactor::ic::start(Rc::new(ReactorHost(app.clone())), runtime.clone());
    app.flows().start_drivers()?;
    hrrt_takt::coordination::start(
        Rc::new(CoordinationHost(app.clone())),
        app.coordinator().runtime_handle(),
    )?;
    hrrt_rechain::ic::start(app.rechain().clone(), runtime.scheduler.clone());
    let commands = app.commands().clone();
    let prune = commands.clone();
    let cleanup = commands.cleanup_handle();
    cleanup.start(
        runtime.scheduler.clone(),
        move || commands.next_expiry(),
        move |now| prune.collect(now),
    );
    Ok(())
}
#[cfg(target_family = "wasm")]
struct ReactorHost(std::rc::Rc<root::Root>);
#[cfg(target_family = "wasm")]
impl hrrt_reactor::ic::Host for ReactorHost {
    fn receive(
        &self,
        sender: Principal,
        batch: hrrt_reactor::wire::BatchRef<'_>,
        now: u64,
    ) -> Result<hrrt_reactor::Acknowledgement> {
        hrrt_reactor::profile::scoped(hrrt_reactor::profile::Operation::Receive, |scope| {
            scope.body(|| {
                self.0
                    .reactor()
                    .receive(sender, batch, now, || cdk_rsx::api::performance_counter(0))
            })
        })
    }
    fn process(&self, p: hrrt_reactor::Priority, now: u64) -> Result<bool> {
        hrrt_reactor::profile::scoped(hrrt_reactor::profile::Operation::Process, |scope| {
            scope.body(|| {
                self.0
                    .reactor()
                    .process_one(p, now, |context, name, bytes| {
                        hrrt_reactor::profile::measure(hrrt_reactor::profile::Phase::Router, || {
                            route(&self.0, context, name, bytes)
                        })
                    })
            })
        })
    }
    fn fanout(&self, now: u64) -> Result<bool> {
        hrrt_reactor::profile::scoped(hrrt_reactor::profile::Operation::Fanout, |scope| {
            scope.body(|| self.0.reactor().fanout_one(now))
        })
    }
    fn prepare(
        &self,
        p: hrrt_reactor::Priority,
        now: u64,
    ) -> Result<Option<hrrt_reactor::Exchange>> {
        hrrt_reactor::profile::scoped(hrrt_reactor::profile::Operation::Prepare, |scope| {
            scope.body(|| self.0.reactor().prepare_exchange(p, now))
        })
    }
    fn finish(
        &self,
        exchange: &mut hrrt_reactor::Exchange,
        ack: Option<hrrt_reactor::Acknowledgement>,
        now: u64,
    ) -> Result<()> {
        hrrt_reactor::profile::scoped(hrrt_reactor::profile::Operation::Finish, |scope| {
            scope.body(|| self.0.reactor().finish_exchange(exchange, ack, now))
        })
    }
}
#[cfg(target_family = "wasm")]
struct CoordinationHost(std::rc::Rc<root::Root>);
#[cfg(target_family = "wasm")]
impl hrrt_takt::coordination::Host for CoordinationHost {
    fn step(&self, now: u64) -> Result<()> {
        self.0
            .coordinator()
            .process_one(now, |key, producer, bytes| {
                self.0.flows().signal(key, producer, bytes, now)
            })?;
        Ok(())
    }
}
#[cdk_rsx::update(raw, max_arg_bytes=hrrt_reactor::wire::MAX_WIRE_BYTES)]
fn reactor_receive(bytes: Vec<u8>) -> Vec<u8> {
    hrrt_reactor::ic::receive_wire(cdk_rsx::api::msg_caller(), &bytes)
}
#[cdk_rsx::update(raw, max_arg_bytes=hrrt_reactor::wire::MAX_TURN_WIRE_BYTES, guard=reactor_self)]
fn reactor_turn(bytes: Vec<u8>) -> Vec<u8> {
    hrrt_reactor::ic::turn_wire(&bytes)
}
fn reactor_self() -> std::result::Result<(), String> {
    if cdk_rsx::api::msg_caller() == cdk_rsx::api::canister_self() {
        Ok(())
    } else {
        Err("Reactor continuation is private".into())
    }
}
#[cdk_rsx::query]
fn get_blocks(
    requests: Vec<hrrt_rechain::wire::TransactionRange>,
    chain: Option<u8>,
) -> hrrt_rechain::wire::GetBlocksResponse {
    root::read(|app| app.rechain().wire_get_blocks(&requests, chain))
}
#[cdk_rsx::query]
fn get_chain_info(
    request: hrrt_rechain::wire::GetChainInfoArgs,
    chain: Option<u8>,
) -> std::result::Result<hrrt_rechain::wire::ChainInfo, hrrt_rechain::wire::ChainError> {
    root::read(|app| {
        app.rechain()
            .wire_chain_info(cdk_rsx::api::canister_self(), &request, chain)
    })
}
#[cdk_rsx::query]
fn get_format() -> hrrt_rechain::wire::Format {
    hrrt_rechain::wire::format()
}
#[cdk_rsx::query]
fn get_tip_certificate(
    chain: Option<u8>,
) -> std::result::Result<Option<hrrt_rechain::wire::DataCertificate>, hrrt_rechain::wire::ChainError>
{
    hrrt_rechain::ic::get_tip_certificate(chain)
}
#[cdk_rsx::query]
fn rechain_maintenance_error() -> Option<String> {
    hrrt_rechain::ic::maintenance_error()
}
#[cdk_rsx::update(guard=cdk_rsx::guards::controller)]
fn rechain_retry_maintenance() {
    hrrt_rechain::ic::retry_maintenance()
}
#[cdk_rsx::update(guard=cdk_rsx::guards::controller)]
fn rechain_reconcile_no_archive_created()
-> std::result::Result<(), hrrt_rechain::ic::CreationReconciliationError> {
    hrrt_rechain::ic::reconcile_no_archive_created()
}
