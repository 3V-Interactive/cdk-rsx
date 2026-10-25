//! Golden effects from all seven unchanged JSON graphs through the actual heap Engine.
//! Controlled participants replace IC transport; PocketIC qualifies the real wire and scheduler separately.
use super::*;
use hrrt_common::PayloadSize;
use hrrt_takt::{Definition, Known, Phase, Run, Status};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
#[derive(Default)]
struct State {
    effects: Vec<(Principal, wire::Kind)>,
    totals: BTreeMap<Principal, u64>,
    blocks: BTreeMap<Principal, u64>,
    observes: usize,
    event: Option<Vec<u8>>,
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
    ) -> hrrt_common::Result<Known<I, E>> {
        let plan = (child.request)(input);
        assert_eq!(plan.destination, expected_producer);
        let target = context.next_event.unwrap();
        let child_input: scheduled::data::Request = flow::decode_message(&plan.input).unwrap();
        let job = child_input.job;
        let host = Host {
            state: self.0.state.clone(),
            canister: plan.destination,
        };
        let definition =
            scheduled::generated::Workflow::new(scheduled::operations::Operations::new(&host));
        let scheduled::data::Progress::Request(result) = run(
            &host,
            &definition,
            scheduled::data::Progress::Request(child_input),
        );
        let event = flow::coordination::Event {
            target: target.into(),
            chain: plan.topic.chain,
            block: (*result.blocks.last().unwrap()).into(),
            topic: plan.topic.key,
            payload: flow::encode_message(&Nat::from(job)).unwrap(),
        };
        self.0.state.borrow_mut().event = Some(flow::encode_message(&event).unwrap());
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
        command: wire::Command,
    ) -> hrrt_common::Result<wire::DispatchResult> {
        let mut s = self.state.borrow_mut();
        s.effects.push((self.canister, command.kind));
        *s.totals.entry(self.canister).or_default() += number(&command.units);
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
        canister: request.canister,
    };
    if request.route == "work.dispatch" {
        let command: wire::Command = flow::decode_message(&request.args).unwrap();
        let result = remote
            .dispatch(request.caller, ticket.context.now, command)
            .unwrap();
        flow::encode_message(&wire::DispatchOutput {
            result,
            caller: request.caller,
            metrics: None,
        })
        .unwrap()
    } else {
        let _: wire::ObserveInput = flow::decode_message(&request.args).unwrap();
        let mut state = host.state.borrow_mut();
        state.observes += 1;
        let total = *state.totals.get(&request.canister).unwrap_or(&0);
        flow::encode_message(&wire::ObserveOutput {
            total: total.into(),
            caller: request.caller,
            metrics: None,
        })
        .unwrap()
    }
}
fn run<F: Definition>(host: &Host, def: &F, input: F::Data) -> F::Data {
    let scheduler = hrrt_reactor::scheduler::Scheduler::new(Default::default()).unwrap();
    let runtime = flow::Runtime::new(Default::default(), scheduler).unwrap();
    let engine = flow::Engine::new(1, Default::default(), runtime).unwrap();
    let id = engine.send(def, input, 100, 32).unwrap().unwrap();
    let mut now = 100;
    for _ in 0..512 {
        if let Run::Call(ticket) = engine.run_one(def, now).unwrap() {
            let bytes = participant(host, &ticket);
            assert!(engine.receive(def, &ticket, &bytes, now).unwrap());
            engine.physical_exit(&ticket).unwrap();
        }
        let saved = engine.snapshot(id).unwrap().unwrap();
        match saved.status {
            Status::Succeeded(data) => return data,
            Status::Failed(_) => panic!("source graph failed"),
            _ => {}
        }
        if let Some(wait) = saved.nodes.iter().find(|n| n.phase == Phase::Awaiting) {
            let bytes = host.state.borrow_mut().event.take().expect("child event");
            let producer = def.event_source(wait.step, &wait.data).unwrap();
            engine
                .signal(def, wait.key, producer, &bytes, now)
                .unwrap()
                .unwrap();
        }
        if let Some(at) = engine.deadline().unwrap() {
            now = now.max(at);
        }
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
            let result = run(&host, &def, $module::data::Progress::Request(seed().into()));
            assert_eq!(
                host.state.borrow().effects.len(),
                $count,
                stringify!($module)
            );
            result
        }};
    }
    let local::data::Progress::Request(local) = check!(local, 2);
    assert_eq!(local.blocks.len(), 2);
    let parallel::data::Progress::Request(parallel) = check!(parallel, 3) else {
        panic!()
    };
    assert_eq!(parallel.blocks.len(), 3);
    let sequence::data::Progress::Request(sequence) = check!(sequence, 4);
    assert_eq!(sequence.blocks.len(), 4);
    let scheduled::data::Progress::Request(scheduled) = check!(scheduled, 1);
    assert_eq!(scheduled.blocks.len(), 1);
    let child::data::Progress::Request(child) = check!(child, 2);
    assert_eq!(child.blocks.len(), 2);
    let fanout::data::Progress::Request(fanout) = check!(fanout, 1) else {
        panic!()
    };
    assert_eq!(fanout.observations, 12);
    assert_eq!(fanout.observed_total, 0);
    let relay::data::Progress::Request(relay) = check!(relay, 8) else {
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
    run(&host, &def, scheduled::data::Progress::Request(seed.into()));
    assert_eq!(host.state.borrow().effects.len(), 2);
}
#[test]
fn scheduled_wire_round_trip_preserves_finite_child_fields() {
    let request: scheduled::data::Request = seed().into();
    let bytes = flow::encode_message(&request).unwrap();
    let decoded: scheduled::data::Request = flow::decode_message(&bytes).unwrap();
    assert_eq!(decoded, request);
    let mut trailing = bytes;
    trailing.push(0);
    assert!(flow::decode_message::<scheduled::data::Request>(&trailing).is_err());
    let mut oversized = request;
    oversized.topic = vec![0; 257];
    let bytes = flow::encode_message(&oversized).unwrap();
    assert!(flow::decode_message::<scheduled::data::Request>(&bytes).is_err());
}

#[test]
fn source_framed_payload_sizes_match_exact_admission_boundaries() {
    macro_rules! boundary {
        ($module:ident,$bytes:expr) => {{
            let host = Host::new();
            let def =
                $module::generated::Workflow::new($module::operations::Operations::new(&host));
            let mut request: $module::data::Request = seed().into();
            request.topic = vec![1, 2, 3];
            request.blocks = vec![11, 12];
            let value = $module::data::Progress::Request(request);
            assert_eq!(value.payload_bytes(), $bytes, stringify!($module));
            assert_eq!($module::data::Error::Transport.payload_bytes(), 16);
            let scheduler = hrrt_reactor::scheduler::Scheduler::new(Default::default()).unwrap();
            let runtime = flow::Runtime::new(Default::default(), scheduler).unwrap();
            let denied = flow::Engine::new(
                1,
                flow::Settings {
                    max_data_bytes: $bytes - 1,
                    ..Default::default()
                },
                runtime.clone(),
            )
            .unwrap();
            assert_eq!(
                denied.send(&def, value.clone(), 0, 0).unwrap(),
                Err(flow::Problem::PayloadTooLarge)
            );
            assert_eq!(denied.pending().unwrap(), 0);
            let exact = flow::Engine::new(
                2,
                flow::Settings {
                    max_data_bytes: $bytes,
                    ..Default::default()
                },
                runtime,
            )
            .unwrap();
            assert_eq!(exact.send(&def, value, 0, 0).unwrap(), Ok(0));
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
    assert_eq!(parallel::data::Kind::Reserve.payload_bytes(), 16);
    let parent: parallel::data::Request = seed().into();
    let branch = parallel::data::Branch {
        request: parent,
        target: Principal::anonymous(),
        kind: parallel::data::Kind::Reserve,
    };
    assert_eq!(branch.payload_bytes(), 362); // framed record36 + request280 + Principal30 + Kind16
    let reply = parallel::data::Reply {
        block: 0,
        caller: Principal::anonymous(),
    };
    assert_eq!(reply.payload_bytes(), 66);
}
