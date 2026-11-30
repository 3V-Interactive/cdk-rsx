//! Source-faithful Rechain example: opaque reducer memories and one shared runtime.
mod actions;
pub mod api;
mod commands;
mod counter;
mod objects;
pub mod root;
use cdk_rsx_reactor::Result;
fn route(
    app: &root::RootView<'_, cdk_rsx_store::Scope<'_>>,
    _: cdk_rsx_reactor::Context,
    method: &str,
    bytes: &[u8],
) -> Result<cdk_rsx_reactor::Decision<Vec<u8>>> {
    if method != "objects.create" {
        return Ok(cdk_rsx_reactor::Decision::Blocked);
    }
    let name: String = cdk_rsx::wire::decode(bytes, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
        .map_err(|_| cdk_rsx_reactor::Error::InvalidInput("objects.create arguments"))?;
    let result = app.commands().create(name, cdk_rsx::api::time())?;
    let bytes = cdk_rsx::wire::encode(&result, cdk_rsx_reactor::wire::PAYLOAD_LIMITS)
        .map_err(|_| cdk_rsx_reactor::Error::InvalidInput("objects.create reply"))?;
    Ok(cdk_rsx_reactor::Decision::Reply(bytes))
}
#[cdk_rsx::update]
fn create(name: String) -> api::CreateResult {
    root::with(|app| app.commands().create(name, cdk_rsx::api::time()))
}
#[cdk_rsx::query]
fn get_object(id: cdk_rsx::wire::Nat) -> Option<api::Object> {
    root::read(|app| app.objects().get_object(&id))
}
#[cdk_rsx::update]
fn allow_reactor_peer(peer: cdk_rsx::Principal) -> bool {
    let caller = cdk_rsx::api::msg_caller();
    if caller == cdk_rsx::Principal::anonymous()
        || peer == cdk_rsx::Principal::anonymous()
        || !cdk_rsx::api::is_controller(&caller)
    {
        return false;
    }
    root::with(|app| {
        app.reactor().add_peer(peer, cdk_rsx::api::time())?;
        Ok(true)
    })
}
#[cdk_rsx::update]
fn add(
    amount: cdk_rsx::wire::Nat,
) -> core::result::Result<cdk_rsx::wire::Nat, cdk_rsx_rechain::DispatchError<api::Error>> {
    root::with(|app| app.commands().add(amount, cdk_rsx::api::time()))
}
#[cdk_rsx::query]
fn value() -> cdk_rsx::wire::Nat {
    root::read(|app| app.counter().value())
}

#[cdk_rsx::query]
fn scheduler_stats() -> api::SchedulerStats {
    root::read(|app| {
        let scheduler = &app.reactor().runtime_handle().scheduler;
        let stats = scheduler.stats();
        Ok(api::SchedulerStats {
            drivers: stats.drivers.into(),
            ready: stats.ready.into(),
            callback_units: stats.callback_units.into(),
            permits: stats.permits.into(),
            turns: stats.turns.into(),
            steps: stats.steps.into(),
            instruction_yields: stats.instruction_yields.into(),
            instruction_budget: scheduler.instruction_budget(),
        })
    })
}

#[cfg(target_family = "wasm")]
fn start_runtime(app: std::rc::Rc<root::Root>) -> Result<()> {
    let runtime = app.reactor().runtime_handle();
    cdk_rsx_reactor::ic::start(
        app.store().clone(),
        std::rc::Rc::new(ReactorHost(app.clone())),
        runtime.clone(),
    );
    app.read(|view| {
        cdk_rsx_rechain::ic::start(view.rechain(), runtime.scheduler.clone());
        Ok(())
    })
}
#[cfg(target_family = "wasm")]
struct ReactorHost(std::rc::Rc<root::Root>);
#[cfg(target_family = "wasm")]
impl cdk_rsx_reactor::ic::Host for ReactorHost {
    fn receive(
        &self,
        cap: &cdk_rsx_store::Scope<'_>,
        sender: cdk_rsx::Principal,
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
#[cdk_rsx::update(raw, max_arg_bytes=cdk_rsx_reactor::wire::MAX_WIRE_BYTES)]
fn reactor_receive(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::receive_wire(cdk_rsx::api::msg_caller(), &bytes)
}
#[cdk_rsx::update(raw, max_arg_bytes=cdk_rsx_reactor::wire::MAX_TURN_WIRE_BYTES, guard=reactor_self)]
fn reactor_turn(bytes: Vec<u8>) -> Vec<u8> {
    cdk_rsx_reactor::ic::turn_wire(&bytes)
}
fn reactor_self() -> std::result::Result<(), String> {
    if cdk_rsx::api::msg_caller() == cdk_rsx::api::canister_self() {
        Ok(())
    } else {
        Err("Reactor continuation is private".into())
    }
}
#[cdk_rsx::query(response_limits = cdk_rsx::wire::LARGE_PAYLOAD_LIMITS)]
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
#[cdk_rsx::query]
fn get_chain_info(
    request: cdk_rsx_rechain::wire::GetChainInfoArgs,
    chain: Option<u8>,
) -> std::result::Result<cdk_rsx_rechain::wire::ChainInfo, cdk_rsx_rechain::wire::ChainError> {
    root::read(|app| {
        app.rechain()
            .wire_chain_info(cdk_rsx::api::canister_self(), &request, chain)
    })
}
#[cdk_rsx::query]
fn get_format() -> cdk_rsx_rechain::wire::Format {
    cdk_rsx_rechain::wire::format()
}
#[cdk_rsx::query]
fn get_tip_certificate(
    chain: Option<u8>,
) -> std::result::Result<
    Option<cdk_rsx_rechain::wire::DataCertificate>,
    cdk_rsx_rechain::wire::ChainError,
> {
    cdk_rsx_rechain::ic::get_tip_certificate(chain)
}
#[cdk_rsx::update(guard=cdk_rsx::guards::controller)]
fn rechain_retry_maintenance() {
    cdk_rsx_rechain::ic::retry_maintenance()
}
