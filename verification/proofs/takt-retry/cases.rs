const KEY: Key = Key {
    namespace: 9,
    execution: 10,
    node: 1,
    visit: 4,
    version: 3,
};
const ADDRESS: ExternalAddress = ExternalAddress {
    canister: 11,
    id: 8,
};

fn graph(safety: Safety, until: Option<u64>) -> Graph {
    Graph {
        safety,
        until,
        has_rule: true,
        rule: (
            0,
            Backoff {
                interval_millis: 1,
                multiplier: 1,
                max_delay_millis: 1,
                max_retries: 1,
            },
        ),
    }
}

fn safety() -> Safety {
    match kani::any::<u8>() % 3 {
        0 => Safety::ReadOnly,
        1 => Safety::Idempotent,
        _ => Safety::Reconcile,
    }
}

fn request(transport: Transport) -> Request {
    Request {
        canister: ADDRESS.canister,
        caller: 12,
        route: kani::any(),
        reader_version: kani::any(),
        args: kani::any(),
        expires_at: kani::any(),
        transport,
        priority: if kani::any() {
            Priority::Interactive
        } else {
            Priority::Maintenance
        },
    }
}

fn empty() -> Engine<u8, u8> {
    Engine {
        namespace: KEY.namespace,
        engine: Binding(Some(7)),
        settings: Settings {
            max_concurrent: 1,
            max_data_bytes: 4096,
            max_error_bytes: 1,
        },
        execution: Cell::new(Execution {
            id: KEY.execution,
            version: KEY.version,
            signature: Some(7).into(),
            status: SharedStatus::Running,
        }),
        node: Cell::new(Node {
            id: KEY.node,
            step: 0,
            visit: KEY.visit,
            phase: Phase::Ready,
            data: Rc(5),
            task: None.into(),
            queued: false,
            wake: None.into(),
        }),
        state: RefCell::new(State {
            calls: ReadyQueue::new(),
            coordinated: ReadyQueue::new(),
            wakes: WakeMap(None),
            next_wake: 1,
            logical_calls: 0,
            active_calls: 0,
            physical: Physical(None),
            prefer_coordinated: false,
        }),
        runtime: Runtime {
            current: Cell::new(None),
            active: Cell::new(None),
        },
        ready: Cell::new(None),
        trace_event: Cell::new(None),
        dirty: Cell::new(false),
    }
}

type Fixture = Engine<u8, u8>;
impl Fixture {
    fn task(&self) -> Task<u8, u8> {
        self.node.get().task.expect("missing task")
    }
    fn issue(&self, def: &Graph, input: Request, ready_at: u64, now: u64) -> Run {
        self.prepare(def, input, ready_at).unwrap();
        let reactor = input.transport == Transport::Reactor;
        let work = {
            let state = self.state.borrow();
            if reactor {
                state.coordinated.0
            } else {
                state.calls.0
            }
        };
        self.start_call(work.expect("missing queued call"), def, now, Some(reactor))
            .unwrap()
    }
    fn start(&self, def: &Graph, input: Request) -> CallTicket {
        match self.issue(def, input, 0, 0) {
            Run::Call(ticket) => ticket,
            _ => panic!("missing first attempt"),
        }
    }
    fn wake_at_deadline(&self) -> u64 {
        let (key, Wake::Node(work)) = self
            .state
            .borrow_mut()
            .wakes
            .0
            .take()
            .expect("missing timer")
        else {
            panic!("wrong timer")
        };
        self.wake_node(work, key, key.at).unwrap();
        key.at
    }
    fn receive_failure(&self, ticket: &CallTicket, timeout: bool) -> u64 {
        if timeout {
            self.wake_at_deadline()
        } else {
            if !self
                .apply_reply(&ticket.context, Reply::Unknown, 1)
                .unwrap()
            {
                panic!("unknown reply refused")
            }
            1
        }
    }
    fn process_failure(&self, def: &Graph, now: u64) {
        let mut e = self.execution.get();
        let mut n = self.node.get();
        if self.ready.take() != Some(Self::work(&e, &n)) || n.phase != Phase::Received {
            panic!("missing received work")
        }
        n.queued = false;
        if self
            .consume(&mut e, &mut n, def, now, &mut ReadyQueue::new())
            .unwrap()
        {
            panic!("failure removed a paused or scheduled task")
        }
        self.save_node(&e, &mut n).unwrap();
    }
}

#[kani::proof]
#[kani::unwind(6)]
fn manual_admission() {
    let fixture = empty();
    let mode = safety();
    fixture
        .prepare(&graph(mode, None), request(Transport::Reactor), 0)
        .unwrap();
    let mut node = fixture.node.get();
    let pending: bool = kani::any();
    let uncertain = kani::any();
    let until: Option<u64> = kani::any();
    let now: u64 = kani::any();
    let task = node.task.as_mut().unwrap();
    task.uncertain = uncertain;
    task.safe_until = until.into();
    task.attempt = 1;
    task.retries = [3; 16];
    task.external = pending.then_some(ADDRESS).into();
    let old = *task;
    node.phase = match kani::any::<u8>() % 3 {
        0 => Phase::Calling,
        1 => Phase::Blocked(BlockReason::StorageLimit),
        _ => Phase::Blocked(BlockReason::Unknown),
    };
    fixture.node.set(node);
    let key = if kani::any() {
        KEY
    } else {
        Key { version: 4, ..KEY }
    };
    let allowed = key == KEY
        && node.phase == Phase::Blocked(BlockReason::Unknown)
        && !pending
        && !(mode == Safety::Reconcile && uncertain)
        && !(mode == Safety::Idempotent && until.is_some_and(|at| now >= at));
    let admitted = fixture.resume(key, now).unwrap().is_ok();
    assert!(
        admitted == allowed,
        "manual replay requires a matching, unencumbered safe task"
    );
    assert!(
        fixture.ready.get().is_some() == admitted,
        "only admitted replay publishes work"
    );
    let mut expected = old;
    if admitted {
        expected.retries = [0; 16];
    }
    assert!(
        fixture.task() == expected,
        "resume preserves payload and attempt and resets only retry counters"
    );
    kani::cover!(
        admitted && mode == Safety::Idempotent && until == now.checked_add(1) && until.is_some(),
        "manual last safe nanosecond"
    );
    kani::cover!(
        key == KEY
            && !pending
            && node.phase == Phase::Blocked(BlockReason::Unknown)
            && mode == Safety::Idempotent
            && until == Some(now)
            && !admitted,
        "manual rejected at expiry"
    );
    kani::cover!(
        key == KEY
            && !pending
            && node.phase == Phase::Blocked(BlockReason::Unknown)
            && mode == Safety::Idempotent
            && until == now.checked_sub(1)
            && !admitted,
        "manual rejected after expiry"
    );
    kani::cover!(
        admitted && mode == Safety::Reconcile && !uncertain,
        "definitive failure allows a manual retry"
    );
    kani::cover!(
        admitted && mode == Safety::Idempotent && until.is_none(),
        "SDK admits idempotent retry without evidence deadline"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn manual_refinement() {
    let fixture = empty();
    let mode = safety();
    let pending: bool = kani::any();
    let until = kani::any::<Option<u64>>().map(|time| time.max(1));
    let mut def = graph(mode, until);
    // A live address blocks before rule selection. An unresolved mutation
    // with no rule also blocks. An unaddressed read needs a selected,
    // exhausted rule and Pause to reach a manual decision.
    def.has_rule = (!pending && mode == Safety::ReadOnly) || kani::any();
    def.rule.1.max_retries = if pending || mode == Safety::Reconcile {
        1
    } else {
        0
    };
    let mut node = fixture.node.get();
    node.step = kani::any();
    fixture.node.set(node);
    let transport = if pending || kani::any() {
        Transport::Reactor
    } else if kani::any() {
        Transport::NativeQuery
    } else {
        Transport::NativeUpdate
    };
    let ticket = fixture.start(&def, request(transport));
    let observed = if pending {
        if fixture.attach_address(&ticket, ADDRESS).unwrap().is_err() {
            panic!("initial address refused")
        }
        fixture.wake_at_deadline()
    } else {
        let at = fixture.receive_failure(&ticket, kani::any());
        fixture.process_failure(&def, at);
        at
    };
    let before = fixture.task();
    assert!(
        matches!(
            fixture.node.get().phase,
            Phase::Blocked(
                BlockReason::Unknown | BlockReason::Timeout | BlockReason::RetryExhausted
            )
        ) && fixture.ready.get().is_none()
            && before.key == KEY
            && before.attempt == 1
            && before.request.is_some()
            && before.safety == mode
            && before.uncertain == (mode != Safety::ReadOnly)
            && before.external.into_option() == pending.then_some(ADDRESS)
            && before.safe_until.into_option() == until,
        "manual projection has the blocked first attempt and its exact policy"
    );

    // Shared with TaktManualGuard.Slot. The producer knows nothing about
    // the downstream participant. It must close every row of the table.
    let now = kani::any::<u64>().max(observed);
    let bucket = match until {
        None => 0,
        Some(at) if now < at => 1,
        Some(at) if now == at => 2,
        Some(_) => 3,
    };
    let slot = (if pending { 4 } else { 0 }) + bucket;
    let accepted = match mode {
        Safety::ReadOnly => ACCEPT_READ_ONLY[slot],
        Safety::Idempotent => ACCEPT_IDEMPOTENT[slot],
        Safety::Reconcile => ACCEPT_RECONCILE[slot],
    };
    let decision = fixture.resume(KEY, now).unwrap();
    let published = fixture.ready.get().is_some();
    assert!(
        decision.is_ok() == accepted && published == accepted,
        "resume and ready publication implement the shared Manual decision"
    );
    assert!(
        !published || (!pending && mode != Safety::Reconcile),
        "NoBlindRetry holds at publication"
    );
    assert!(
        !pending || (decision == Err(Problem::Pending) && fixture.task() == before),
        "pending refusal preserves the address and saved request"
    );
    kani::cover!(
        pending && mode == Safety::ReadOnly && def.has_rule && !published,
        "live read timeout refused with remaining budget"
    );
    kani::cover!(
        !pending && mode == Safety::ReadOnly && published,
        "exhausted read admitted"
    );
    kani::cover!(
        !pending && mode == Safety::Reconcile && !def.has_rule && !published,
        "unresolved attempt without a retry rule refused"
    );
    kani::cover!(
        mode == Safety::Idempotent && slot == 0 && published,
        "absent deadline admitted"
    );
    kani::cover!(
        mode == Safety::Idempotent && slot == 1 && published,
        "before expiry admitted"
    );
    kani::cover!(
        mode == Safety::Idempotent && slot == 2 && !published,
        "at expiry refused"
    );
    kani::cover!(
        mode == Safety::Idempotent && slot == 3 && !published,
        "past expiry refused"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn automatic_admission() {
    let fixture = empty();
    let mode = safety();
    fixture
        .prepare(&graph(mode, None), request(Transport::Reactor), 0)
        .unwrap();
    let mut n = fixture.node.get();
    let mut e = fixture.execution.get();
    let now: u64 = kani::any();
    let until: Option<u64> = kani::any();
    let count: u32 = kani::any();
    let limit: u32 = kani::any();
    let index = kani::any::<u8>() % 16;
    let pending: bool = kani::any();
    let uncertain: bool = kani::any();
    let mut def = graph(mode, until);
    def.rule.0 = index;
    def.rule.1.max_retries = limit;
    let t = n.task.as_mut().unwrap();
    t.attempt = 1;
    t.safe_until = until.into();
    t.uncertain = uncertain;
    t.retries = [count; 16];
    t.external = pending.then_some(ADDRESS).into();
    t.reply = Some(SharedOutcome::Err(Failure::Unknown)).into();
    n.phase = Phase::Received;
    let removed = fixture
        .consume(&mut e, &mut n, &def, now, &mut ReadyQueue::new())
        .unwrap();
    let at = (u128::from(now) + 1_000_000).min(u128::from(u64::MAX)) as u64;
    let eligible = count < limit && !pending && !(uncertain && mode == Safety::Reconcile);
    let allowed = eligible && !(mode == Safety::Idempotent && until.is_some_and(|x| x <= at));
    let waiting = n.phase == Phase::RetryWait;
    assert!(
        !removed && waiting == allowed,
        "automatic replay checks the scheduled time and remaining budget"
    );
    let mut expected = [count; 16];
    if allowed {
        expected[index as usize] += 1;
    }
    assert!(
        n.task.as_ref().unwrap().retries == expected,
        "only an admitted rule spends a retry"
    );
    let wake = fixture.state.borrow().wakes.0;
    assert!(
        wake == allowed.then_some((WakeKey { at, ticket: 1 }, Wake::Node(Fixture::work(&e, &n)))),
        "only a safe retry publishes the matching wake"
    );
    let reason = if uncertain && mode != Safety::ReadOnly {
        BlockReason::Unknown
    } else {
        BlockReason::RetryExhausted
    };
    assert!(
        allowed || n.phase == Phase::Blocked(reason),
        "pause distinguishes unresolved from exhausted"
    );
    let expiring = mode == Safety::Idempotent && eligible;
    kani::cover!(
        expiring && waiting && until == at.checked_add(1) && until.is_some(),
        "scheduled one nanosecond before expiry"
    );
    kani::cover!(
        expiring && !waiting && until == Some(at),
        "scheduled exactly at expiry refused"
    );
    kani::cover!(
        expiring && !waiting && until == at.checked_sub(1),
        "scheduled one nanosecond after expiry refused"
    );
    kani::cover!(
        expiring && at == u64::MAX && now > u64::MAX - 1_000_000 && until == Some(at) && !waiting,
        "saturated deadline refused"
    );
    kani::cover!(
        index == 15 && count == u32::MAX - 1 && waiting,
        "last retry of the last rule"
    );
    kani::cover!(
        mode == Safety::ReadOnly && uncertain && waiting,
        "read-only retry allowed"
    );
    kani::cover!(
        pending && count < limit && mode == Safety::ReadOnly && !waiting,
        "mailbox blocks automatic replay"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn saved_retry() {
    let fixture = empty();
    let expires = 4_000_000;
    let def = graph(Safety::Idempotent, Some(expires));
    let input = request(Transport::NativeUpdate);
    let ticket = fixture.start(&def, input);
    let now = fixture.receive_failure(&ticket, true);
    assert!(
        fixture.state.borrow().logical_calls == 0 && fixture.state.borrow().active_calls == 1,
        "logical timeout leaves native callback outstanding"
    );
    fixture.process_failure(&def, now);
    assert!(
        fixture.task().uncertain && fixture.node.get().phase == Phase::RetryWait,
        "uncertain idempotent request scheduled while safe"
    );
    let wake = fixture.wake_at_deadline();
    assert!(
        wake == 3_000_000 && fixture.ready.take().is_some(),
        "retry wakes before the evidence expires"
    );
    let released = fixture.exit_physical(&ticket.context).unwrap();
    assert!(
        released && !fixture.exit_physical(&ticket.context).unwrap(),
        "late native callback releases exactly once"
    );
    let dispatch = match kani::any::<u8>() % 3 {
        0 => expires - 1,
        1 => expires,
        _ => expires + 1,
    };
    let mut replacement = input;
    replacement.args[0] ^= 1;
    replacement.reader_version ^= 1;
    let run = fixture.issue(&def, replacement, wake, dispatch);
    let second = matches!(run, Run::Call(_));
    assert!(
        second == (dispatch < expires),
        "dispatch rechecks expiry after a delayed wake"
    );
    if let Run::Call(retry) = run {
        let saved = retry.request.0;
        assert!(
            saved.args.0 == input.args
                && saved.canister == input.canister
                && saved.caller == input.caller
                && saved.route == input.route
                && saved.reader_version == input.reader_version
                && saved.expires_at.into_option() == input.expires_at
                && saved.transport == input.transport
                && saved.priority == input.priority,
            "retry emits all original fields and bytes"
        );
        assert!(
            retry.request == ticket.request
                && retry.context.key == KEY
                && ticket.context.key == KEY
                && retry.context.attempt == 2
                && ticket.context.attempt == 1,
            "new attempt retains the logical key and request"
        );
        assert!(
            fixture.state.borrow().physical.0
                == Some(CallIdentity {
                    key: KEY,
                    attempt: 2
                }),
            "physical identity uses the new attempt"
        );
    } else {
        assert!(
            run == Run::Progress
                && fixture.node.get().phase == Phase::Blocked(BlockReason::Unknown)
                && fixture.task().attempt == 1
                && fixture.state.borrow().active_calls == 0,
            "expired request publishes no new call"
        );
    }
    kani::cover!(
        second && dispatch == expires - 1,
        "issued immediately before expiry"
    );
    kani::cover!(!second && dispatch == expires, "delayed to expiry");
    kani::cover!(!second && dispatch == expires + 1, "delayed past expiry");
}

#[kani::proof]
#[kani::unwind(6)]
fn reconcile() {
    let fixture = empty();
    let def = graph(Safety::Reconcile, None);
    let ticket = fixture.start(&def, request(Transport::NativeUpdate));
    let timeout = kani::any();
    let now = fixture.receive_failure(&ticket, timeout);
    fixture.process_failure(&def, now);
    let reason = if timeout {
        BlockReason::Timeout
    } else {
        BlockReason::Unknown
    };
    assert!(
        fixture.node.get().phase == Phase::Blocked(reason) && fixture.task().uncertain,
        "both unknown outcomes block automatic reconciliation retry"
    );
    assert!(
        fixture.resume(KEY, now).unwrap() == Err(Problem::UnsafeRetry)
            && fixture.ready.get().is_none(),
        "manual retry cannot bypass uncertainty"
    );
    let stale = Key {
        version: KEY.version + 1,
        ..KEY
    };
    assert!(
        fixture.resolve(stale, Known::Ok(42), now).unwrap() == Err(Problem::StaleKey),
        "wrong task version cannot resolve"
    );
    let success: bool = kani::any();
    let result = if success {
        Known::Ok(42)
    } else {
        Known::Err(6)
    };
    assert!(
        fixture.resolve(KEY, result, now).unwrap().is_ok(),
        "explicit resolution of the blocked task succeeds"
    );
    let t = fixture.task();
    let expected = if success {
        SharedOutcome::Ok(Rc(42))
    } else {
        SharedOutcome::Err(Failure::App(Rc(6)))
    };
    assert!(
        !t.uncertain && t.resolved_through == 1 && t.reply.into_option() == Some(expected),
        "resolution records known outcome and fences attempt"
    );
    let late = fixture
        .apply_reply(&ticket.context, Reply::Ok(99), now)
        .unwrap();
    assert!(
        !late && fixture.task() == t,
        "late success cannot displace the resolution"
    );
    kani::cover!(
        timeout && success && !late,
        "timeout explicitly resolved as success"
    );
    kani::cover!(
        !timeout && !success && !late,
        "unknown explicitly resolved as failure"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn address_binding() {
    let mut fixture = empty();
    let def = graph(Safety::Reconcile, None);
    let ticket = fixture.start(&def, request(Transport::Reactor));
    assert!(
        fixture.attach_address(&ticket, ADDRESS).unwrap().is_ok(),
        "initial address attaches"
    );
    assert!(
        fixture.attach_address(&ticket, ADDRESS).unwrap() == Err(Problem::StaleKey),
        "address cannot be overwritten"
    );
    fixture.wake_at_deadline();
    assert!(
        fixture.node.get().phase == Phase::Blocked(BlockReason::Unknown)
            && fixture.task().uncertain,
        "timeout with external owner blocks immediately"
    );
    assert!(
        fixture.resume(KEY, 3_000_000).unwrap() == Err(Problem::Pending),
        "pending mailbox prevents manual replay"
    );
    let target = driver::Target {
        key: Key {
            namespace: kani::any(),
            execution: kani::any(),
            version: kani::any(),
            node: kani::any(),
            visit: kani::any(),
        },
        attempt: kani::any(),
        address: ExternalAddress {
            canister: kani::any(),
            id: kani::any(),
        },
    };
    fixture.engine.0 = kani::any();
    let accepted = fixture.bound::<Graph>(target, 3_000_000).unwrap();
    let exact = target.key == KEY
        && target.attempt == 1
        && target.address == ADDRESS
        && fixture.engine.0 == Some(7);
    assert!(
        accepted == exact,
        "reply binding requires key attempt address and definition"
    );
    let cleared = fixture.clear_address(KEY, target.address).unwrap();
    assert!(
        cleared == (target.address == ADDRESS),
        "only the saved mailbox can be cleared"
    );
    assert!(
        !cleared || fixture.resume(KEY, 3_000_000).unwrap() == Err(Problem::UnsafeRetry),
        "clearing an address is not a resolution"
    );
    kani::cover!(
        accepted && cleared,
        "matching mailbox accepted after timeout"
    );
    kani::cover!(
        !accepted
            && cleared
            && target.key == KEY
            && target.attempt == 2
            && fixture.engine.0 == Some(7),
        "stale attempt with matching mailbox refused"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn negative_blind_replay() {
    let fixture = empty();
    let def = graph(Safety::Reconcile, None);
    let ticket = fixture.start(&def, request(Transport::NativeUpdate));
    let now = fixture.receive_failure(&ticket, false);
    fixture.process_failure(&def, now);
    assert!(
        fixture.task().uncertain
            && fixture.node.get().phase == Phase::Blocked(BlockReason::Unknown),
        "unknown call reached reconciliation"
    );
    assert!(
        fixture.resume(KEY, now).unwrap().is_ok(),
        "NEGATIVE_BLIND_REPLAY_BEFORE_RESOLUTION"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn negative_inclusive_deadline() {
    let fixture = empty();
    let def = graph(Safety::Idempotent, Some(1_000_001));
    let ticket = fixture.start(&def, request(Transport::NativeUpdate));
    let now = fixture.receive_failure(&ticket, false);
    assert!(
        fixture.task().safe_until.into_option() == Some(now + 1_000_000),
        "one retry would land exactly at expiry"
    );
    fixture.process_failure(&def, now);
    assert!(
        fixture.node.get().phase == Phase::RetryWait,
        "NEGATIVE_SCHEDULE_AT_EXPIRY"
    );
}
