//! Concurrent native graphs with active slot geometry and bounded cleanup.
#![allow(dead_code)]
use cdk_rsx_store::{
    Bindings, Codec, HybridMemory, MemoryContract, Native, Persistent, Result, Store, VecMemory,
    binding::Actor,
    codec::BoundedBytes,
    module::{Module, initialize_actor},
};
use cdk_rsx_takt::runtime::Stats;
use cdk_rsx_takt::{memory::v1 as Mem, *};
use std::{marker::PhantomData, rc::Rc, time::Instant};

#[derive(Clone, Debug, PartialEq, Eq, Persistent, Native)]
struct Medium {
    remaining: u64,
    words: [u64; 32],
    bytes: BoundedBytes<128>,
}

trait Counter: Native + Codec + Clone + PartialEq + std::fmt::Debug {
    fn input(steps: u64) -> Self;
    fn remaining(&self) -> u64;
    fn decrement(&self) -> Self;
}
impl Counter for u64 {
    fn input(steps: u64) -> Self {
        steps
    }
    fn remaining(&self) -> u64 {
        *self
    }
    fn decrement(&self) -> Self {
        self - 1
    }
}
impl Counter for Medium {
    fn input(steps: u64) -> Self {
        Self {
            remaining: steps,
            words: [0x5a; 32],
            bytes: BoundedBytes::new(vec![0x7b; 96]).unwrap(),
        }
    }
    fn remaining(&self) -> u64 {
        self.remaining
    }
    fn decrement(&self) -> Self {
        let mut next = self.clone();
        next.remaining -= 1;
        next
    }
}
impl Counter for [u64; 128] {
    fn input(steps: u64) -> Self {
        let mut data = [0x5a; 128];
        data[0] = steps;
        data
    }
    fn remaining(&self) -> u64 {
        self[0]
    }
    fn decrement(&self) -> Self {
        let mut next = *self;
        next[0] -= 1;
        next
    }
}

struct Flow<D> {
    local: bool,
    branches: u32,
    marker: PhantomData<D>,
}
impl<D: Counter> Definition for Flow<D> {
    type Data = D;
    type Error = u32;
    const ID: &'static str = "research.embedded-payload-screen";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        if self.local {
            NodeKind::Local
        } else {
            NodeKind::Control
        }
    }
    fn step(&self, node: u32, input: &D, _: &Context) -> Step<D, u32> {
        match node {
            0 if input.remaining() > 0 => Step::Parallel {
                branches: (1..=self.branches).map(|n| (n, input.clone())).collect(),
                next: Some(self.branches + 1),
            },
            n if n == self.branches + 1 => Step::Next {
                node: 0,
                data: input.clone(),
            },
            _ => Step::Succeed(input.clone()),
        }
    }
    fn join(&self, _: u32, input: &D, branches: &[D]) -> D {
        assert_eq!(branches.len(), self.branches as usize);
        assert!(branches.iter().all(|d| d == input));
        input.decrement()
    }
}

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Root {
        pub runtime: Mem::runtime::MemoryHandle,
        pub tiny: Mem::MemoryHandle<u64, u32>,
        pub medium: Mem::MemoryHandle<Medium, u32>,
        pub fallback: Mem::MemoryHandle<[u64; 128], u32>,
    }
    cdk_rsx_store::actor_memory!(Root);
}
#[derive(Bindings)]
struct App {
    runtime: Rc<Runtime>,
    tiny: Engine<u64, u32>,
    medium: Engine<Medium, u32>,
    fallback: Engine<[u64; 128], u32>,
}
fn bind(_: Module<v1::Root>, saved: &v1::Root) -> Result<App> {
    let runtime = Rc::new(Runtime::new(
        saved.runtime,
        cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?,
    ));
    Ok(App {
        tiny: Engine::bind(saved.tiny, runtime.clone()),
        medium: Engine::bind(saved.medium, runtime.clone()),
        fallback: Engine::bind(saved.fallback, runtime.clone()),
        runtime,
    })
}
type Backend = HybridMemory<VecMemory, VecMemory>;
fn setup(count: u32) -> Result<(Store<Backend>, Actor<v1::Root, App>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = initialize_actor(&mut store, |tx| {
        let settings = Settings {
            max_pending: count,
            max_results: count,
            result_retention_nanos: 1,
            ..Default::default()
        };
        Ok(v1::Root {
            runtime: Mem::runtime::new(
                tx,
                Mem::RuntimeSettings {
                    max_pending: count,
                    ..Default::default()
                },
            )?,
            tiny: Mem::new(tx, settings)?,
            medium: Mem::new(tx, settings)?,
            fallback: Mem::new(tx, settings)?,
        })
    })?;
    let actor = Actor::bind(&store, root, bind)?;
    Ok((store, actor))
}

macro_rules! case {
    ($function:ident, $field:ident, $data:ty) => {
        fn $function(trial: u32, count: u32, steps: u64, branches: u32, local: bool) -> Result<()> {
            let (mut store, actor) = setup(count)?;
            let initial = store.stats()?;
            let input = <$data as Counter>::input(steps);
            let expected = <$data as Counter>::input(0);
            let flow = Flow::<$data> {
                local,
                branches,
                marker: PhantomData,
            };
            let started = Instant::now();
            let mut commands = 0u64;
            for id in 0..u64::from(count) {
                let admitted = actor
                    .update(&mut store, |app| {
                        app.$field().send(&flow, input.clone(), 0, 0)
                    })?
                    .unwrap();
                assert_eq!(admitted, id);
                commands += 1;
            }
            // Each root forks once before any child is scheduled: the queue
            // contains every admitted root before the first child is appended.
            for _ in 0..count {
                let run = actor.update(&mut store, |app| app.$field().run_one(&flow, 0))?;
                commands += 1;
                assert!(matches!(run, Run::Progress));
            }
            // One identical stats sample per arm records active packing. It is
            // included in work time; no per-command diagnostic hook is added.
            let active = store.stats()?;
            let mut finished = false;
            for _ in 0..u64::from(count) * (steps * (u64::from(branches) + 4) + 16) {
                let run = actor.update(&mut store, |app| app.$field().run_one(&flow, 0))?;
                commands += 1;
                match run {
                    Run::Idle => {
                        finished = true;
                        break;
                    }
                    Run::Progress => {}
                    _ => panic!("screen graph must remain synchronous"),
                }
            }
            assert!(finished, "screen command bound");
            let work_ns = started.elapsed().as_nanos();
            let retained = store.stats()?;
            actor.read(&store, |app| {
                assert_eq!(
                    app.runtime().stats()?,
                    Stats {
                        pending: 0,
                        logical_calls: 0,
                        physical_calls: 0
                    }
                );
                for id in 0..u64::from(count) {
                    let saved = app.$field().snapshot(id)?.expect("retained result");
                    assert_eq!(saved.input, input);
                    assert_eq!(saved.status, Status::Succeeded(expected.clone()));
                }
                Ok(())
            })?;
            let cleanup = Instant::now();
            let mut due = 0u64;
            for _ in 0..u64::from(count) + 8 {
                if !actor.update(&mut store, |app| app.$field().run_due(1))? {
                    break;
                }
                due += 1;
            }
            assert_eq!(due, u64::from(count));
            let mut reclaim = 0;
            let mut pending = true;
            for _ in 0..64 {
                let progress = actor.reclaim(&mut store, 8192)?;
                reclaim += progress.work_units;
                pending = progress.pending;
                if !pending {
                    break;
                }
            }
            assert!(!pending, "bounded cleanup drained");
            let cleanup_ns = cleanup.elapsed().as_nanos();
            let final_stats = store.stats()?;
            assert_eq!(final_stats.retired_resources, 0);
            assert_eq!(
                final_stats.live_resources, initial.live_resources,
                "no detached payload leak"
            );
            println!(
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                stringify!($field),
                if local { "local" } else { "control" },
                trial,
                count,
                steps,
                std::mem::size_of::<<$data as Native>::Slot>(),
                work_ns,
                commands,
                cleanup_ns,
                due,
                reclaim,
                initial.live_resources,
                retained.live_resources,
                retained.retired_resources,
                retained.allocated_blocks,
                retained.allocated_bytes,
                retained.private_slots,
                retained.private_slot_bytes,
                retained.pool_reserved_bytes,
                retained.physical_bytes,
                retained.logical_bytes,
                final_stats.allocated_bytes,
                final_stats.physical_bytes,
                branches,
                active.live_resources,
                active.allocated_blocks,
                active.allocated_bytes,
                active.private_slots,
                active.pool_reserved_bytes
            );
            Ok(())
        }
    };
}
case!(tiny, tiny, u64);
case!(medium, medium, Medium);
case!(fallback, fallback, [u64; 128]);

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let count = args.first().map_or(Ok(64), |value| value.parse()).unwrap();
    let steps = args.get(1).map_or(Ok(3), |value| value.parse()).unwrap();
    let trials = args.get(2).map_or(Ok(1), |value| value.parse()).unwrap();
    let branches = args.get(3).map_or(Ok(12), |value| value.parse()).unwrap();
    assert!(count > 0 && steps > 0 && trials > 0 && branches > 0 && branches < 32);
    println!(
        "case,mode,trial,executions,steps,slot_bytes,work_ns,commands,cleanup_ns,due,reclaim_work,initial_resources,retained_resources,retired_resources,allocated_blocks,allocated_bytes,private_slots,private_slot_bytes,pool_reserved_bytes,physical_bytes,logical_bytes,final_allocated_bytes,final_physical_bytes,branches,active_resources,active_blocks,active_allocated_bytes,active_private_slots,active_pool_reserved_bytes"
    );
    for trial in 0..trials {
        medium(trial, count, steps, branches, false)?;
    }
    Ok(())
}
