//! Native mechanism screen. Source inputs are prepared outside measured phases;
//! every open/receive/process/take/reclaim Store scope remains explicit.
use candid::{Nat, Principal};
use cdk_rsx_reactor::{
    Address, Batch, CompletionKind, Decision, Origin, Outcome, Priority, Reactor, Runtime,
    Settings,
    wire::{Frame, Payload, Segment},
};
use cdk_rsx_store::{
    Bindings, Memory, MemoryContract, Persistent, Result, Store, VecMemory,
    binding::Actor,
    memory::{RetainedRegion, RetainedRegionMut},
    module::initialize_actor,
};
use serde::Serialize;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    time::Instant,
};
#[allow(dead_code)]
#[path = "../../../../bench/fourcans/src/wire.rs"]
mod four_wire;

static RECORD: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);
static FREES: AtomicU64 = AtomicU64::new(0);
static FREE_BYTES: AtomicU64 = AtomicU64::new(0);
struct ObservedAllocator;
#[global_allocator]
static ALLOCATOR: ObservedAllocator = ObservedAllocator;
// SAFETY: allocations delegate unchanged to System. Atomic observations neither
// access allocations nor change their lifetime or allocator authority.
unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if RECORD.load(Relaxed) {
            ALLOCS.fetch_add(1, Relaxed);
            ALLOC_BYTES.fetch_add(layout.size() as u64, Relaxed);
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if RECORD.load(Relaxed) {
            ALLOCS.fetch_add(1, Relaxed);
            ALLOC_BYTES.fetch_add(layout.size() as u64, Relaxed);
        }
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if RECORD.load(Relaxed) {
            FREES.fetch_add(1, Relaxed);
            FREE_BYTES.fetch_add(layout.size() as u64, Relaxed);
        }
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, len: usize) -> *mut u8 {
        if RECORD.load(Relaxed) {
            ALLOCS.fetch_add(1, Relaxed);
            ALLOC_BYTES.fetch_add(len as u64, Relaxed);
            FREES.fetch_add(1, Relaxed);
            FREE_BYTES.fetch_add(layout.size() as u64, Relaxed);
        }
        unsafe { System.realloc(ptr, layout, len) }
    }
}
#[derive(Default)]
struct Traffic {
    reads: Cell<u64>,
    read_bytes: Cell<u64>,
    writes: Cell<u64>,
    write_bytes: Cell<u64>,
    regions: Cell<u64>,
    regions_mut: Cell<u64>,
    windows: Cell<u64>,
    window_bytes: Cell<u64>,
    windows_mut: Cell<u64>,
    window_bytes_mut: Cell<u64>,
    pair_bytes: Cell<u64>,
}
impl Traffic {
    fn reset(&self) {
        for counter in [
            &self.reads,
            &self.read_bytes,
            &self.writes,
            &self.write_bytes,
            &self.regions,
            &self.regions_mut,
            &self.windows,
            &self.window_bytes,
            &self.windows_mut,
            &self.window_bytes_mut,
            &self.pair_bytes,
        ] {
            counter.set(0);
        }
    }
}
struct Observed {
    inner: VecMemory,
    traffic: Rc<Traffic>,
}
// SAFETY: this wrapper owns its complete backing exclusively. Shared counters
// cannot mutate payloads. All identity, range, I/O and loan operations delegate.
unsafe impl Memory for Observed {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.inner.grow_to(n)
    }
    fn fresh_store_id(&self) -> Result<cdk_rsx_store::StoreId> {
        self.inner.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<cdk_rsx_store::StoreId> {
        self.inner.expected_store_id()
    }
    fn validate_store_id(&self, id: cdk_rsx_store::StoreId) -> Result<()> {
        self.inner.validate_store_id(id)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.traffic.reads.set(self.traffic.reads.get() + 1);
        self.traffic
            .read_bytes
            .set(self.traffic.read_bytes.get() + out.len() as u64);
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.traffic.writes.set(self.traffic.writes.get() + 1);
        self.traffic
            .write_bytes
            .set(self.traffic.write_bytes.get() + bytes.len() as u64);
        self.inner.write(offset, bytes)
    }
    fn with_retained_region<T>(
        &self,
        f: impl FnOnce(RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        self.traffic.regions.set(self.traffic.regions.get() + 1);
        self.inner.with_retained_region(f)
    }
    fn with_retained_region_mut<T>(
        &mut self,
        f: impl FnOnce(RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        self.traffic
            .regions_mut
            .set(self.traffic.regions_mut.get() + 1);
        self.inner.with_retained_region_mut(f)
    }
    fn with_retained_bytes<T>(
        &self,
        offset: u64,
        n: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.traffic.windows.set(self.traffic.windows.get() + 1);
        self.traffic
            .window_bytes
            .set(self.traffic.window_bytes.get() + n as u64);
        self.inner.with_retained_bytes(offset, n, f)
    }
    fn with_retained_bytes_mut<T>(
        &mut self,
        offset: u64,
        n: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.traffic
            .windows_mut
            .set(self.traffic.windows_mut.get() + 1);
        self.traffic
            .window_bytes_mut
            .set(self.traffic.window_bytes_mut.get() + n as u64);
        self.inner.with_retained_bytes_mut(offset, n, f)
    }
    fn with_retained_pair<T>(
        &mut self,
        source: (u64, usize),
        target: (u64, usize),
        f: impl FnOnce(&[u8], &mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.traffic
            .pair_bytes
            .set(self.traffic.pair_bytes.get() + target.1 as u64);
        self.inner.with_retained_pair(source, target, f)
    }
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Root {
        pub reactor: cdk_rsx_reactor::memory::v1::MemoryHandle,
    }
    cdk_rsx_store::actor_memory!(Root);
}
#[derive(Bindings)]
struct App {
    reactor: Reactor,
}
struct Harness {
    actor: Actor<v1::Root, App>,
    store: Store<Observed>,
    runtime: Rc<Runtime>,
    traffic: Rc<Traffic>,
}
impl Harness {
    fn new() -> Result<Self> {
        let traffic = Rc::new(Traffic::default());
        let mut store = Store::format(Observed {
            inner: VecMemory::new(),
            traffic: traffic.clone(),
        })?;
        let settings = Settings::default();
        let root = initialize_actor(&mut store, |tx| {
            Ok(v1::Root {
                reactor: cdk_rsx_reactor::memory::v1::new(tx, settings)?,
            })
        })?;
        let runtime = Runtime::new(
            Principal::from_slice(&[1, 1]),
            1,
            cdk_rsx_reactor::scheduler::Scheduler::new(settings.scheduler)?,
        )?;
        let actor = Actor::bind(&store, root, |_, saved| {
            Ok(App {
                reactor: Reactor::bind(saved.reactor, runtime.clone()),
            })
        })?;
        actor.update(&mut store, |app| {
            app.reactor().recover(0)?;
            app.reactor().add_peer(Principal::from_slice(&[2, 1]), 0)?;
            Ok(())
        })?;
        Ok(Self {
            actor,
            store,
            runtime,
            traffic,
        })
    }
}
#[derive(Serialize)]
struct Measurement {
    phase: &'static str,
    host_nanos: u128,
    allocations: u64,
    allocated_bytes: u64,
    frees: u64,
    freed_bytes: u64,
    reads: u64,
    read_bytes: u64,
    writes: u64,
    write_bytes: u64,
    region_loans: u64,
    region_mut_loans: u64,
    window_loans: u64,
    window_bytes: u64,
    window_mut_loans: u64,
    window_mut_bytes: u64,
    pair_bytes: u64,
    live_resources_after: u64,
    retired_resources_after: u64,
    backing_allocated_bytes_after: u64,
}
fn measured<T>(
    h: &mut Harness,
    phase: &'static str,
    f: impl FnOnce(&mut Harness) -> Result<T>,
) -> Result<(T, Measurement)> {
    h.traffic.reset();
    for counter in [&ALLOCS, &ALLOC_BYTES, &FREES, &FREE_BYTES] {
        counter.store(0, Relaxed);
    }
    let start = Instant::now();
    RECORD.store(true, Relaxed);
    let result = f(h);
    RECORD.store(false, Relaxed);
    let host_nanos = start.elapsed().as_nanos();
    let t = &h.traffic;
    let mut m = Measurement {
        phase,
        host_nanos,
        allocations: ALLOCS.load(Relaxed),
        allocated_bytes: ALLOC_BYTES.load(Relaxed),
        frees: FREES.load(Relaxed),
        freed_bytes: FREE_BYTES.load(Relaxed),
        reads: t.reads.get(),
        read_bytes: t.read_bytes.get(),
        writes: t.writes.get(),
        write_bytes: t.write_bytes.get(),
        region_loans: t.regions.get(),
        region_mut_loans: t.regions_mut.get(),
        window_loans: t.windows.get(),
        window_bytes: t.window_bytes.get(),
        window_mut_loans: t.windows_mut.get(),
        window_mut_bytes: t.window_bytes_mut.get(),
        pair_bytes: t.pair_bytes.get(),
        live_resources_after: 0,
        retired_resources_after: 0,
        backing_allocated_bytes_after: 0,
    };
    let stats = h.store.stats()?;
    m.live_resources_after = stats.live_resources;
    m.retired_resources_after = stats.retired_resources;
    m.backing_allocated_bytes_after = stats.allocated_bytes;
    Ok((result?, m))
}
fn actual_four_replies() -> Vec<(String, Vec<u8>)> {
    let mut samples = Vec::new();
    for caller in [Principal::anonymous(), Principal::from_slice(&[42; 29])] {
        for value in [0, 127, 128, 3450, u64::MAX] {
            let output = four_wire::DispatchOutput {
                result: Ok(Nat::from(value)),
                caller,
                metrics: None,
            };
            samples.push((
                format!(
                    "four_dispatch_ok_nat{value}_principal{}",
                    caller.as_slice().len()
                ),
                candid::encode_one(output).unwrap(),
            ));
            let output = four_wire::ObserveOutput {
                total: Nat::from(value),
                caller,
                metrics: None,
            };
            samples.push((
                format!(
                    "four_observe_nat{value}_principal{}",
                    caller.as_slice().len()
                ),
                candid::encode_one(output).unwrap(),
            ));
        }
        let output = four_wire::DispatchOutput {
            result: Err(four_wire::DispatchError::App(
                four_wire::BusinessError::Unavailable,
            )),
            caller,
            metrics: None,
        };
        samples.push((
            format!(
                "four_dispatch_unavailable_principal{}",
                caller.as_slice().len()
            ),
            candid::encode_one(output).unwrap(),
        ));
    }
    samples
}
fn routed_case(trial: usize, name: &str, body: &[u8], request: bool) -> Result<serde_json::Value> {
    let mut h = Harness::new()?;
    let baseline = h.store.stats()?.live_resources;
    let count = 16;
    let producer = Principal::from_slice(&[2, 1]);
    let (_, open) = measured(&mut h, "open", |_| Ok(()))?;
    let batch = Batch {
        version: 1,
        segments: vec![Segment {
            priority: Priority::Interactive,
            frames: (0..count)
                .map(|i| Frame {
                    sequence: i as u64 + 1,
                    required_reader: 1,
                    origin: Origin {
                        caller: Principal::anonymous(),
                        issuer: producer,
                        operation: vec![1, 2, 3],
                    },
                    payload: if request {
                        Payload::Request {
                            id: i as u64,
                            route: "routed".into(),
                            body: body.to_vec(),
                            expires_at: None,
                        }
                    } else {
                        Payload::Notify {
                            route: "routed".into(),
                            body: body.to_vec(),
                        }
                    },
                })
                .collect(),
        }],
    };
    let (_, receive) = measured(&mut h, "receive", |h| {
        h.actor.update(&mut h.store, |app| {
            assert!(matches!(
                app.reactor().receive(producer, batch, 0, || 0)?,
                cdk_rsx_reactor::Acknowledgement::Accepted(_)
            ));
            Ok(())
        })
    })?;
    let (_, process) = measured(&mut h, "process", |h| {
        for _ in 0..count {
            h.actor.update(&mut h.store, |app| {
                assert!(app.reactor().process_one(
                    Priority::Interactive,
                    0,
                    |context, route, input| {
                        assert_eq!(route, "routed");
                        assert_eq!(input, body);
                        assert_eq!(context.request.is_some(), request);
                        Ok(Decision::Reply(Vec::new()))
                    }
                )?);
                Ok(())
            })?;
        }
        Ok(())
    })?;
    let (_, take) = measured(&mut h, "take", |h| {
        if request {
            h.actor.update(&mut h.store, |app| {
                let mut exchange = app
                    .reactor()
                    .prepare_exchange(Priority::Control, 0)?
                    .unwrap();
                assert_eq!(exchange.batch.segments[0].frames.len(), count);
                app.reactor().finish_exchange(
                    &mut exchange,
                    Some(cdk_rsx_reactor::Acknowledgement::Accepted(vec![
                        cdk_rsx_reactor::wire::Prefix {
                            priority: Priority::Control,
                            accepted: count as u64,
                        },
                    ])),
                    0,
                )
            })?;
        }
        Ok(())
    })?;
    let (cleanup_turns, cleanup) = measured(&mut h, "cleanup", |h| {
        for turn in 1..=128 {
            let p = h.actor.reclaim(&mut h.store, 8)?;
            assert!(p.work_units <= 8);
            if !p.pending {
                return Ok(turn);
            }
        }
        panic!("cleanup did not drain")
    })?;
    assert_eq!(h.store.stats()?.live_resources, baseline);
    assert_eq!(h.runtime.incoming_readiness(0).backlog, 0);
    assert_eq!(h.runtime.outgoing_readiness(0).backlog, 0);
    assert_eq!(h.runtime.scheduler.stats().callback_units, 0);
    Ok(
        serde_json::json!({"kind": "case", "trial": trial, "name": name, "body_bytes": body.len(),
        "completion": if request { "Request" } else { "Notify" }, "items": count, "cleanup_turns": cleanup_turns,
        "phases": [open, receive, process, take, cleanup]}),
    )
}
fn main() -> Result<()> {
    let trials = std::env::args()
        .nth(1)
        .map(|s| s.parse::<usize>().unwrap())
        .unwrap_or(7);
    let actual = actual_four_replies();
    let sizes: Vec<_> = actual.iter().map(|(name, body)| serde_json::json!({"name": name, "bytes": body.len(), "external": body.len() > 32})).collect();
    println!(
        "{}",
        serde_json::json!({"kind": "four_reply_sizes", "rows": sizes, "source": "included unchanged fourcans/src/wire.rs; real endpoint constructors use telemetry=false; values sample the full u64 output range; principal widths 1 and29"})
    );
    let mut cases: Vec<_> = [0, 16, 32, 33, 257, 65_537, 1_800_001]
        .into_iter()
        .map(|len| {
            (
                format!("raw_{len}"),
                (0..len).map(|i| (i % 251) as u8).collect::<Vec<_>>(),
            )
        })
        .collect();
    cases.push(actual[0].clone());
    cases.push(actual[1].clone());
    for trial in 0..trials {
        for (name, body) in &cases {
            for kind in [CompletionKind::Response, CompletionKind::Event] {
                let mut h = Harness::new()?;
                let baseline = h.store.stats()?.live_resources;
                let count = if body.len() > 1_000_000 { 1 } else { 16 };
                let producer = Principal::from_slice(&[2, 1]);
                let (addresses, open) = measured(&mut h, "open", |h| {
                    (0..count)
                        .map(|_| {
                            h.actor
                                .update(&mut h.store, |app| app.reactor().open(producer, kind))
                        })
                        .collect::<Result<Vec<Address>>>()
                })?;
                let batch = Batch {
                    version: 1,
                    segments: vec![Segment {
                        priority: Priority::Control,
                        frames: addresses
                            .iter()
                            .enumerate()
                            .map(|(i, address)| Frame {
                                sequence: i as u64 + 1,
                                required_reader: 1,
                                origin: Origin {
                                    caller: Principal::anonymous(),
                                    issuer: producer,
                                    operation: vec![1, 2, 3],
                                },
                                payload: match kind {
                                    CompletionKind::Response => Payload::Response {
                                        id: address.id,
                                        route: "work.dispatch".into(),
                                        outcome: Outcome::Reply(body.clone()),
                                    },
                                    CompletionKind::Event => Payload::Event {
                                        id: address.id,
                                        body: body.clone(),
                                    },
                                },
                            })
                            .collect(),
                    }],
                };
                let (_, receive) = measured(&mut h, "receive", |h| {
                    h.actor.update(&mut h.store, |app| {
                        assert!(matches!(
                            app.reactor().receive(producer, batch, 0, || 0)?,
                            cdk_rsx_reactor::Acknowledgement::Accepted(_)
                        ));
                        Ok(())
                    })
                })?;
                let (_, process) = measured(&mut h, "process", |h| {
                    for _ in 0..count {
                        h.actor.update(&mut h.store, |app| {
                            assert!(app.reactor().process_one(
                                Priority::Control,
                                0,
                                |_, _, _| -> Result<Decision<Vec<u8>>> { unreachable!() }
                            )?);
                            Ok(())
                        })?;
                    }
                    Ok(())
                })?;
                let (_, consume) = measured(&mut h, "take", |h| {
                    for address in addresses {
                        h.actor.update(&mut h.store, |app| {
                            let Some(Outcome::Reply(saved)) = app.reactor().take_result(address)?
                            else {
                                panic!("missing reply")
                            };
                            assert_eq!(saved.as_slice(), body);
                            Ok(())
                        })?;
                    }
                    Ok(())
                })?;
                let (cleanup_turns, cleanup) = measured(&mut h, "cleanup", |h| {
                    for turn in 1..=128 {
                        let p = h.actor.reclaim(&mut h.store, 8)?;
                        assert!(p.work_units <= 8);
                        if !p.pending {
                            return Ok(turn);
                        }
                    }
                    panic!("cleanup did not drain")
                })?;
                assert_eq!(h.store.stats()?.live_resources, baseline);
                assert_eq!(h.runtime.incoming_readiness(0).backlog, 0);
                assert_eq!(h.runtime.scheduler.stats().callback_units, 0);
                println!(
                    "{}",
                    serde_json::json!({"kind": "case", "trial": trial, "name": name, "body_bytes": body.len(), "completion": format!("{kind:?}"), "items": count, "cleanup_turns": cleanup_turns, "phases": [open, receive, process, consume, cleanup]})
                );
            }
        }
        // Negative controls cover the routed Frame variant whose representation
        // changed. They use the same body widths, Store scopes and queue cleanup.
        for (name, body) in &actual[..2] {
            for request in [true, false] {
                println!("{}", routed_case(trial, name, body, request)?);
            }
        }
    }
    Ok(())
}
