//! Sharded chat: generated heap workflows, reducer-owned business state and
//! one shared Reactor scheduler. The JSON graph is unchanged from fkinchat.
pub mod api;
mod chat;
mod metrics;
pub mod root;

#[cfg(feature = "instruction-profile")]
#[cdk_rsx::query]
fn instruction_profile() -> hrrt_reactor::profile::Snapshot {
    hrrt_reactor::profile::snapshot()
}
mod wire;
mod workflows;
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx::{query, update};
use chat::{Action, Command, Operation, Rejection};
use hrrt_common::Result;
use hrrt_reactor::{Context, Decision};
use hrrt_rechain::DispatchError;
use workflows::send::operations::Business;

cdk_rsx::heap_canister! {init=crate::root::initialize,arguments=(Principal,Nat,u64,Nat,Nat,Nat)}

fn route_at(
    app: &root::Root,
    context: Context,
    route: &str,
    bytes: &[u8],
    now: u64,
) -> Result<Decision<Vec<u8>>> {
    let endpoint = hrrt_reactor::typed::Endpoint::<wire::DeliverInput, wire::DeliverOutput>::new(
        "chat.deliver",
    );
    if route != endpoint.route {
        return Ok(Decision::Blocked);
    }
    endpoint.dispatch(context, bytes, |context, input| {
        let reject = |text: &str| Ok(Decision::Reply(wire::DeliverOutput::Err(text.into())));
        let Some(sender_id) = input.sender.try_to_u128() else {
            return reject("Invalid sender DCID");
        };
        let Ok((home, object)) = cdk_rsx_dcid::decode_with_id(&sender_id.into()) else {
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
            body: std::rc::Rc::new(input.body),
            timestamp,
        };
        let result = app.rechain().dispatch::<Business, _>(
            &Action {
                caller: context.origin.caller,
                now,
                operation: Operation::Deliver(command),
            },
            app.chat().as_ref(),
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
    })
}
fn population(
    app: &root::Root,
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
            app.chat().as_ref(),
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
    let flags = hrrt_reactor::ic::stats();
    root::read(|app| {
        let reactor = app.reactor().runtime_handle();
        Ok(metrics::Stats::from_snapshot(
            app.select().counts()?,
            app.select().latency()?,
            metrics::Snapshot {
                admitted: app.send().admitted()?,
                rejected: app.send().rejected()?,
                runtime: app.flow().stats()?,
                workflow: app.flow().workflow_metrics(),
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

#[cfg(target_family = "wasm")]
fn start_runtime(app: std::rc::Rc<root::Root>) -> Result<()> {
    let rt = app.reactor().runtime_handle();
    hrrt_reactor::ic::start(std::rc::Rc::new(ReactorHost(app.clone())), rt.clone());
    app.send().start_driver(app.reactor().clone())?;
    hrrt_rechain::ic::start(app.rechain().clone(), rt.scheduler.clone());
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
                            route_at(&self.0, context, name, bytes, now)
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
