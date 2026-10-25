//! Completed transports and captured workflow outcomes have separate lifetimes.
use cdk_rsx_reactor::{Address, Decision, Priority as Lane, Reactor};
use cdk_rsx_store::{Bindings, HybridMemory, MemoryContract, Native, Persistent, Result, Store, VecMemory};
use cdk_rsx_store::{
    binding::Actor,
    codec::{BoundedBytes, BoundedString},
    module::{Module, initialize_actor},
};
use cdk_rsx_takt::{memory::v1 as Mem, *};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Debug, PartialEq, Eq, Persistent, Native)]
struct Data { value: u64, bytes: BoundedBytes<128> }
fn data(value: u64) -> Data { Data { value, bytes: BoundedBytes::new(vec![0x5a;96]).unwrap() } }

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Root {
        pub reactor: cdk_rsx_reactor::memory::v1::MemoryHandle,
        pub runtime: Mem::runtime::MemoryHandle,
        pub engine: Mem::MemoryHandle<Data, u32>,
    }
    cdk_rsx_store::actor_memory!(Root);
}
#[derive(Bindings)]
struct App {
    reactor: Reactor,
    engine: Engine<Data, u32>,
    flow: Rc<Runtime>,
}
type Backend = HybridMemory<VecMemory, VecMemory>;
struct Harness {
    store: Store<Backend>,
    actor: Actor<v1::Root, App>,
    id: Principal,
}
impl Harness {
    fn new(id: u8) -> Result<Self> {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        initialize_actor(&mut store, |tx| {
            Ok(v1::Root {
                reactor: cdk_rsx_reactor::memory::v1::new(tx, Default::default())?,
                runtime: Mem::runtime::new(tx, Default::default())?,
                engine: Mem::new(tx, Default::default())?,
            })
        })?;
        Self::bind(store, Principal::from_slice(&[id, 1]))
    }
    fn bind(mut store: Store<Backend>, id: Principal) -> Result<Self> {
        let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
        let transport = cdk_rsx_reactor::Runtime::new(id, 1, scheduler.clone())?;
        let actor = Actor::bind(&store, Module::open(&store)?, |_, saved: &v1::Root| {
            let flow = Rc::new(Runtime::new(saved.runtime, scheduler.clone()));
            Ok(App {
                reactor: Reactor::bind(saved.reactor, transport.clone()),
                engine: Engine::bind(saved.engine, flow.clone()),
                flow,
            })
        })?;
        actor.update(&mut store, |app| {
            app.reactor().recover(0)?;
            Ok(())
        })?;
        Ok(Self { store, actor, id })
    }
    fn reopen(self) -> Result<Self> {
        Self::bind(Store::open(self.store.into_memory())?, self.id)
    }
    fn peer(&mut self, peer: Principal) -> Result<()> {
        self.actor.update(&mut self.store, |app| {
            app.reactor().add_peer(peer, 0)?;
            Ok(())
        })
    }
    fn launch(&mut self, flow: &Flow<1>, input: u64) -> Result<(CallTicket, Address)> {
        self.actor.update(&mut self.store, |app| {
            let id = app.engine().send(flow, data(input), 0, 4)?.unwrap();
            let Run::Call(ticket) = app.engine().run_one(flow, 0)? else {
                panic!("prepared Reactor call");
            };
            app.engine()
                .launch_reactor(app.reactor(), &ticket, Rc::new(|_| {}), |_| 1, 0)?;
            let external = app.engine().snapshot(id)?.unwrap().nodes[0]
                .external
                .unwrap();
            Ok((
                ticket,
                Address {
                    canister: external.canister,
                    id: external.id,
                },
            ))
        })
    }
}
struct Flow<const HASH: u8> {
    peer: Principal,
    safety: Safety,
    decoded: Cell<u32>,
}
impl<const HASH: u8> Flow<HASH> {
    fn new(peer: Principal, safety: Safety) -> Self {
        Self {
            peer,
            safety,
            decoded: Cell::new(0),
        }
    }
}
impl<const HASH: u8> Definition for Flow<HASH> {
    type Data = Data;
    type Error = u32;
    const ID: &'static str = "tests.addressed";
    const VERSION: u32 = 1;
    const SIGNATURE: Option<[u8; 32]> = Some([HASH; 32]);
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        NodeKind::Remote
    }
    fn step(&self, _: u32, input: &Data, _: &Context) -> Step<Data, u32> {
        Step::Remote {
            request: Request {
                canister: self.peer,
                caller: Principal::anonymous(),
                route: BoundedString::new("work").unwrap(),
                reader_version: 1,
                args: BoundedBytes::new(vec![input.value as u8; 96]).unwrap(),
                expires_at: None,
                transport: Transport::Reactor,
                priority: Priority::Interactive,
            },
            next: None,
        }
    }
    fn policy(&self, _: u32) -> TaskPolicy {
        TaskPolicy {
            safety: self.safety,
            timeout_millis: 1,
            on_exhausted: Exhausted::Pause,
            ..Default::default()
        }
    }
    fn reply(&self, _: u32, _: &Data, bytes: &[u8], _: &Context) -> Reply<Data, u32> {
        self.decoded.set(self.decoded.get() + 1);
        match bytes {
            [0] => Reply::Err(7),
            [1] => Reply::Ok(data(42)),
            [2] => Reply::Resolved(Known::Err(9)),
            _ => panic!("unexpected reply"),
        }
    }
}
fn transfer(from: &mut Harness, to: &mut Harness, lane: Lane) -> Result<()> {
    let mut exchange = from
        .actor
        .update(&mut from.store, |app| {
            app.reactor().prepare_exchange(lane, 0)
        })?
        .expect("queued exchange");
    let ack = to.actor.update(&mut to.store, |app| {
        app.reactor()
            .receive(from.id, exchange.batch.clone(), 0, || 0)
    })?;
    from.actor.update(&mut from.store, |app| {
        app.reactor().finish_exchange(&mut exchange, Some(ack), 0)
    })
}
fn reply_one(peer: &mut Harness, output: u8) -> Result<()> {
    peer.actor.update(&mut peer.store, |app| {
        assert!(
            app.reactor()
                .process_one(Lane::Interactive, 0, |_, route, _| {
                    assert_eq!(route, "work");
                    Ok(Decision::Reply(vec![output]))
                })?
        );
        Ok(())
    })
}
fn receive_one(host: &mut Harness) -> Result<()> {
    host.actor.update(&mut host.store, |app| {
        assert!(
            app.reactor()
                .process_one(Lane::Control, 0, |_, _, _| panic!("response routed to app"))?
        );
        Ok(())
    })
}
fn pump<A: cdk_rsx_store::binding::MutAccess>(
    app: AppView<'_, A>,
    flow: &Flow<1>,
    now: u64,
) -> Result<()> {
    for _ in 0..128 {
        match app.engine().run_one(flow, now)? {
            Run::Idle => return Ok(()),
            Run::Progress => {}
            _ => panic!("unexpected replacement effect"),
        }
    }
    panic!("bounded interpreter did not drain")
}

fn checkpoint(label: &str, a: &Harness, b: &Harness) -> Result<()> {
    cdk_rsx_store::graph_degree_probe::checkpoint(&format!("a-{label}"), &a.store.stats()?);
    cdk_rsx_store::graph_degree_probe::checkpoint(&format!("b-{label}"), &b.store.stats()?);
    Ok(())
}
fn main() -> Result<()> {
    cdk_rsx_store::graph_degree_probe::begin("reactor-roundtrip");
    let mut a = Harness::new(1)?;
    let mut b = Harness::new(2)?;
    a.peer(b.id)?;
    b.peer(a.id)?;
    let initial_a = a.store.stats()?.live_resources;
    let initial_b = b.store.stats()?.live_resources;
    checkpoint("initialized", &a, &b)?;
    let flow = Flow::<1>::new(b.id, Safety::Reconcile);
    let mut pending = Vec::new();
    for _ in 0..8 {
        pending.push(a.launch(&flow, 7)?);
        checkpoint("launched", &a, &b)?;
    }
    transfer(&mut a, &mut b, Lane::Interactive)?;
    checkpoint("requests-stored", &a, &b)?;
    for _ in 0..8 {
        reply_one(&mut b, 1)?;
        checkpoint("reply-queued", &a, &b)?;
    }
    transfer(&mut b, &mut a, Lane::Control)?;
    for _ in 0..8 {
        receive_one(&mut a)?;
        checkpoint("response-stored", &a, &b)?;
    }
    for (ticket, address) in pending {
        a.actor.update(&mut a.store, |app| {
            assert!(app.engine().receive_address(&flow, app.reactor(), driver::Target {
                key: ticket.context.key, attempt: ticket.context.attempt, address,
            }, 0)?);
            Ok(())
        })?;
        checkpoint("mailbox-consumed", &a, &b)?;
    }
    a.actor.update(&mut a.store, |app| pump(app, &flow, 0))?;
    a.actor.read(&a.store, |app| {
        for id in 0..8 {
            let saved = app.engine().snapshot(id)?.unwrap();
            assert_eq!(saved.input, data(7));
            assert_eq!(saved.status, Status::Succeeded(data(42)));
        }
        assert_eq!(app.flow().stats()?.pending, 0);
        Ok(())
    })?;
    checkpoint("completed", &a, &b)?;
    a.actor.update(&mut a.store, |app| {
        for id in 0..8 { app.engine().forget_execution(id)?.unwrap(); }
        Ok(())
    })?;
    for _ in 0..128 {
        let pa = a.actor.reclaim(&mut a.store, 8192)?.pending;
        let pb = b.actor.reclaim(&mut b.store, 8192)?.pending;
        if !pa && !pb { break; }
    }
    checkpoint("reclaimed", &a, &b)?;
    assert_eq!(a.store.stats()?.retired_resources, 0);
    assert_eq!(b.store.stats()?.retired_resources, 0);
    println!("reactor-roundtrip:8 exact workflow outputs;initial resources {initial_a}/{initial_b};final {}/{}",
        a.store.stats()?.live_resources,b.store.stats()?.live_resources);
    Ok(())
}
