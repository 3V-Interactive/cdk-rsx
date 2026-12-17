const NS: u64 = 11;
const ID: u64 = 87;
const PRIOR: Work = Work {
    execution: 86,
    node: 5,
    visit: 3,
};

fn blocked(id: u32, safety: Safety, args: [u8; 8]) -> Node<u8, u8> {
    let key = Key {
        namespace: NS,
        execution: ID,
        node: id,
        visit: u64::from(id) + 2,
        version: 3,
    };
    let request = SavedRequest {
        canister: 7,
        caller: 4,
        route: u64::from(id),
        reader_version: 2,
        args,
        expires_at: Some(130).into(),
        transport: Transport::NativeUpdate,
        priority: Priority::Interactive,
    };
    let task = Task {
        key,
        input: 19,
        safety,
        safe_until: Some(100).into(),
        retries: [1; 16],
        attempt: 17,
        uncertain: true,
        reply: None.into(),
        request: Some(request).into(),
        handler: false,
        external: None.into(),
        next: Some(4).into(),
        resolved_through: 0,
    };
    Node {
        id,
        parent: None.into(),
        step: 7,
        data: 23,
        visit: key.visit,
        visit_finished: false,
        phase: Phase::Blocked(BlockReason::Unknown),
        task: Some(task).into(),
        wake: None.into(),
        queued: false,
        continuation: None.into(),
        producer: None.into(),
        children: None.into(),
        results: None.into(),
        remaining: 0,
    }
}

fn saved(rows: [Node<u8, u8>; 2]) -> Nodes<u8, u8> {
    Nodes {
        rows: RefCell::new(NodeTable { entries: rows }),
        writes: std::cell::Cell::new(0),
    }
}
fn fixture(nodes: &Nodes<u8, u8>) -> Engine<'_, u8, u8> {
    let execution = Execution {
        id: ID,
        version: 3,
        status: SharedStatus::Running,
        nodes,
    };
    let mut ready = VecDeque::with_capacity(4);
    ready.push_back(PRIOR);
    Engine {
        namespace: NS,
        state: Binding(RefCell::new(State {
            executions: Single(execution),
            ready,
        })),
        access: (),
        runtime: Runtime::default(),
    }
}

fn admitted(row: &mut Node<u8, u8>) -> Work {
    row.phase = Phase::Ready;
    row.queued = true;
    row.task.as_mut().unwrap().retries = [0; 16];
    Work {
        execution: ID,
        node: row.id,
        visit: row.visit,
    }
}

fn inspect(engine: &Engine<'_, u8, u8>, expected: &[Node<u8, u8>; 2], work: &[Work]) {
    let saved = engine.state.0.borrow();
    let execution = &saved.executions.0;
    let table = execution.nodes.rows.borrow();
    assert!(
        table.entries.len() == 2
            && table.entries[0] == expected[0]
            && table.entries[1] == expected[1],
        "exact saved rows including every task field and request byte"
    );
    assert!(
        execution.nodes.writes.get() as usize == work.len() - 1,
        "one existing slot write per admitted task and no writes on refusal"
    );
    assert!(
        saved.ready.len() == work.len()
            && saved.ready.front() == Some(&PRIOR)
            && saved.ready.get(1) == work.get(1)
            && saved.ready.get(2) == work.get(2),
        "exact ready identities preserve the older work and FIFO order"
    );
    assert!(
        engine.runtime.notifications.get() == u8::from(work.len() > 1)
            && engine.runtime.last.get() == if work.len() > 1 { NS } else { 0 },
        "one change notification on success and none on refusal"
    );
}

#[kani::proof]
#[kani::unwind(6)]
fn resume_first() {
    resume_one(0);
}

#[kani::proof]
#[kani::unwind(6)]
fn resume_last() {
    resume_one(1);
}

// Keep the two ranks separate so CBMC need not compare symbolic byte
// offsets across every field in both rows.
fn resume_one(index: usize) {
    let mut rows = [
        blocked(3, Safety::Idempotent, kani::any()),
        blocked(71, Safety::Idempotent, kani::any()),
    ];
    let task = rows[index].task.as_mut().unwrap();
    let uncertain = kani::any();
    task.uncertain = uncertain;
    let mode = kani::any::<u8>() % 3;
    task.safety = match mode {
        0 => Safety::ReadOnly,
        1 => Safety::Idempotent,
        _ => Safety::Reconcile,
    };
    let pending = kani::any();
    if pending {
        task.request.as_mut().unwrap().transport = Transport::Reactor;
        task.external = Some(ExternalAddress { canister: 7, id: 8 }).into();
    }
    let mut key = task.key;
    let stale = kani::any();
    if stale {
        key.version += 1;
    }
    let now = kani::any::<u64>();
    let expected = if stale {
        Err(Problem::StaleKey)
    } else if pending {
        Err(Problem::Pending)
    } else if (mode == 1 && now >= 100) || (mode == 2 && uncertain) {
        Err(Problem::UnsafeRetry)
    } else {
        Ok(())
    };
    let table = saved(rows);
    let engine = fixture(&table);
    let result = engine.resume(key, now).unwrap();
    assert!(
        result == expected,
        "admit exactly the permitted key and retry time"
    );
    let mut work = [PRIOR; 2];
    let count = if expected.is_ok() {
        work[1] = admitted(&mut rows[index]);
        2
    } else {
        1
    };
    // Cover admission before inspecting its effects. A deliberately broken
    // commit must still exercise every decision in the negative controls.
    kani::cover!(
        result.is_ok() && mode == 1 && now == 99,
        "idempotent retry just before expiry"
    );
    kani::cover!(result.is_ok() && mode == 0, "read-only retry");
    kani::cover!(result == Err(Problem::Pending), "pending Reactor address");
    kani::cover!(result.is_ok() && mode == 2, "known reconciliation retry");
    kani::cover!(result == Err(Problem::StaleKey), "stale key refusal");
    kani::cover!(
        result == Err(Problem::UnsafeRetry) && mode == 2,
        "uncertain reconciliation refusal"
    );
    kani::cover!(
        result == Err(Problem::UnsafeRetry) && mode == 1 && now == 100,
        "strict expiry refusal"
    );
    inspect(&engine, &rows, &work[..count]);
}

#[kani::proof]
#[kani::unwind(6)]
fn batch_saved() {
    let mut rows = [
        blocked(3, Safety::ReadOnly, kani::any()),
        blocked(71, Safety::Reconcile, kani::any()),
    ];
    let refuse = kani::any();
    rows[1].task.as_mut().unwrap().uncertain = refuse;
    let table = saved(rows);
    let engine = fixture(&table);
    let result = engine.retry_execution(ID, 99).unwrap();
    assert!(
        result
            == if refuse {
                Err(Problem::UnsafeRetry)
            } else {
                Ok(())
            },
        "batch admission checks the second row before committing the first"
    );
    let mut work = [PRIOR; 3];
    let count = if refuse {
        1
    } else {
        work[1] = admitted(&mut rows[0]);
        work[2] = admitted(&mut rows[1]);
        3
    };
    kani::cover!(result.is_ok(), "two tasks spill behind prior ready work");
    kani::cover!(
        result.is_err(),
        "late refusal leaves the whole batch untouched"
    );
    inspect(&engine, &rows, &work[..count]);
}
