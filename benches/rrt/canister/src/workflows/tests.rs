//! Golden effects from all seven unchanged JSON graphs through scoped retained engines.
//! Controlled participants replace IC transport; PocketIC qualifies the real wire and scheduler separately.
use super::*;
#[cfg(not(feature = "tripwire-workload"))]
use cdk_rsx_reactor::typed::decode_evolving as decode_route;
use cdk_rsx_store::{Actor, ChildSlot, MemoryKey, ModuleChildren, ModuleMemory, Scope, Store};
use cdk_rsx_takt::PayloadSize;
use cdk_rsx_takt::{Definition, Known, Phase, Run, Status};
#[cfg(feature = "tripwire-workload")]
use flow::{decode_message as decode_route, encode_message as encode_route};
use std::{cell::RefCell, collections::BTreeMap, marker::PhantomData, rc::Rc};

struct GraphMemory<D: flow::PayloadContract, E: flow::PayloadContract>(PhantomData<(D, E)>);
struct GraphChildren<D: flow::PayloadContract, E: flow::PayloadContract> {
    runtime: ChildSlot<flow::memory::v1::RuntimeMemory>,
    first: ChildSlot<flow::memory::v1::Workflow<D, E>>,
    second: ChildSlot<flow::memory::v1::Workflow<D, E>>,
}
impl<D: flow::PayloadContract, E: flow::PayloadContract> Default for GraphChildren<D, E> {
    fn default() -> Self {
        Self {
            runtime: Default::default(),
            first: Default::default(),
            second: Default::default(),
        }
    }
}
// SAFETY: this test-only owner group delegates all three private attachment
// slots to the kernel and never exposes a mutable owner projection.
unsafe impl<D: flow::PayloadContract, E: flow::PayloadContract> ModuleChildren
    for GraphChildren<D, E>
{
    unsafe fn bind_owner(&self, owner: cdk_rsx_store::Identity) -> cdk_rsx_store::Result<()> {
        unsafe {
            self.runtime.bind_owner(owner)?;
            self.first.bind_owner(owner)?;
            self.second.bind_owner(owner)
        }
    }
}
impl<D: flow::PayloadContract, E: flow::PayloadContract> GraphMemory<D, E> {
    const KEY: MemoryKey<Self> = unsafe { MemoryKey::new() };
    const PHYSICAL: cdk_rsx_memory_abi::Physical =
        cdk_rsx_memory_abi::physical::<cdk_rsx_store::PhysicalModule<Self>>();
}
// SAFETY: all data is empty and ownership is confined to the closed slots;
// the physical and semantic contracts include the exact selected payloads.
unsafe impl<D: flow::PayloadContract, E: flow::PayloadContract> ModuleMemory for GraphMemory<D, E> {
    type Data = ();
    type Children = GraphChildren<D, E>;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "fourcans/workflow-test-root/v1",
        &[include_str!("tests.rs")],
        &[
            flow::memory::v1::RuntimeMemory::CONTRACT,
            <flow::memory::v1::Workflow<D, E>>::CONTRACT,
        ],
    );
    fn physical_contract() -> [u8; 32] {
        Self::PHYSICAL.digest()
    }
}
struct Engines<
    D: flow::PayloadContract + PayloadSize + Clone,
    E: flow::PayloadContract + PayloadSize + Clone,
> {
    actor: Actor<GraphMemory<D, E>>,
    first: flow::Engine<D, E>,
    second: flow::Engine<D, E>,
}
impl<D: flow::PayloadContract + PayloadSize + Clone, E: flow::PayloadContract + PayloadSize + Clone>
    Engines<D, E>
{
    fn new(first: flow::Settings, second: flow::Settings) -> cdk_rsx_reactor::Result<Self> {
        let store = Store::default();
        let actor = store.install(&GraphMemory::<D, E>::KEY, |scope| {
            let root = scope.create(&GraphMemory::<D, E>::KEY, ())?;
            let children = root
                .reference()
                .children(scope, &GraphMemory::<D, E>::KEY)?;
            children
                .runtime
                .attach(scope, flow::memory::v1::RuntimeMemory::create(scope)?)?;
            children
                .first
                .attach(scope, flow::memory::v1::Workflow::create(scope)?)?;
            children
                .second
                .attach(scope, flow::memory::v1::Workflow::create(scope)?)?;
            drop(children);
            Ok(root)
        })?;
        let (runtime, a, b) = actor.read(|scope, root| {
            let children = root.children(scope, &GraphMemory::<D, E>::KEY)?;
            Ok((
                children.runtime.reference(scope)?.unwrap(),
                children.first.reference(scope)?.unwrap(),
                children.second.reference(scope)?.unwrap(),
            ))
        })?;
        let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?;
        let runtime = flow::Runtime::bind(runtime, Default::default(), scheduler)?;
        Ok(Self {
            actor,
            first: flow::Engine::bind(a, 1, first, runtime.clone())?,
            second: flow::Engine::bind(b, 2, second, runtime)?,
        })
    }
    fn with<R>(
        &self,
        run: impl for<'s> FnOnce(&Scope<'s>) -> cdk_rsx_reactor::Result<R>,
    ) -> cdk_rsx_reactor::Result<R> {
        self.actor.with(|scope, _| Ok(run(scope)))?
    }
}
#[derive(Default)]
struct State {
    effects: Vec<(Principal, wire::Kind)>,
    totals: BTreeMap<Principal, u64>,
    blocks: BTreeMap<Principal, u64>,
    observes: usize,
    event: Option<Vec<u8>>,
    child: Option<(flow::coordination::Plan, flow::Key)>,
}
#[derive(Clone)]
struct Host {
    state: Rc<RefCell<State>>,
    canister: Principal,
}
impl Host {
    fn new() -> Self {
        Self {
            state: Default::default(),
            canister: Principal::from_slice(&[1]),
        }
    }
}
struct Coordinator<'a>(&'a Host);
impl flow::coordination::ReactorBinding for Coordinator<'_> {
    fn context(&self) -> flow::ReactorContext {
        self.0.reactor()
    }
}
impl flow::coordination::Coordination for Coordinator<'_> {
    fn schedule<I: Clone, E>(
        &self,
        context: &flow::Context,
        child: &flow::coordination::Child<'_, I, E>,
        input: &I,
        expected_producer: Principal,
    ) -> cdk_rsx_reactor::Result<Known<I, E>> {
        let plan = (child.request)(input);
        assert_eq!(plan.destination, expected_producer);
        let target = context.next_event.unwrap();
        // The participant runs after the parent message frame closes, just as
        // the real Reactor child request executes on a separate canister.
        assert!(
            self.0
                .state
                .borrow_mut()
                .child
                .replace((plan, target))
                .is_none()
        );
        Ok(Known::Ok(input.clone()))
    }
}
impl Services for Host {
    type Coordinator<'a> = Coordinator<'a>;
    fn coordinator(&self) -> Coordinator<'_> {
        Coordinator(self)
    }
    fn reactor(&self) -> flow::ReactorContext {
        flow::ReactorContext {
            caller: self.canister,
            reader_version: 1,
            priority: flow::Priority::Interactive,
        }
    }
    fn accepts_peer(&self, _: Principal) -> bool {
        true
    }
    fn dispatch(
        &self,
        _: Principal,
        _: u64,
        command: wire::CommandRef<'_>,
    ) -> cdk_rsx_reactor::Result<wire::DispatchResult> {
        let mut s = self.state.borrow_mut();
        s.effects.push((self.canister, command.kind));
        *s.totals.entry(self.canister).or_default() += command.units.try_to_u64().unwrap();
        let block = s.blocks.entry(self.canister).or_default();
        let id = *block;
        *block += 1;
        Ok(Ok(id.into()))
    }
}
fn seed() -> Seed {
    Seed {
        caller: Principal::anonymous(),
        run: 7,
        job: 11,
        left: Principal::from_slice(&[2]),
        right: Principal::from_slice(&[3]),
        child: Principal::from_slice(&[4]),
        units: 3,
        wake_at: 50,
        created_at: 0,
        expires_at: 1_000_000_000,
        topic: vec![],
    }
}
fn participant(host: &Host, ticket: &flow::CallTicket) -> Vec<u8> {
    let request = &ticket.request;
    let remote = Host {
        state: host.state.clone(),
        canister: request.canister(),
    };
    if request.route() == "work.dispatch" {
        #[cfg(feature = "tripwire-workload")]
        let command: wire::Command = decode_route(request.args()).unwrap();
        #[cfg(not(feature = "tripwire-workload"))]
        let command = wire::reactor::decode_command(request.args()).unwrap();
        let result = remote
            .dispatch(request.caller(), ticket.context.now, command.as_ref())
            .unwrap();
        let output = wire::DispatchOutput {
            result,
            caller: request.caller(),
            metrics: None,
        };
        #[cfg(feature = "tripwire-workload")]
        return encode_route(&output).unwrap();
        #[cfg(not(feature = "tripwire-workload"))]
        return wire::reactor::encode_dispatch_reply(output).unwrap();
    } else {
        let _: wire::ObserveInput = decode_route(request.args()).unwrap();
        let mut state = host.state.borrow_mut();
        state.observes += 1;
        let total = *state.totals.get(&request.canister()).unwrap_or(&0);
        #[cfg(feature = "tripwire-workload")]
        return encode_route(&wire::ObserveOutput {
            total: total.into(),
            caller: request.caller(),
            metrics: None,
        }).unwrap();
        #[cfg(not(feature = "tripwire-workload"))]
        return cdk_rsx_reactor::typed::encode_evolving(
            &wire::reactor::Response::new(Nat::from(total), request.caller(), None),
            &mut [],
        ).unwrap();
    }
}
fn complete_child(host: &Host) {
    let pending = host.state.borrow_mut().child.take();
    let Some((plan, target)) = pending else {
        return;
    };
    let child_input: scheduled::memory::current::Request =
        flow::decode_message(&plan.input).unwrap();
    let job = child_input.job;
    let child_host = Host {
        state: host.state.clone(),
        canister: plan.destination,
    };
    let definition =
        scheduled::generated::Workflow::new(scheduled::operations::Operations::new(&child_host));
    let scheduled::memory::current::Progress::Request(result) = run(
        &child_host,
        &definition,
        scheduled::memory::current::Progress::Request(child_input),
    );
    let event = flow::coordination::Event {
        target: target.into(),
        chain: plan.topic.chain,
        block: (*result.blocks.last().unwrap()).into(),
        topic: plan.topic.key,
        payload: flow::encode_message(&Nat::from(job)).unwrap(),
    };
    host.state.borrow_mut().event = Some(flow::encode_message(&event).unwrap());
}
fn run<F: Definition>(host: &Host, def: &F, input: F::Data) -> F::Data {
    let engines =
        Engines::<F::Data, F::Error>::new(Default::default(), Default::default()).unwrap();
    let id = engines
        .with(|scope| engines.first.view(scope).send(def, input, 100, 32))
        .unwrap()
        .unwrap();
    let mut now = 100;
    for _ in 0..512 {
        engines
            .with(|scope| {
                let engine = engines.first.view(scope);
                if let Run::Call(ticket) = engine.run_one(def, now)? {
                    let bytes = participant(host, &ticket);
                    assert!(engine.receive(def, &ticket, &bytes, now)?);
                    engine.physical_exit(&ticket)?;
                }
                Ok(())
            })
            .unwrap();
        complete_child(host);
        let saved = engines
            .with(|scope| engines.first.view(scope).snapshot(id))
            .unwrap()
            .unwrap();
        match saved.status {
            Status::Succeeded(data) => return data,
            Status::Failed(_) => panic!("source graph failed"),
            _ => {}
        }
        engines
            .with(|scope| {
                let engine = engines.first.view(scope);
                if let Some(wait) = saved.nodes.iter().find(|n| n.phase == Phase::Awaiting) {
                    let bytes = host.state.borrow_mut().event.take().expect("child event");
                    let producer = def.event_source(wait.step, &wait.data).unwrap();
                    engine
                        .signal(def, wait.key, producer, &bytes, now)?
                        .unwrap();
                }
                if let Some(at) = engine.deadline()? {
                    now = now.max(at);
                }
                Ok(())
            })
            .unwrap();
    }
    panic!("bounded source graph failed to complete")
}
#[test]
fn all_seven_source_graphs_have_the_same_effect_counts() {
    macro_rules! check {
        ($module:ident,$count:expr) => {{
            let host = Host::new();
            let def =
                $module::generated::Workflow::new($module::operations::Operations::new(&host));
            let result = run(
                &host,
                &def,
                $module::memory::current::Progress::Request(seed().into()),
            );
            assert_eq!(
                host.state.borrow().effects.len(),
                $count,
                stringify!($module)
            );
            result
        }};
    }
    let local::memory::current::Progress::Request(local) = check!(local, 2);
    assert_eq!(local.blocks.len(), 2);
    let parallel::memory::current::Progress::Request(parallel) = check!(parallel, 3) else {
        panic!()
    };
    assert_eq!(parallel.blocks.len(), 3);
    let sequence::memory::current::Progress::Request(sequence) = check!(sequence, 4);
    assert_eq!(sequence.blocks.len(), 4);
    let scheduled::memory::current::Progress::Request(scheduled) = check!(scheduled, 1);
    assert_eq!(scheduled.blocks.len(), 1);
    let child::memory::current::Progress::Request(child) = check!(child, 2);
    assert_eq!(child.blocks.len(), 2);
    let fanout::memory::current::Progress::Request(fanout) = check!(fanout, 1) else {
        panic!()
    };
    assert_eq!(fanout.observations, 12);
    assert_eq!(fanout.observed_total, 0);
    let relay::memory::current::Progress::Request(relay) = check!(relay, 8) else {
        panic!()
    };
    assert_eq!(relay.hop, 8);
    assert_eq!(relay.blocks.len(), 8);
}
#[test]
fn even_scheduled_jobs_add_the_original_remote_maintenance_audit() {
    let host = Host::new();
    let def = scheduled::generated::Workflow::new(scheduled::operations::Operations::new(&host));
    let mut seed = seed();
    seed.units = 4;
    run(
        &host,
        &def,
        scheduled::memory::current::Progress::Request(seed.into()),
    );
    assert_eq!(host.state.borrow().effects.len(), 2);
}
#[test]
fn scheduled_wire_round_trip_preserves_finite_child_fields() {
    let request: scheduled::memory::current::Request = seed().into();
    let bytes = flow::encode_message(&request).unwrap();
    let decoded: scheduled::memory::current::Request = flow::decode_message(&bytes).unwrap();
    assert_eq!(decoded, request);
    let mut trailing = bytes;
    trailing.push(0);
    assert!(flow::decode_message::<scheduled::memory::current::Request>(&trailing).is_err());
    let mut oversized = request;
    oversized.topic = cdk_rsx_collections::nyxus::Vec::from_transient(vec![0; 257]);
    #[cfg(feature = "tripwire-workload")]
    assert!(flow::encode_message(&oversized).is_err());
    #[cfg(not(feature = "tripwire-workload"))]
    {
        let bytes = flow::encode_message(&oversized).unwrap();
        assert!(flow::decode_message::<scheduled::memory::current::Request>(&bytes).is_err());
    }
}

#[test]
fn source_framed_payload_sizes_match_exact_admission_boundaries() {
    macro_rules! boundary {
        ($module:ident,$bytes:expr) => {{
            let host = Host::new();
            let def =
                $module::generated::Workflow::new($module::operations::Operations::new(&host));
            let mut request: $module::memory::current::Request = seed().into();
            request.topic = cdk_rsx_collections::nyxus::Vec::from_transient(vec![1, 2, 3]);
            request.blocks = cdk_rsx_collections::nyxus::Vec::from_transient(vec![11, 12]);
            let value = $module::memory::current::Progress::Request(request);
            assert_eq!(value.payload_bytes(), $bytes, stringify!($module));
            assert_eq!(
                $module::memory::current::Error::Transport.payload_bytes(),
                16
            );
            let engines = Engines::<
                $module::memory::current::Progress,
                $module::memory::current::Error,
            >::new(
                flow::Settings {
                    max_data_bytes: $bytes - 1,
                    ..Default::default()
                },
                flow::Settings {
                    max_data_bytes: $bytes,
                    ..Default::default()
                },
            )
            .unwrap();
            engines
                .with(|scope| {
                    let denied = engines.first.view(scope);
                    assert_eq!(
                        denied.send(&def, value.clone(), 0, 0)?,
                        Err(flow::Problem::PayloadTooLarge)
                    );
                    assert_eq!(denied.pending()?, 0);
                    let exact = engines.second.view(scope);
                    assert_eq!(exact.send(&def, value, 0, 0)?, Ok(0));
                    Ok(())
                })
                .unwrap();
            assert!(host.state.borrow().effects.is_empty());
        }};
    }
    // Record:12+12*8 fields + four padded Principals + six u64 +
    // raw topic + BoundedVec(4 + 2*(4+8)), then enum(schema8+tag4+length4).
    boundary!(local, 323);
    boundary!(sequence, 323);
    boundary!(scheduled, 323);
    boundary!(child, 323);
    boundary!(parallel, 323);
    boundary!(fanout, 355);
    boundary!(relay, 339);
    assert_eq!(parallel::memory::current::Kind::Reserve.payload_bytes(), 16);
    let parent: parallel::memory::current::Request = seed().into();
    let branch = parallel::memory::current::Branch {
        request: parent,
        target: Principal::anonymous(),
        kind: parallel::memory::current::Kind::Reserve,
    };
    assert_eq!(branch.payload_bytes(), 362); // framed record36 + request280 + Principal30 + Kind16
    let reply = parallel::memory::current::Reply {
        block: 0,
        caller: Principal::anonymous(),
    };
    assert_eq!(reply.payload_bytes(), 66);
}

#[test]
fn native_command_producers_keep_all_three_exact_memo_contracts() {
    for workflow in [
        "local",
        "parallel",
        "sequence",
        "scheduled",
        "child",
        "fanout",
        "relay",
    ] {
        for (run, job, units) in [
            (0, 0, 1),
            (128, 256, 1_000_000),
            (u64::MAX, u64::MAX, u64::MAX),
        ] {
            let kind = wire::Kind::Audit;
            let detail = match workflow {
                "fanout" => Some((12, u64::MAX)),
                "relay" => Some((7, 0)),
                _ => None,
            };
            let memo = match workflow {
                "fanout" => flow::encode_message(&wire::FanoutMemo {
                    workflow: workflow.into(),
                    run,
                    job,
                    slot: 12,
                    observations: detail.unwrap().0,
                    observed_total: detail.unwrap().1,
                }),
                "relay" => flow::encode_message(&wire::RelayMemo {
                    workflow: workflow.into(),
                    run,
                    job,
                    hop: detail.unwrap().0,
                }),
                _ => flow::encode_message(&wire::Memo {
                    workflow: workflow.into(),
                    run,
                    job,
                    kind,
                }),
            }
            .unwrap();
            let expected = wire::Command {
                kind,
                run: run.into(),
                job: job.into(),
                units: units.into(),
                topic: vec![7; 256],
                metadata: wire::Metadata {
                    memo: Some(memo),
                    created_at_time: Some(0),
                    expire_at: Some(u64::MAX),
                },
            };
            let input = command(
                workflow,
                run,
                job,
                units,
                &expected.topic,
                0,
                u64::MAX,
                kind,
                detail,
            );
            #[cfg(feature = "tripwire-workload")]
            let expected_route = encode_route(&expected).unwrap();
            #[cfg(not(feature = "tripwire-workload"))]
            let expected_route = wire::reactor::encode_command(expected.as_ref()).unwrap();
            assert_eq!(input.encode_route().unwrap(), expected_route);
            assert_eq!(
                cdk_rsx::wire::encode(&input, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap(),
                cdk_rsx::wire::encode(&expected, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).unwrap(),
            );
            input.with_ref(|value| {
                assert_eq!(value.topic.as_ptr(), expected.topic.as_ptr());
                assert_eq!(value.metadata, expected.metadata.as_ref());
            });
        }
    }
}
