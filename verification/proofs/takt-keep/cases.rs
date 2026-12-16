// Each bit independently changes one observation. The valid snapshot has
// equal local execution/node/visit IDs in two distinct workflow namespaces.
const WRONG_NAMESPACE: u16 = 1;
const UNCERTAIN: u16 = 2;
const ATTEMPT: u16 = 4;
const RETRIED: u16 = 8;
const LOST_WAKE: u16 = 16;
const ENGINE_BUSY: u16 = 32;
const WRONG_ADDRESS: u16 = 64;
const LOST_WATCH: u16 = 128;
const LOST_COMPLETION: u16 = 256;
const FENCED: u16 = 512;
const DEPOSITED: u16 = 1024;
const WRONG_PRODUCER: u16 = 2048;
const LOST_FRAME: u16 = 4096;
const WRONG_ID: u16 = 8192;
const WRONG_ROUTE: u16 = 16384;
const EXPIRED: u16 = 32768;

const CALLBACK: u8 = 1;
const PERMIT: u8 = 2;
const PHYSICAL: u8 = 4;
const UNPAUSED: u8 = 8;
const OUTBOUND: u8 = 16;
const REACTOR_BUSY: u8 = 32;
const WRONG_LOGICAL_COUNT: u8 = 64;
const WRONG_PENDING_COUNT: u8 = 128;

fn engine(id: u8, faults: u16) -> Engine<(), ()> {
    let bad = |flag| faults & flag != 0;
    let namespace = 10 + u64::from(id);
    let mut retries = [0; 16];
    retries[0] = bad(RETRIED) as u32;
    let task = Task {
        key: Key {
            namespace: namespace ^ bad(WRONG_NAMESPACE) as u64,
            execution: 1,
            node: 1,
            visit: 1,
            version: 1,
        },
        uncertain: bad(UNCERTAIN),
        attempt: 1 + bad(ATTEMPT) as u32,
        retries,
        resolved_through: 0,
        handler: false,
        reply: None,
        request: Some(Request { canister: id, route: Route(id), transport: Transport::Reactor }),
        external: External(Some(Address { canister: 9, id: u64::from(id ^ bad(WRONG_ADDRESS) as u8) })),
    };
    let node = Node {
        id: 1,
        visit: 1,
        phase: Phase::Calling,
        task: Some(task),
        producer: None,
        visit_finished: false,
        wake: (!bad(LOST_WAKE)).then_some(0),
        queued: false,
        data: PhantomData,
    };
    let execution = Execution {
        id: 1,
        version: 1,
        status: SharedStatus::Running,
        signature: Some([1; 32]),
        nodes: One([node]),
    };
    Engine {
        namespace,
        access: (),
        pending: 1,
        logical_calls: 1,
        active_calls: bad(ENGINE_BUSY) as u32,
        physical: [],
        calls: [],
        coordinated: [],
        ready: [],
        executions: One([execution]),
        wakes: Wakes(Wake::Node(Work { execution: 1, node: 1, visit: 1 })),
    }
}

fn completion(id: u8, faults: u16) -> Option<Completion> {
    (faults & LOST_COMPLETION == 0).then_some(Completion {
        kind: CompletionKind::Response,
        producer: id ^ (faults & WRONG_PRODUCER != 0) as u8,
        route: Some(Route(id)),
        value: (faults & DEPOSITED != 0).then_some(()),
        fenced: faults & FENCED != 0,
    })
}

fn inbox(id: u8, faults: u16) -> (PeerKey, Peer) {
    let payload = SharedPayload::Response {
        id: u64::from(id ^ (faults & WRONG_ID != 0) as u8),
        route: Route(id ^ (faults & WRONG_ROUTE != 0) as u8),
        outcome: if faults & EXPIRED == 0 { SharedOutcome::Reply(()) } else { SharedOutcome::Expired },
    };
    let entry = Entry { blocked: false, frame: Frame { required_reader: 1, payload } };
    let incoming = (faults & LOST_FRAME == 0).then_some((0, entry));
    (PeerKey(id), Peer { lanes: [Lane { incoming }] })
}

fn check(left: u16, right: u16, gate: u8, reverse: bool) -> Result<()> {
    let engines = [engine(0, left), engine(1, right)];
    let watches =
        TransientMap([(left & LOST_WATCH == 0).then_some(()), (right & LOST_WATCH == 0).then_some(())]);
    let completions = TransientMap([completion(0, left), completion(1, right)]);
    let mut peers = [inbox(0, left), inbox(1, right)];
    if reverse {
        peers.swap(0, 1);
    }
    let incoming = (left & LOST_FRAME == 0) as u64 + (right & LOST_FRAME == 0) as u64;
    let indexes = Indexes {
        incoming,
        in_flight: [],
        subscriptions: 0,
        recipients: 0,
        outgoing: (gate & OUTBOUND != 0) as u64,
    };
    let reactor = ReactorView {
        runtime: RuntimeView {
            reader_version: 1,
            canister: 9,
            access: PhantomData,
            watches: Saved(watches),
            indexes: Saved(indexes),
        },
        state: Saved(State {
            completions,
            peers,
            active_calls: (gate & REACTOR_BUSY != 0) as u64,
            publications: [],
            topics: [],
        }),
    };
    let scheduler = Scheduler {
        callback_units: (gate & CALLBACK != 0) as u32,
        permits: (gate & PERMIT != 0) as u32,
    };
    let counts = Counts {
        physical_calls: (gate & PHYSICAL != 0) as u32,
        logical_calls: 2 - (gate & WRONG_LOGICAL_COUNT != 0) as u32,
        pending: 2 - (gate & WRONG_PENDING_COUNT != 0) as u32,
    };
    Runtime { permits: Saved([]) }.check(engines, reactor, scheduler, counts, gate & UNPAUSED == 0)
}

#[kani::proof]
#[kani::unwind(4)]
fn two_namespace_queued_keep() {
    let (left, right, gate, reverse) = (kani::any(), kani::any(), kani::any(), kani::any());
    let accepted = check(left, right, gate, reverse).is_ok();
    assert!(accepted == (left == 0 && right == 0 && gate == 0), "KEEP_ACCEPTS_EXACT_TWO_CALL_SNAPSHOT");
    kani::cover!(accepted && !reverse, "two distinct queued calls pass");
    kani::cover!(accepted && reverse, "reversed peer traversal passes");
    kani::cover!(!accepted && left == WRONG_ID && right == 0 && gate == 0, "duplicate inbox ID refuses");
    kani::cover!(!accepted && left == 0 && right == LOST_FRAME && gate == 0, "missing inbox entry refuses");
    kani::cover!(!accepted && left == UNCERTAIN && right == 0 && gate == 0, "uncertain effect refuses");
    kani::cover!(!accepted && left == 0 && right == 0 && gate == CALLBACK, "live callback refuses");
}

#[kani::proof]
#[kani::unwind(4)]
fn negative_two_replies_are_enough() {
    let result = check(0, WRONG_ROUTE, 0, true);
    assert!(
        result == Err(Error::InvalidInput("queued-reply KEEP has an unmatched inbox reply")),
        "MISBOUND_ROUTE_REACHES_INBOX_GATE"
    );
    assert!(result.is_ok(), "NEGATIVE_TWO_REPLIES_IGNORE_ROUTE");
}

fn main() {}
