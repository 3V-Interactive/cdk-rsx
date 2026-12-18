//! Actual executor scheduling against an exact simulation of its queues.
//!
//! Fixed operations (op,a,b,c), op modulo8: 0 update context; 1 query context; 2 wake a
//! task, optionally marking it ready or waking twice; 3 callback through one retained
//! method handle; 4 trap recovery through one handle; 5 cancel a live or stale task
//! outside any context; 6 idle check and shutdown attempt; 7 empty query context.
//! Contexts spawn tasks from b, extend handles from c, and may cancel inside. Each
//! context checks exact poll order, poll counts, destructor counts and the query and
//! recovery state seen by each destructor. Tasks may spawn a child during their first
//! poll. Bits 5 and 6 of c each request one wake during that poll. Bit 7 cancels
//! the polling task after those wakes. A protected task dies with its method.
//! A migratory task needs an update.
//! Handles are only dropped inside their own method's context, as the SDK does.
//! Task handles and wakers do not outlive a successful shutdown, whose contract is to
//! run after runtime roots are dropped: it restarts the task table, so slot versions
//! repeat and an older handle could name a newer task.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_executor::{
    MethodHandle, TaskHandle, cancel_all_tasks_attached_to_current_method, cancel_task,
    extend_current_method_context, in_callback_executor_context_for, in_tracking_executor_context,
    in_tracking_query_executor_context, in_trap_recovery_context_for, is_idle, is_query_context,
    is_recovering_from_trap, shutdown, spawn_migratory, spawn_protected,
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    future::Future,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
};

#[derive(Clone, Default)]
struct Shared {
    log: Rc<RefCell<Vec<usize>>>,
    spawned: Rc<Cell<u32>>,
    polled: Rc<Cell<u32>>,
    dropped: Rc<Cell<u32>>,
}
#[derive(Clone, Copy, PartialEq)]
enum Child {
    None,
    Protected,
    Migratory,
}
#[derive(Clone)]
struct Signal {
    id: usize,
    ready: Rc<Cell<bool>>,
    waker: Rc<RefCell<Option<Waker>>>,
    polls: Rc<Cell<u32>>,
    drops: Rc<RefCell<Vec<(bool, bool)>>>,
    child: Child,
    first_poll: u8,
    query: bool,
    shared: Shared,
}
struct Wait(Signal);
struct Leaf(Shared);
impl Future for Leaf {
    type Output = ();
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        assert!(TaskHandle::current().is_some());
        self.0.polled.set(self.0.polled.get() + 1);
        Poll::Ready(())
    }
}
impl Drop for Leaf {
    fn drop(&mut self) {
        self.0.dropped.set(self.0.dropped.get() + 1);
    }
}
impl Future for Wait {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let signal = &self.0;
        assert!(TaskHandle::current().is_some(), "poll outside a current task");
        assert_eq!(is_query_context(), signal.query, "wrong task context");
        assert!(!is_recovering_from_trap(), "task polled during recovery");
        signal.shared.log.borrow_mut().push(signal.id);
        signal.polls.set(signal.polls.get() + 1);
        *signal.waker.borrow_mut() = Some(cx.waker().clone());
        if signal.polls.get() == 1 && signal.child != Child::None {
            signal.shared.spawned.set(signal.shared.spawned.get() + 1);
            let leaf = Leaf(signal.shared.clone());
            let _ = match signal.child {
                Child::Protected => spawn_protected(leaf),
                _ => spawn_migratory(leaf),
            };
        }
        if signal.polls.get() == 1 {
            if signal.first_poll & 32 != 0 {
                cx.waker().wake_by_ref();
            }
            if signal.first_poll & 64 != 0 {
                cx.waker().clone().wake();
            }
            if signal.first_poll & 128 != 0 {
                cancel_task(&TaskHandle::current().unwrap());
            }
        }
        if signal.ready.get() { Poll::Ready(()) } else { Poll::Pending }
    }
}
impl Drop for Wait {
    fn drop(&mut self) {
        self.0.drops.borrow_mut().push((is_query_context(), is_recovering_from_trap()));
    }
}
#[derive(Clone, Copy)]
enum Bind {
    Method(usize),
    Migratory,
}
struct Modeled {
    signal: Signal,
    bind: Bind,
    handle: TaskHandle,
    alive: bool,
    polls: u32,
    drops: Vec<(bool, bool)>,
}
#[derive(Default)]
struct Method {
    query: bool,
    alive: bool,
    handles: Vec<MethodHandle>,
    wakeups: VecDeque<usize>,
    tasks: Vec<usize>,
}
#[derive(Default)]
struct Sim {
    tasks: Vec<Modeled>,
    methods: Vec<Method>,
    migratory: VecDeque<usize>,
    expected_log: Vec<usize>,
    shared: Shared,
    // Tasks before this index belong to an executor that has been shut down.
    epoch_start: usize,
}
impl Sim {
    fn select_task(&self, selector: u8) -> Option<usize> {
        let count = self.tasks.len() - self.epoch_start;
        (count != 0).then(|| self.epoch_start + selector as usize % count)
    }
    /// Spawn inside a context whose current method is `m`.
    fn spawn(&mut self, m: usize, migratory: bool, ready: bool, child: bool, first_poll: u8) {
        let id = self.tasks.len();
        let child = match (child, migratory) {
            (false, _) => Child::None,
            (true, true) => Child::Migratory,
            // A query context admits only protected children.
            (true, false) => Child::Protected,
        };
        let signal = Signal {
            id,
            ready: Rc::new(Cell::new(ready)),
            waker: Rc::default(),
            polls: Rc::default(),
            drops: Rc::default(),
            child,
            first_poll,
            query: self.methods[m].query,
            shared: self.shared.clone(),
        };
        let handle = if migratory {
            spawn_migratory(Wait(signal.clone()))
        } else {
            spawn_protected(Wait(signal.clone()))
        };
        if migratory {
            self.migratory.push_back(id);
        } else {
            self.methods[m].tasks.push(id);
            self.methods[m].wakeups.push_back(id);
        }
        let bind = if migratory { Bind::Migratory } else { Bind::Method(m) };
        self.tasks.push(Modeled { signal, bind, handle, alive: true, polls: 0, drops: Vec::new() });
    }
    fn cancel_method(&mut self, m: usize, recovering: bool) {
        let query = self.methods[m].query;
        for t in std::mem::take(&mut self.methods[m].tasks) {
            if self.tasks[t].alive {
                self.tasks[t].alive = false;
                self.tasks[t].drops.push((query, recovering));
            }
        }
    }
    /// Spawn, extend and cancel as the input selects, inside method `m`'s closure.
    fn actions(&mut self, m: usize, b: u8, c: u8) {
        let query = self.methods[m].query;
        for i in 0..(b & 3) {
            let migratory = !query && b & (4 << i) != 0;
            self.spawn(m, migratory, b & 64 != 0, b & 128 != 0, c);
        }
        for _ in 0..(c & 3) {
            self.methods[m].handles.push(extend_current_method_context());
        }
        if c & 4 != 0 {
            drop(self.methods[m].handles.pop());
        }
        if c & 8 != 0 {
            cancel_all_tasks_attached_to_current_method();
            self.cancel_method(m, false);
        }
    }
    /// The poll loop that follows a context closure, then method retirement.
    fn finish(&mut self, m: usize, polled: bool) {
        if polled {
            let update = !self.methods[m].query;
            loop {
                let next = self.methods[m].wakeups.pop_front().or_else(|| {
                    if update { self.migratory.pop_front() } else { None }
                });
                let Some(t) = next else { break };
                if !self.tasks[t].alive {
                    continue;
                }
                self.expected_log.push(t);
                self.tasks[t].polls += 1;
                let first = self.tasks[t].polls == 1;
                let flags = self.tasks[t].signal.first_poll;
                if self.tasks[t].signal.ready.get() || first && flags & 128 != 0 {
                    self.tasks[t].alive = false;
                    self.tasks[t].drops.push((!update, false));
                } else if first {
                    for _ in 0..(flags & 0x60).count_ones() {
                        match self.tasks[t].bind {
                            Bind::Method(owner) => self.methods[owner].wakeups.push_back(t),
                            Bind::Migratory => self.migratory.push_back(t),
                        }
                    }
                }
            }
        }
        if self.methods[m].handles.is_empty() {
            self.cancel_method(m, false);
            self.methods[m].alive = false;
        }
    }
    fn idle(&self) -> bool {
        self.methods.iter().all(|m| !m.alive) && self.tasks.iter().all(|t| !t.alive)
    }
    fn verify(&self) {
        assert_eq!(*self.shared.log.borrow(), self.expected_log, "poll order");
        for (id, task) in self.tasks.iter().enumerate() {
            assert_eq!(task.signal.polls.get(), task.polls, "task {id} polls");
            assert_eq!(*task.signal.drops.borrow(), task.drops, "task {id} destructors");
        }
        let spawned = self.shared.spawned.get();
        assert_eq!(self.shared.polled.get(), spawned, "child polls");
        assert_eq!(self.shared.dropped.get(), spawned, "child destructors");
        assert_eq!(is_idle(), self.idle(), "idle state");
    }
    fn begin(&mut self, query: bool) -> usize {
        self.methods.push(Method { query, alive: true, ..Method::default() });
        self.methods.len() - 1
    }
    /// A live method holding a retained handle, selected by the input.
    fn with_handle(&self, selector: u8) -> Option<usize> {
        let live: Vec<usize> = (0..self.methods.len())
            .filter(|m| self.methods[*m].alive && !self.methods[*m].handles.is_empty())
            .collect();
        (!live.is_empty()).then(|| live[selector as usize % live.len()])
    }
}
pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let mut sim = Sim::default();
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let (a, b, c) = (input.byte(), input.byte(), input.byte());
        match op % 8 {
            0 => {
                let m = sim.begin(false);
                in_tracking_executor_context(|| {
                    assert!(!is_query_context());
                    sim.actions(m, b, c);
                    // Cancelling inside a context may name a live or finished task.
                    if let Some(t) = sim.select_task(a).filter(|_| c & 16 != 0) {
                        cancel_task(&sim.tasks[t].handle);
                        if sim.tasks[t].alive {
                            sim.tasks[t].alive = false;
                            sim.tasks[t].drops.push((false, false));
                        }
                    }
                });
                sim.finish(m, true);
            }
            1 | 7 => {
                let m = sim.begin(true);
                in_tracking_query_executor_context(|| {
                    assert!(is_query_context());
                    if op % 8 == 1 {
                        sim.actions(m, b, c);
                    }
                });
                sim.finish(m, true);
            }
            2 => {
                if let Some(t) = sim.select_task(a) {
                    if c & 1 != 0 {
                        sim.tasks[t].signal.ready.set(true);
                    }
                    let waker = sim.tasks[t].signal.waker.borrow().clone();
                    if let Some(waker) = waker {
                        for _ in 0..1 + (c >> 1 & 1) {
                            waker.wake_by_ref();
                            if sim.tasks[t].alive {
                                match sim.tasks[t].bind {
                                    Bind::Method(m) => sim.methods[m].wakeups.push_back(t),
                                    Bind::Migratory => sim.migratory.push_back(t),
                                }
                            }
                        }
                    }
                }
            }
            3 => {
                if let Some(m) = sim.with_handle(a) {
                    let handle = sim.methods[m].handles.pop().unwrap();
                    let query = sim.methods[m].query;
                    in_callback_executor_context_for(handle, || {
                        assert_eq!(is_query_context(), query);
                        sim.actions(m, b, c);
                    });
                    sim.finish(m, true);
                }
            }
            4 => {
                if let Some(m) = sim.with_handle(a) {
                    let handle = sim.methods[m].handles.pop().unwrap();
                    let query = sim.methods[m].query;
                    in_trap_recovery_context_for(handle, || {
                        assert!(is_recovering_from_trap());
                        assert_eq!(is_query_context(), query);
                        if c & 1 != 0 {
                            cancel_all_tasks_attached_to_current_method();
                            sim.cancel_method(m, true);
                        }
                    });
                    assert!(!is_recovering_from_trap());
                    sim.finish(m, false);
                }
            }
            5 => {
                if let Some(t) = sim.select_task(a) {
                    cancel_task(&sim.tasks[t].handle);
                    if sim.tasks[t].alive {
                        sim.tasks[t].alive = false;
                        sim.tasks[t].drops.push((false, false));
                    }
                }
            }
            _ => {
                assert_eq!(shutdown().is_ok(), sim.idle(), "shutdown refusal");
                if sim.idle() {
                    sim.migratory.clear();
                    sim.epoch_start = sim.tasks.len();
                }
            }
        }
        assert!(!is_query_context(), "query state leaked out of its context");
        sim.verify();
    }
    // Callbacks retire every method; an update context then completes migratory tasks.
    while let Some(m) = sim.with_handle(0) {
        let handle = sim.methods[m].handles.pop().unwrap();
        in_callback_executor_context_for(handle, || {});
        sim.finish(m, true);
    }
    for t in 0..sim.tasks.len() {
        if sim.tasks[t].alive {
            sim.tasks[t].signal.ready.set(true);
            sim.tasks[t].signal.waker.borrow().as_ref().expect("migratory task polled").wake_by_ref();
            sim.migratory.push_back(t);
        }
    }
    let m = sim.begin(false);
    in_tracking_executor_context(|| {});
    sim.finish(m, true);
    sim.verify();
    assert!(sim.idle());
    shutdown().expect("drained executor shuts down");
}
