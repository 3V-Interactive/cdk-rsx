#![feature(arbitrary_self_types_pointers)]
//! Sharded chat: generated durable workflows, reducer-owned business state and
//! one shared Reactor scheduler. The JSON graph is unchanged from fkinchat.
pub mod api;
mod chat;
mod metrics;
pub mod root;

#[cfg(feature = "instruction-profile")]
#[cdk_rsx::query]
fn instruction_profile() -> cdk_rsx_reactor::profile::Snapshot {
    cdk_rsx_reactor::profile::snapshot()
}
mod wire;
mod workflows;
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx::{query, update};
use cdk_rsx_reactor::Result;
use cdk_rsx_reactor::{Context, Decision};
use cdk_rsx_rechain::DispatchError;
use chat::{Action, Command, Operation, Rejection};
use workflows::send::operations::Business;

fn route(
    app: &root::RootView<'_, cdk_rsx_store::Scope<'_>>,
    context: Context,
    route: &str,
    bytes: &[u8],
) -> Result<Decision<Vec<u8>>> {
    let endpoint = cdk_rsx_reactor::typed::Endpoint::<wire::DeliverInput, wire::DeliverOutput>::new(
        wire::DELIVER_ROUTE,
    );
    if route != endpoint.route {
        return Ok(Decision::Blocked);
    }
    let decision = endpoint.dispatch(context, bytes, |context, input| {
        let reject = |text: &str| Ok(Decision::Reply(wire::DeliverOutput::Err(text.into())));
        let Ok((home, object)) = cdk_rsx_dcid::decode_with_id(&input.sender) else {
            return reject("Invalid sender DCID");
        };
        if home != context.peer
            || home != context.origin.issuer
            || chat::identity(&object).is_none_or(|id| id % 2 != 0)
        {
            return reject("Unauthorized source shard");
        }
        let (Some(sender), Some(target), Some(nonce), Some(timestamp)) = (
            input.sender.try_to_u128(),
            input.target.try_to_u128(),
            input.nonce.try_to_u128(),
            input.timestamp.try_to_u64(),
        ) else {
            return reject("Message fields exceed stored bounds");
        };
        let command = Command {
            sender,
            target,
            nonce,
            body: input.body,
            timestamp,
        };
        let now = cdk_rsx::api::time();
        let result = app.rechain().dispatch::<Business, _>(
            &Action {
                caller: context.origin.caller,
                now,
                operation: Operation::Deliver(command),
            },
            &app.chat(),
            now,
            |_, _| Ok(()),
        )?;
        let output = match result {
            Ok(_) => wire::DeliverOutput::Ok(wire::Delivered {
                sequence: app
                    .select()
                    .receipt(target, sender, nonce)?
                    .expect("committed receipt")
                    .into(),
            }),
            Err(DispatchError::App(Rejection::Duplicate(sequence))) => {
                wire::DeliverOutput::Ok(wire::Delivered {
                    sequence: sequence.into(),
                })
            }
            Err(error) => wire::DeliverOutput::Err(format!("{error:?}")),
        };
        Ok(Decision::Reply(output))
    })?;
    #[cfg(feature = "delivery-pilot")]
    let decision = workflows::send::pilot::business_reply(decision);
    Ok(decision)
}
fn population(
    app: root::RootView<'_, cdk_rsx_store::Scope<'_>>,
    caller: Principal,
    now: u64,
    operation: Operation,
    count: usize,
) -> Result<api::Outcome> {
    Ok(
        match app.rechain().dispatch::<Business, _>(
            &Action {
                caller,
                now,
                operation,
            },
            &app.chat(),
            now,
            |_, _| Ok(()),
        )? {
            Ok(_) => api::Outcome::Ok(count.into()),
            Err(error) => api::Outcome::Err(format!("{error:?}")),
        },
    )
}
#[update]
fn admin_configure(peers: Vec<Principal>) -> bool {
    let caller = cdk_rsx::api::msg_caller();
    let now = cdk_rsx::api::time();
    root::with(|app| {
        if caller != app.select().owner()?
            || peers.len() > 64
            || peers.iter().any(|p| !cdk_rsx_dcid::is_canister(p))
        {
            return Ok(false);
        }
        let canister = cdk_rsx::api::canister_self();
        for peer in peers {
            if peer != canister {
                app.reactor().add_peer(peer, now)?;
            }
        }
        Ok(true)
    })
}
#[update]
fn admin_populate_users(users: Vec<api::UserInput>) -> api::Outcome {
    let count = users.len();
    let Some(users) = users
        .into_iter()
        .map(|u| Some((chat::identity(&u.id)?, u.principal)))
        .collect()
    else {
        return api::Outcome::Err("Identity exceeds stored bounds".into());
    };
    root::with(|app| {
        population(
            app,
            cdk_rsx::api::msg_caller(),
            cdk_rsx::api::time(),
            Operation::Users(users),
            count,
        )
    })
}
#[update]
fn admin_populate_channels(channels: Vec<api::ChannelInput>) -> api::Outcome {
    let count = channels.len();
    let Some(channels) = channels
        .into_iter()
        .map(|c| chat::identity(&c.id))
        .collect()
    else {
        return api::Outcome::Err("Identity exceeds stored bounds".into());
    };
    root::with(|app| {
        population(
            app,
            cdk_rsx::api::msg_caller(),
            cdk_rsx::api::time(),
            Operation::Channels(channels),
            count,
        )
    })
}
#[update]
fn admin_populate_memberships(members: Vec<api::MemberInput>) -> api::Outcome {
    let count = members.len();
    let Some(members) = members
        .into_iter()
        .map(|m| {
            Some((
                chat::identity(&m.user)?,
                chat::identity(&m.channel)?,
                m.principal,
            ))
        })
        .collect()
    else {
        return api::Outcome::Err("Identity exceeds stored bounds".into());
    };
    root::with(|app| {
        population(
            app,
            cdk_rsx::api::msg_caller(),
            cdk_rsx::api::time(),
            Operation::Members(members),
            count,
        )
    })
}
#[update]
fn send(input: api::SendInput) -> api::Outcome {
    root::with(|app| {
        app.send()
            .submit(cdk_rsx::api::msg_caller(), input, cdk_rsx::api::time())
    })
}
#[query]
fn history(target: Nat, since: Nat, limit: Nat) -> Vec<api::Message> {
    let (Some(target), Some(since)) = (chat::identity(&target), since.try_to_u64()) else {
        return vec![];
    };
    let limit = limit
        .try_to_u64()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(100)
        .min(100);
    root::read(|app| {
        if app.select().readable(cdk_rsx::api::msg_caller(), target)? {
            app.select().history(target, since, limit)
        } else {
            Ok(vec![])
        }
    })
}
#[query]
fn membership(user: Nat, channel: Nat) -> bool {
    let (Some(user), Some(channel)) = (chat::identity(&user), chat::identity(&channel)) else {
        return false;
    };
    root::read(|app| {
        if app.select().readable(cdk_rsx::api::msg_caller(), channel)? {
            app.select().membership(user, channel)
        } else {
            Ok(false)
        }
    })
}
#[query]
fn window_info(target: Nat) -> api::WindowInfo {
    let empty = || api::WindowInfo {
        next: 0u8.into(),
        retained: 0u8.into(),
        members: 0u8.into(),
    };
    let Some(target) = chat::identity(&target) else {
        return empty();
    };
    root::read(|app| {
        if app.select().readable(cdk_rsx::api::msg_caller(), target)? {
            app.select().window_info(target)
        } else {
            Ok(empty())
        }
    })
}
#[query]
fn workflow_status(id: Nat) -> api::WorkflowStatus {
    let Some(id) = id.try_to_u64() else {
        return api::WorkflowStatus::Missing;
    };
    root::read(|app| {
        app.send()
            .status(cdk_rsx::api::msg_caller(), id, cdk_rsx::api::time())
    })
}
#[query]
fn stats() -> metrics::Stats {
    let flags = cdk_rsx_reactor::ic::stats();
    root::read(|app| {
        let reactor = app.reactor_runtime();
        Ok(metrics::Stats::from_snapshot(
            app.select().counts()?,
            app.select().latency()?,
            metrics::Snapshot {
                admitted: app.send().admitted()?,
                rejected: app.send().rejected()?,
                runtime: app.flow().stats()?,
                workflow: app.flow().workflow_metrics()?,
                transport: app.reactor().stats()?,
                metrics: reactor.metrics(),
                scheduler: reactor.scheduler.stats(),
                immediate_armed: u64::from(
                    flags.immediate_armed || flags.pumping || flags.continuing,
                ),
            },
        ))
    })
}
#[cfg(test)]
mod tests;

#[cfg(feature = "addressed-keep")]
#[cdk_rsx::query]
fn keep_state() -> (u32, bool) {
    let revision = if cfg!(feature = "addressed-keep-v2") { 2 } else { 1 };
    (revision, cdk_rsx::dispatch::is_paused())
}

#[cfg(target_family = "wasm")]
fn start_runtime(app: std::rc::Rc<root::Root>, _restoring: bool) -> Result<()> {
    let runtime = app.reactor().runtime_handle();
    let start_reactor = || {
        cdk_rsx_reactor::ic::start(
            app.store().clone(),
            std::rc::Rc::new(ReactorHost(app.clone())),
            runtime.clone(),
        );
    };
    #[cfg(not(feature = "addressed-keep"))]
    start_reactor();
    cdk_rsx_takt::driver::attach(
        app.store().clone(),
        app.send().engine.clone(),
        workflows::send::Factory(app.send().clone()),
        app.reactor().clone(),
        |e| workflows::send::error(format!("{e:?}")),
    )?;
    #[cfg(feature = "addressed-keep")]
    {
        if _restoring {
            app.restore_queued_replies()?;
            if cfg!(feature = "addressed-keep-restore-trap") {
                cdk_rsx::trap("fixture trap after reattaching queued reply watches");
            }
        }
        start_reactor();
    }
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
