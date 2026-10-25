//! Matched native-only immutable payload screen; no IC throughput claim.
use cdk_rsx_store::{
    Bindings, HybridMemory, MemoryContract, Native, Persistent, Result, Store, VecMemory,
    binding::Actor,
    codec::{BoundedBytes, BoundedString},
    module::{Module, initialize_actor},
};
use cdk_rsx_takt::{memory::v1 as Mem, runtime::Stats, *};
use std::{
    cell::RefCell,
    rc::Rc,
    task::{Context as PollContext, Poll, Waker},
    time::Instant,
};

#[derive(Clone, Debug, PartialEq, Eq, Persistent, Native)]
struct Payload {
    remaining: u64,
    words: [u64; 16],
    body: BoundedBytes<4096>,
    text: BoundedString<4096>,
}
impl Payload {
    fn decrement(&self) -> Self {
        let mut out = self.clone();
        out.remaining -= 1;
        out
    }
}
struct Flow {
    handler: bool,
}
impl Definition for Flow {
    type Data = Payload;
    type Error = u32;
    const ID: &'static str = "research.immutable-origin";
    const VERSION: u32 = 1;
    const START: u32 = 0;
    fn kind(&self, _: u32) -> NodeKind {
        if self.handler {
            NodeKind::Remote
        } else {
            NodeKind::Local
        }
    }
    fn step(&self, _: u32, input: &Payload, _: &Context) -> Step<Payload, u32> {
        if input.remaining == 0 {
            Step::Succeed(input.clone())
        } else if self.handler {
            Step::Handler { next: Some(0) }
        } else {
            Step::Local {
                reply: Known::Ok(input.decrement()),
                next: Some(0),
            }
        }
    }
    fn handler(
        &self,
        _: u32,
        input: Payload,
        _: Context,
        sink: ReplySink<Payload, u32>,
    ) -> Option<HandlerFuture> {
        Some(Box::pin(async move {
            let mut first = true;
            std::future::poll_fn(|_| {
                if first {
                    first = false;
                    Poll::Pending
                } else {
                    Poll::Ready(())
                }
            })
            .await;
            sink(Reply::Ok(input.decrement()));
        }))
    }
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Root {
        pub runtime: Mem::runtime::MemoryHandle,
        pub flow: Mem::MemoryHandle<Payload, u32>,
    }
    cdk_rsx_store::actor_memory!(Root);
}
#[derive(Bindings)]
struct App {
    runtime: Rc<Runtime>,
    flow: Engine<Payload, u32>,
}
type Backend = HybridMemory<VecMemory, VecMemory>;
fn setup(count: u32) -> Result<(Store<Backend>, Actor<v1::Root, App>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = initialize_actor(&mut store, |tx| {
        Ok(v1::Root {
            runtime: Mem::runtime::new(tx, Default::default())?,
            flow: Mem::new(
                tx,
                Settings {
                    max_results: count,
                    result_retention_nanos: 1,
                    ..Default::default()
                },
            )?,
        })
    })?;
    let actor = Actor::bind(&store, root, |_: Module<v1::Root>, saved| {
        let runtime = Rc::new(Runtime::new(
            saved.runtime,
            cdk_rsx_reactor::scheduler::Scheduler::new(Default::default())?,
        ));
        Ok(App {
            flow: Engine::bind(saved.flow, runtime.clone()),
            runtime,
        })
    })?;
    Ok((store, actor))
}
fn case(count: u32, steps: u64, len: usize, text: bool, handler: bool) -> Result<()> {
    let (mut store, actor) = setup(count)?;
    let initial = store.stats()?;
    let input = Payload {
        remaining: steps,
        words: [0x5a; 16],
        body: BoundedBytes::new(vec![0x7b; if text { 0 } else { len }])?,
        text: BoundedString::new("x".repeat(if text { len } else { 0 }))?,
    };
    let mut expected = input.clone();
    expected.remaining = 0;
    let definition = Flow { handler };
    let started = Instant::now();
    let mut commands = 0;
    let mut handler_polls = 0;
    for id in 0..u64::from(count) {
        assert_eq!(
            actor
                .update(&mut store, |app| app.flow().send(
                    &definition,
                    input.clone(),
                    0,
                    0
                ))?
                .unwrap(),
            id
        );
        commands += 1;
        let mut finished = false;
        for _ in 0..3 * steps + 8 {
            let reply = Rc::new(RefCell::new(None));
            let sink = reply.clone();
            let (run, future) = actor.update(&mut store, |app| {
                let run = app.flow().run_one(&definition, 0)?;
                let future = match &run {
                    Run::Handler(ticket) => Some(app.flow().prepare_handler(
                        &definition,
                        ticket,
                        Rc::new(move |result| {
                            assert!(sink.borrow().is_none());
                            *sink.borrow_mut() = Some(result);
                        }),
                    )?),
                    _ => None,
                };
                Ok((run, future))
            })?;
            commands += 1;
            match run {
                Run::Idle => {
                    finished = true;
                    break;
                }
                Run::Progress => {}
                Run::Handler(ticket) => {
                    let mut future = future.unwrap();
                    let mut cx = PollContext::from_waker(Waker::noop());
                    assert!(future.as_mut().poll(&mut cx).is_pending());
                    // The owned input survives outside the Store scope and
                    // across an actual Pending future poll without any lease.
                    assert!(future.as_mut().poll(&mut cx).is_ready());
                    handler_polls += 2;
                    let reply = reply.borrow_mut().take().expect("handler reply");
                    actor.update(&mut store, |app| {
                        assert!(app.flow().handler_reply(&ticket, reply, 0)?);
                        assert!(app.flow().handler_exit(&ticket)?);
                        Ok(())
                    })?;
                    commands += 1;
                }
                _ => panic!("no transport in native payload fixture"),
            }
        }
        assert!(finished);
    }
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
            let saved = app.flow().snapshot(id)?.unwrap();
            assert_eq!(saved.input, input);
            assert_eq!(saved.status, Status::Succeeded(expected.clone()));
        }
        Ok(())
    })?;
    let cleanup = Instant::now();
    let mut due = 0;
    for _ in 0..count + 8 {
        if !actor.update(&mut store, |app| app.flow().run_due(1))? {
            break;
        }
        due += 1;
    }
    assert_eq!(due, count);
    let mut reclaim = 0;
    let mut pending = true;
    for _ in 0..1024 {
        let progress = actor.reclaim(&mut store, 1024)?;
        reclaim += progress.work_units;
        pending = progress.pending;
        if !pending {
            break;
        }
    }
    assert!(!pending);
    let cleanup_ns = cleanup.elapsed().as_nanos();
    let final_stats = store.stats()?;
    assert_eq!(final_stats.retired_resources, 0);
    assert_eq!(final_stats.live_resources, initial.live_resources);
    actor.read(&store, |app| {
        assert!(app.flow().snapshot(0)?.is_none());
        Ok(())
    })?;
    println!(
        "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        if text { "text" } else { "bytes" },
        if handler { "handler" } else { "local" },
        len,
        count,
        steps,
        size_of::<Payload>(),
        size_of::<<Payload as Native>::Slot>(),
        size_of::<Store<Backend>>(),
        work_ns,
        cleanup_ns,
        commands,
        handler_polls,
        due,
        reclaim,
        initial.live_resources,
        retained.live_resources,
        retained.retired_resources,
        retained.allocated_blocks,
        retained.allocated_bytes,
        final_stats.allocated_bytes,
        final_stats.live_resources
    );
    Ok(())
}
fn main() -> Result<()> {
    let count = std::env::args().nth(1).map_or(32, |v| v.parse().unwrap());
    let steps = std::env::args().nth(2).map_or(8, |v| v.parse().unwrap());
    println!(
        "kind,mode,len,executions,steps,owned_bytes,slot_bytes,store_bytes,work_ns,cleanup_ns,commands,handler_polls,due,reclaim_work,initial_resources,retained_resources,retired_resources,allocated_blocks,allocated_bytes,final_allocated_bytes,final_resources"
    );
    for len in [0, 16, 96, 250, 4096] {
        for text in [false, true] {
            for handler in [false, true] {
                case(count, steps, len, text, handler)?;
            }
        }
    }
    Ok(())
}
