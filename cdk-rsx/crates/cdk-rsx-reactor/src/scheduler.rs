//! Coalesced readiness, deadline indexing, fair batches and shared callback permits.
//! The host supplies message time and its whole-message instruction counter.
use crate::{Error, Result};
use crate::{
    SchedulerSettings,
    wire::{Priority, WorkPriority},
};
use cdk_rsx_store::{ReadScope, Scope};
use std::{
    cell::RefCell,
    collections::{BTreeSet, VecDeque},
    marker::PhantomData,
    rc::{Rc, Weak},
};
pub const MAX_BATCH_STEPS: usize = 32;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DriverId {
    serial: u64,
    slot: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readiness<P = Priority> {
    pub priority: Option<P>,
    pub deadline: Option<u64>,
    pub backlog: u64,
}
impl<P> Default for Readiness<P> {
    fn default() -> Self {
        Self {
            priority: None,
            deadline: None,
            backlog: 0,
        }
    }
}
impl From<Readiness<WorkPriority>> for Readiness {
    fn from(state: Readiness<WorkPriority>) -> Self {
        Self {
            priority: state.priority.map(Into::into),
            deadline: state.deadline,
            backlog: state.backlog,
        }
    }
}
/// Authoritative readiness after one command. A physical launch ends the
/// driver's batch so equal-priority drivers can compete for the next permit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step<P = Priority> {
    pub readiness: Readiness<P>,
    pub launched: bool,
}
impl<P> Step<P> {
    pub fn done(readiness: Readiness<P>) -> Self {
        Self {
            readiness,
            launched: false,
        }
    }
    pub fn launched(readiness: Readiness<P>) -> Self {
        Self {
            readiness,
            launched: true,
        }
    }
}
impl From<Step<WorkPriority>> for Step {
    fn from(step: Step<WorkPriority>) -> Self {
        Self {
            readiness: step.readiness.into(),
            launched: step.launched,
        }
    }
}
/// A driver whose type excludes Control work.
pub trait WorkDriver {
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness<WorkPriority>;
    fn step(
        &self,
        scope: &Scope<'_>,
        priority: WorkPriority,
        now: u64,
    ) -> Result<Step<WorkPriority>>;
    fn owner(&self) -> bool {
        true
    }
}
struct Work(Rc<dyn WorkDriver>);
impl Driver for Work {
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness {
        self.0.readiness(scope, now).into()
    }
    fn step(&self, scope: &Scope<'_>, priority: Priority, now: u64) -> Result<Step> {
        let priority = match priority {
            Priority::Interactive => WorkPriority::Interactive,
            Priority::Maintenance => WorkPriority::Maintenance,
            Priority::Control => unreachable!("work driver cannot publish Control readiness"),
        };
        self.0.step(scope, priority, now).map(Into::into)
    }
    fn owner(&self) -> bool {
        self.0.owner()
    }
}
/// All methods run synchronously. `step` may launch owned asynchronous transport,
/// but must report that launch and never await while holding the scheduling turn.
/// A launch retains its permit until physical exit.
pub trait Driver {
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness;
    fn step(&self, scope: &Scope<'_>, priority: Priority, now: u64) -> Result<Step>;
    fn owner(&self) -> bool {
        true
    }
}
struct Entry {
    driver: Rc<dyn Driver>,
    state: Readiness,
    generation: u64,
    queued: Option<Priority>,
    dirty: bool,
    dirty_queued: bool,
    ceiling: Priority,
}
struct DriverSlot {
    serial: u64,
    entry: Option<Entry>,
}
/// Driver bindings are transient and densely allocated. The monotonic serial
/// preserves registration order and rejects every lease/ticket from a retired
/// binding even when its physical slot is reused. Storage follows the peak
/// number of concurrent bindings, rather than all registrations over time.
#[derive(Default)]
struct Drivers {
    slots: Vec<DriverSlot>,
    free: Vec<usize>,
    len: usize,
}
impl Drivers {
    fn insert(&mut self, serial: u64, entry: Entry) -> DriverId {
        let slot = match self.free.pop() {
            Some(slot) => {
                self.slots[slot] = DriverSlot {
                    serial,
                    entry: Some(entry),
                };
                slot
            }
            None => {
                let slot = self.slots.len();
                self.slots.push(DriverSlot {
                    serial,
                    entry: Some(entry),
                });
                slot
            }
        };
        self.len += 1;
        DriverId { serial, slot }
    }
    fn get(&self, id: &DriverId) -> Option<&Entry> {
        let slot = self.slots.get(id.slot)?;
        (slot.serial == id.serial).then_some(())?;
        slot.entry.as_ref()
    }
    fn get_mut(&mut self, id: &DriverId) -> Option<&mut Entry> {
        let slot = self.slots.get_mut(id.slot)?;
        (slot.serial == id.serial).then_some(())?;
        slot.entry.as_mut()
    }
    fn remove(&mut self, id: &DriverId) -> Option<Entry> {
        let slot = self.slots.get_mut(id.slot)?;
        if slot.serial != id.serial {
            return None;
        }
        let entry = slot.entry.take()?;
        self.free.push(id.slot);
        self.len -= 1;
        Some(entry)
    }
    fn contains_key(&self, id: &DriverId) -> bool {
        self.get(id).is_some()
    }
    fn len(&self) -> usize {
        self.len
    }
    fn values(&self) -> impl Iterator<Item = &Entry> {
        self.slots.iter().filter_map(|slot| slot.entry.as_ref())
    }
}
#[derive(Clone, Copy)]
struct Ticket {
    driver: DriverId,
    generation: u64,
}
struct Core {
    wake: Option<Rc<dyn Fn()>>,
    settings: SchedulerSettings,
    entries: Drivers,
    next_id: u64,
    queues: [VecDeque<Ticket>; 3],
    dirty: VecDeque<DriverId>,
    dirty_counts: [usize; 3],
    deadlines: [BTreeSet<(u64, DriverId)>; 3],
    capacity: BTreeSet<DriverId>,
    capacity_dirty: bool,
    callback_units: u32,
    permits: u32,
    pumping: bool,
    current_turn: Option<(u64, bool)>,
    next_turn: u64,
    turns: u64,
    steps: u64,
    yields: u64,
}
#[derive(Clone)]
pub struct Scheduler(Rc<RefCell<Core>>);
#[derive(Clone)]
pub struct Lease<P = Priority> {
    core: Weak<RefCell<Core>>,
    id: DriverId,
    priority: PhantomData<P>,
}
pub struct Permit {
    core: Weak<RefCell<Core>>,
    weight: u32,
    held: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub drivers: usize,
    pub ready: u64,
    pub callback_units: u32,
    pub permits: u32,
    pub turns: u64,
    pub steps: u64,
    pub instruction_yields: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WakePlan {
    pub immediate: bool,
    pub deadline: Option<u64>,
}
impl Core {
    fn flush_capacity(&mut self) {
        if std::mem::take(&mut self.capacity_dirty) {
            let ids: Vec<_> = self.capacity.iter().copied().collect();
            for id in ids {
                self.mark(id);
            }
        }
    }
    fn mark(&mut self, id: DriverId) {
        if let Some(e) = self.entries.get_mut(&id) {
            if !e.dirty {
                e.dirty = true;
                self.dirty_counts[e.ceiling.rank()] += 1;
            }
            if !e.dirty_queued {
                e.dirty_queued = true;
                self.dirty.push_back(id);
            }
        }
    }
    fn publish(&mut self, id: DriverId, mut state: Readiness, now: u64) {
        // The published state already observes the current permit count. Mark
        // other subscribers first, so this authoritative result stays clean.
        self.flush_capacity();
        state.deadline = state.deadline.filter(|at| *at > now);
        let Some(e) = self.entries.get_mut(&id) else {
            return;
        };
        if let Some(at) = e.state.deadline {
            self.deadlines[e.ceiling.rank()].remove(&(at, id));
        }
        if let Some(at) = state.deadline {
            self.deadlines[e.ceiling.rank()].insert((at, id));
        }
        e.state = state;
        if e.dirty {
            self.dirty_counts[e.ceiling.rank()] -= 1;
            e.dirty = false;
        }
        if e.queued != state.priority {
            e.generation += 1;
            e.queued = state.priority;
            if let Some(p) = state.priority {
                self.queues[p.rank()].push_back(Ticket {
                    driver: id,
                    generation: e.generation,
                });
            }
        }
    }
    fn current(&self, t: Ticket, p: Priority) -> bool {
        self.entries
            .get(&t.driver)
            .is_some_and(|e| e.generation == t.generation && e.queued == Some(p))
    }
    fn highest(&mut self) -> Option<Priority> {
        for p in Priority::ALL {
            while let Some(t) = self.queues[p.rank()].front().copied() {
                if self.current(t, p) {
                    return Some(p);
                }
                self.queues[p.rank()].pop_front();
            }
        }
        None
    }
    fn remove(&mut self, id: DriverId) {
        if let Some(e) = self.entries.remove(&id) {
            if e.dirty {
                self.dirty_counts[e.ceiling.rank()] -= 1;
            }
            if let Some(at) = e.state.deadline {
                self.deadlines[e.ceiling.rank()].remove(&(at, id));
            }
            self.capacity.remove(&id);
        }
    }
    fn deadline(&self) -> Option<u64> {
        self.deadlines
            .iter()
            .filter_map(|queue| queue.first().map(|v| v.0))
            .min()
    }
    fn compact(&mut self) {
        for p in Priority::ALL {
            if self.queues[p.rank()].len() > 2 * self.entries.len() + 8 {
                let old = std::mem::take(&mut self.queues[p.rank()]);
                self.queues[p.rank()] = old.into_iter().filter(|t| self.current(*t, p)).collect();
            }
        }
    }
}
impl Scheduler {
    pub fn new(settings: SchedulerSettings) -> Result<Self> {
        if settings.instruction_budget == 0
            || settings.max_callbacks == 0
            || settings.reserved_control > settings.max_callbacks
        {
            return Err(Error::InvalidInput("invalid scheduler settings"));
        }
        Ok(Self(Rc::new(RefCell::new(Core {
            wake: None,
            settings,
            entries: Drivers::default(),
            next_id: 0,
            queues: std::array::from_fn(|_| VecDeque::new()),
            dirty: VecDeque::new(),
            dirty_counts: [0; 3],
            deadlines: std::array::from_fn(|_| BTreeSet::new()),
            capacity: BTreeSet::new(),
            capacity_dirty: false,
            callback_units: 0,
            permits: 0,
            pumping: false,
            current_turn: None,
            next_turn: 0,
            turns: 0,
            steps: 0,
            yields: 0,
        }))))
    }
    pub fn set_wake(&self, wake: Rc<dyn Fn()>) {
        self.0.borrow_mut().wake = Some(wake);
    }
    /// Stop wake production before detaching timers and service registrations.
    pub fn clear_wake(&self) {
        let wake = self.0.borrow_mut().wake.take();
        drop(wake);
    }
    /// Break driver/service cycles only after all physical permits have drained.
    /// Detach under the borrow, then run old-code destructors outside it.
    pub fn shutdown(&self) -> Result<()> {
        let detached = {
            let mut core = self.0.borrow_mut();
            if core.pumping
                || core.current_turn.is_some()
                || core.callback_units != 0
                || core.permits != 0
            {
                return Err(Error::InvalidInput(
                    "scheduler shutdown requires physical quiescence",
                ));
            }
            let detached = (
                core.wake.take(),
                std::mem::take(&mut core.entries),
                std::mem::take(&mut core.queues),
                std::mem::take(&mut core.dirty),
                std::mem::take(&mut core.deadlines),
                std::mem::take(&mut core.capacity),
            );
            core.dirty_counts = [0; 3];
            core.capacity_dirty = false;
            detached
        };
        drop(detached);
        Ok(())
    }
    pub fn register(&self, driver: Rc<dyn Driver>, capacity: bool) -> Lease {
        self.register_inner(driver, capacity, Priority::Control)
    }
    pub fn register_work(&self, driver: Rc<dyn WorkDriver>, capacity: bool) -> Lease<WorkPriority> {
        self.register_inner(Rc::new(Work(driver)), capacity, Priority::Interactive)
    }
    fn register_inner<P>(
        &self,
        driver: Rc<dyn Driver>,
        capacity: bool,
        ceiling: Priority,
    ) -> Lease<P> {
        let mut c = self.0.borrow_mut();
        let serial = c.next_id;
        c.next_id = serial
            .checked_add(1)
            .expect("scheduler driver identity exhausted");
        let id = c.entries.insert(
            serial,
            Entry {
                driver,
                state: Readiness::default(),
                generation: 0,
                queued: None,
                dirty: false,
                dirty_queued: false,
                ceiling,
            },
        );
        if capacity {
            c.capacity.insert(id);
        }
        c.mark(id);
        let wake = c.wake.clone();
        drop(c);
        if let Some(wake) = wake {
            wake();
        }
        Lease {
            core: Rc::downgrade(&self.0),
            id,
            priority: PhantomData,
        }
    }
    /// Reconcile published changes and due deadlines, never poll all drivers.
    /// Drivers inspect retained state through this same read-only actor frame.
    pub fn refresh(&self, scope: &ReadScope<'_>, now: u64) -> WakePlan {
        {
            let mut c = self.0.borrow_mut();
            c.flush_capacity();
            for rank in 0..3 {
                while let Some((at, id)) = c.deadlines[rank].first().copied() {
                    if at > now {
                        break;
                    }
                    c.deadlines[rank].remove(&(at, id));
                    c.mark(id);
                }
            }
        }
        loop {
            let pending = {
                let mut c = self.0.borrow_mut();
                let Some(id) = c.dirty.pop_front() else { break };
                c.entries.get_mut(&id).and_then(|e| {
                    e.dirty_queued = false;
                    e.dirty.then(|| (id, e.driver.clone()))
                })
            };
            let Some((id, d)) = pending else { continue };
            if !d.owner() {
                self.0.borrow_mut().remove(id);
                continue;
            }
            let state = d.readiness(scope, now);
            self.0.borrow_mut().publish(id, state, now);
        }
        let mut c = self.0.borrow_mut();
        c.compact();
        WakePlan {
            immediate: c.highest().is_some(),
            deadline: c.deadline(),
        }
    }
}

struct PumpGuard<'a>(&'a RefCell<Core>);
impl Drop for PumpGuard<'_> {
    fn drop(&mut self) {
        let mut c = self.0.borrow_mut();
        c.pumping = false;
        c.current_turn = None;
    }
}

struct SelectedDriverGuard<'a> {
    core: &'a RefCell<Core>,
    driver: Option<DriverId>,
}
impl Drop for SelectedDriverGuard<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.driver.take() {
            // Re-mark dirty so a failed or unwinding step never strands a popped driver.
            self.core.borrow_mut().mark(id);
        }
    }
}

impl Scheduler {
    pub fn run(
        &self,
        scope: &Scope<'_>,
        mut now: impl FnMut() -> u64,
        mut instructions: impl FnMut() -> u64,
    ) -> Result<WakePlan> {
        {
            let mut c = self.0.borrow_mut();
            if c.pumping {
                return Ok(WakePlan::default());
            }
            c.pumping = true;
            c.current_turn = Some((c.next_turn, false));
            c.next_turn += 1;
            c.turns += 1;
        }
        let _pump = PumpGuard(&self.0);
        loop {
            let at = now();
            crate::profile::measure(crate::profile::Phase::SchedulerReconcile, || {
                self.refresh(&scope.read_only(), at)
            });
            let selected = {
                let mut c = self.0.borrow_mut();
                let Some(p) = c.highest() else { break };
                if instructions() >= c.settings.instruction_budget {
                    c.yields += 1;
                    break;
                }
                let t = c.queues[p.rank()].pop_front().unwrap();
                let e = c.entries.get_mut(&t.driver).unwrap();
                e.queued = None;
                e.generation += 1;
                (t.driver, p, e.driver.clone())
            };
            let (id, p, driver) = selected;
            let mut selected_guard = SelectedDriverGuard {
                core: &self.0,
                driver: Some(id),
            };
            let mut state = Readiness {
                priority: Some(p),
                ..Readiness::default()
            };
            for _ in 0..MAX_BATCH_STEPS {
                if state.priority != Some(p)
                    || instructions() >= self.0.borrow().settings.instruction_budget
                {
                    break;
                }
                let step = driver.step(scope, p, now())?;
                state = step.readiness;
                self.0.borrow_mut().steps += 1;
                if step.launched || !self.0.borrow().entries.contains_key(&id) {
                    break;
                }
            }
            // Authoritative post-step state supersedes notifications made inside step.
            let at = now();
            selected_guard.driver = None;
            self.0.borrow_mut().publish(id, state, at);
        }
        Ok(crate::profile::measure(
            crate::profile::Phase::SchedulerReconcile,
            || self.refresh(&scope.read_only(), now()),
        ))
    }
    /// Run a local prefix without calling drivers.
    /// Only a driver capable of higher-priority work can defer the prefix.
    /// Typed work drivers cannot publish Control readiness, so their dirtiness
    /// needs no driver poll or runtime priority validation here.
    pub fn run_inline(
        &self,
        _scope: &Scope<'_>,
        priority: Priority,
        mut now: impl FnMut() -> u64,
        mut instructions: impl FnMut() -> u64,
        mut ready: impl FnMut() -> bool,
        mut step: impl FnMut() -> Result<()>,
    ) -> Result<WakePlan> {
        {
            let mut c = self.0.borrow_mut();
            if c.pumping {
                return Ok(WakePlan::default());
            }
            c.pumping = true;
            c.current_turn = Some((c.next_turn, true));
            c.next_turn += 1;
        }
        let _pump = PumpGuard(&self.0);
        let mut count = 0;
        while ready() {
            if count % MAX_BATCH_STEPS == 0 {
                let at = now();
                let mut c = self.0.borrow_mut();
                let uncertain = c.dirty_counts[..priority.rank()].iter().any(|n| *n != 0)
                    || (c.capacity_dirty
                        && c.capacity
                            .iter()
                            .any(|id| c.entries.get(id).is_some_and(|e| e.ceiling < priority)));
                let due = c.deadlines[..priority.rank()]
                    .iter()
                    .any(|queue| queue.first().is_some_and(|v| v.0 <= at));
                if uncertain || due || c.highest().is_some_and(|p| p < priority) {
                    break;
                }
            }
            if instructions() >= self.instruction_budget() {
                self.0.borrow_mut().yields += 1;
                break;
            }
            step()?;
            count += 1;
        }
        let mut c = self.0.borrow_mut();
        Ok(WakePlan {
            immediate: c.highest().is_some()
                || c.capacity_dirty
                || c.dirty_counts.iter().any(|n| *n != 0),
            deadline: c.deadline(),
        })
    }
    pub fn current_turn(&self) -> Option<(u64, bool)> {
        self.0.borrow().current_turn
    }
    pub fn instruction_budget(&self) -> u64 {
        self.0.borrow().settings.instruction_budget
    }
    pub(crate) fn dispatch_resumed(&self) {
        let mut core = self.0.borrow_mut();
        core.capacity_dirty = !core.capacity.is_empty();
    }
    pub fn can_acquire(&self, p: Priority, weight: u32) -> bool {
        if cdk_rsx::dispatch::is_paused() {
            return false;
        }
        let c = self.0.borrow();
        let limit = c.settings.max_callbacks
            - if p == Priority::Control {
                0
            } else {
                c.settings.reserved_control
            };
        weight > 0
            && c.callback_units
                .checked_add(weight)
                .is_some_and(|n| n <= limit)
    }
    pub fn acquire(&self, p: Priority, weight: u32) -> Option<Permit> {
        if !self.can_acquire(p, weight) {
            return None;
        }
        let mut c = self.0.borrow_mut();
        c.callback_units += weight;
        c.permits += 1;
        c.capacity_dirty = !c.capacity.is_empty();
        Some(Permit {
            core: Rc::downgrade(&self.0),
            weight,
            held: true,
        })
    }
    pub fn settings(&self) -> SchedulerSettings {
        self.0.borrow().settings
    }
    pub fn stats(&self) -> Stats {
        let c = self.0.borrow();
        Stats {
            drivers: c.entries.len(),
            ready: c
                .entries
                .values()
                .filter(|e| e.queued.is_some())
                .map(|e| e.state.backlog)
                .fold(0u64, u64::saturating_add),
            callback_units: c.callback_units,
            permits: c.permits,
            turns: c.turns,
            steps: c.steps,
            instruction_yields: c.yields,
        }
    }
}
impl<P> Lease<P> {
    fn publish_inner(&self, state: Readiness, now: u64) {
        if let Some(core) = self.core.upgrade() {
            let wake = {
                let mut c = core.borrow_mut();
                c.publish(self.id, state, now);
                c.wake.clone()
            };
            if let Some(wake) = wake {
                wake();
            }
        }
    }
    pub fn changed(&self) {
        if let Some(c) = self.core.upgrade() {
            let wake = {
                let mut c = c.borrow_mut();
                c.mark(self.id);
                c.wake.clone()
            };
            if let Some(wake) = wake {
                wake();
            }
        }
    }
    pub fn remove(&self) {
        if let Some(c) = self.core.upgrade() {
            let wake = {
                let mut c = c.borrow_mut();
                c.remove(self.id);
                c.wake.clone()
            };
            if let Some(wake) = wake {
                wake();
            }
        }
    }
    pub fn id(&self) -> DriverId {
        self.id
    }
}
impl Lease {
    /// Publish known readiness without polling a driver.
    pub fn publish(&self, state: Readiness, now: u64) {
        self.publish_inner(state, now);
    }
}
impl Lease<WorkPriority> {
    /// Publish work readiness; Control is excluded at compile time.
    pub fn publish(&self, state: Readiness<WorkPriority>, now: u64) {
        self.publish_inner(state.into(), now);
    }
}
impl Permit {
    pub fn release(&mut self) {
        if !self.held {
            return;
        }
        self.held = false;
        if let Some(core) = self.core.upgrade() {
            let wake = {
                let mut c = core.borrow_mut();
                c.callback_units -= self.weight;
                c.permits -= 1;
                c.capacity_dirty = !c.capacity.is_empty();
                c.wake.clone()
            };
            if let Some(wake) = wake {
                wake();
            }
        }
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        self.release();
    }
}

#[cfg(test)]
mod priority_tests {
    use super::*;
    use std::cell::Cell;
    struct UnpolledWork;
    impl WorkDriver for UnpolledWork {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness<WorkPriority> {
            panic!("inline must not open a driver scope")
        }
        fn step(&self, _: &Scope<'_>, _: WorkPriority, _: u64) -> Result<Step<WorkPriority>> {
            unreachable!()
        }
    }
    struct UnpolledControl;
    impl Driver for UnpolledControl {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
            panic!("inline must not open a driver scope")
        }
        fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
            unreachable!()
        }
    }
    fn inline(s: &Scheduler, now: u64) -> Result<u32> {
        let count = Cell::new(0);
        cdk_rsx_store::Store::default()
            .with(|scope| {
                Ok(s.run_inline(
                    scope,
                    Priority::Interactive,
                    || now,
                    || 0,
                    || count.get() < 100,
                    || {
                        count.set(count.get() + 1);
                        Ok(())
                    },
                ))
            })
            .expect("native actor scope")?;
        Ok(count.get())
    }
    fn refresh(s: &Scheduler, now: u64) -> WakePlan {
        cdk_rsx_store::Store::default()
            .read(|scope| Ok(s.refresh(scope, now)))
            .expect("native read scope")
    }
    #[test]
    fn reused_driver_slots_reject_retired_leases_and_ready_tickets() -> Result<()> {
        struct Once {
            polls: Rc<Cell<u32>>,
            steps: Rc<Cell<u32>>,
        }
        impl Driver for Once {
            fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
                self.polls.set(self.polls.get() + 1);
                Readiness {
                    priority: (self.steps.get() == 0).then_some(Priority::Maintenance),
                    deadline: None,
                    backlog: u64::from(self.steps.get() == 0),
                }
            }
            fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
                self.steps.set(self.steps.get() + 1);
                Ok(Step::done(Readiness::default()))
            }
        }
        let s = Scheduler::new(SchedulerSettings::default())?;
        let old = s.register(Rc::new(UnpolledControl), true);
        old.publish(
            Readiness {
                priority: Some(Priority::Control),
                deadline: Some(5),
                backlog: 1,
            },
            0,
        );
        old.remove();
        let polls = Rc::new(Cell::new(0));
        let steps = Rc::new(Cell::new(0));
        let current = s.register(
            Rc::new(Once {
                polls: polls.clone(),
                steps: steps.clone(),
            }),
            false,
        );
        assert_eq!(old.id.slot, current.id.slot);
        assert!(old.id < current.id);
        old.changed();
        old.publish(
            Readiness {
                priority: Some(Priority::Control),
                deadline: Some(1),
                backlog: 99,
            },
            0,
        );
        old.remove();
        assert_eq!(s.stats().drivers, 1);
        assert_eq!(s.0.borrow().dirty_counts, [1, 0, 0]);
        let plan = cdk_rsx_store::Store::default()
            .with(|scope| Ok(s.run(scope, || 10, || 0)))
            .expect("native actor scope")?;
        assert_eq!(plan, WakePlan::default());
        assert_eq!(polls.get(), 1);
        assert_eq!(steps.get(), 1);
        current.remove();
        for _ in 0..10_000 {
            s.register(Rc::new(UnpolledControl), false).remove();
        }
        assert_eq!(s.stats().drivers, 0);
        assert_eq!(s.0.borrow().entries.slots.len(), 1);
        assert_eq!(refresh(&s, 10), WakePlan::default());
        s.shutdown()?;
        let after_shutdown = s.register(Rc::new(UnpolledControl), false);
        current.remove();
        assert_eq!(s.stats().drivers, 1);
        assert!(current.id < after_shutdown.id);
        after_shutdown.remove();
        Ok(())
    }
    #[test]
    fn typed_work_dirtiness_and_due_deadline_do_not_block_same_priority() -> Result<()> {
        let s = Scheduler::new(SchedulerSettings::default())?;
        let work = s.register_work(Rc::new(UnpolledWork), false);
        assert_eq!(inline(&s, 0)?, 100);
        work.publish(
            Readiness {
                priority: None,
                deadline: Some(5),
                backlog: 0,
            },
            0,
        );
        assert_eq!(inline(&s, 5)?, 100);
        let control = s.register(Rc::new(UnpolledControl), false);
        assert_eq!(inline(&s, 5)?, 0);
        control.publish(
            Readiness {
                priority: None,
                deadline: Some(10),
                backlog: 0,
            },
            5,
        );
        assert_eq!(inline(&s, 9)?, 100);
        assert_eq!(inline(&s, 10)?, 0);
        control.remove();
        assert_eq!(inline(&s, 10)?, 100);
        Ok(())
    }
    #[test]
    fn publication_churn_keeps_one_dirty_ticket_and_balanced_counts() -> Result<()> {
        let s = Scheduler::new(SchedulerSettings::default())?;
        let work = s.register_work(Rc::new(UnpolledWork), false);
        for _ in 0..10_000 {
            work.publish(Readiness::default(), 0);
            work.changed();
        }
        assert_eq!(s.0.borrow().dirty.len(), 1);
        assert_eq!(s.0.borrow().dirty_counts, [0, 1, 0]);
        work.publish(Readiness::default(), 0);
        refresh(&s, 0);
        assert_eq!(s.0.borrow().dirty.len(), 0);
        work.changed();
        work.remove();
        assert_eq!(s.0.borrow().dirty_counts, [0; 3]);
        assert_eq!(refresh(&s, 0), WakePlan::default());
        Ok(())
    }
    #[test]
    fn capacity_changes_coalesce_and_known_publication_clears_only_its_owner() -> Result<()> {
        struct Probe(Rc<Cell<u32>>);
        impl Driver for Probe {
            fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
                self.0.set(self.0.get() + 1);
                Readiness::default()
            }
            fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
                unreachable!()
            }
        }
        let s = Scheduler::new(SchedulerSettings::default())?;
        let polls = Rc::new(Cell::new(0));
        let a = s.register(Rc::new(Probe(polls.clone())), true);
        let b = s.register(Rc::new(Probe(polls.clone())), true);
        refresh(&s, 0);
        assert_eq!(polls.get(), 2);
        let permits: Vec<_> = (0..4)
            .map(|_| s.acquire(Priority::Interactive, 1).unwrap())
            .collect();
        assert!(s.0.borrow().capacity_dirty);
        assert!(s.0.borrow().dirty.is_empty());
        // Inline work must still defer to unknown Control capacity state.
        assert_eq!(inline(&s, 0)?, 0);
        a.publish(Readiness::default(), 0);
        assert_eq!(s.0.borrow().dirty_counts, [1, 0, 0]);
        assert_eq!(inline(&s, 0)?, 0);
        b.publish(Readiness::default(), 0);
        assert_eq!(inline(&s, 0)?, 100);
        drop(permits);
        refresh(&s, 0);
        assert_eq!(polls.get(), 4);
        assert_eq!(s.stats().callback_units, 0);
        assert_eq!(inline(&s, 0)?, 100);
        Ok(())
    }
}

#[cfg(test)]
mod shutdown_tests {
    use super::*;
    use std::cell::Cell;
    struct Cyclic {
        scheduler: Scheduler,
        dropped: Rc<Cell<u32>>,
    }
    impl Driver for Cyclic {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
            Readiness::default()
        }
        fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
            unreachable!()
        }
    }
    impl Drop for Cyclic {
        fn drop(&mut self) {
            assert_eq!(
                self.scheduler.stats().drivers,
                0,
                "Drop must run outside the scheduler borrow"
            );
            self.dropped.set(self.dropped.get() + 1);
        }
    }
    #[test]
    fn shutdown_breaks_a_real_driver_scheduler_rc_cycle_after_physical_drain() -> Result<()> {
        let scheduler = Scheduler::new(Default::default())?;
        let dropped = Rc::new(Cell::new(0));
        let driver = Rc::new(Cyclic {
            scheduler: scheduler.clone(),
            dropped: dropped.clone(),
        });
        let weak = Rc::downgrade(&driver);
        let _lease = scheduler.register(driver.clone(), false);
        drop(driver);
        assert!(weak.upgrade().is_some());
        let permit = scheduler
            .acquire(Priority::Interactive, 1)
            .expect("available permit");
        assert!(scheduler.shutdown().is_err());
        assert!(weak.upgrade().is_some());
        assert_eq!(dropped.get(), 0);
        drop(permit);
        scheduler.shutdown()?;
        assert!(weak.upgrade().is_none());
        assert_eq!(dropped.get(), 1);
        scheduler.shutdown()?;
        Ok(())
    }

    struct FlakyDriver {
        fail_first: Cell<bool>,
        panic_next: Cell<bool>,
        steps: Cell<u32>,
    }
    impl Driver for FlakyDriver {
        fn readiness(&self, _: &ReadScope<'_>, _: u64) -> Readiness {
            if self.steps.get() < 1 {
                Readiness {
                    priority: Some(Priority::Interactive),
                    backlog: 1,
                    ..Readiness::default()
                }
            } else {
                Readiness::default()
            }
        }
        fn step(&self, _: &Scope<'_>, _: Priority, _: u64) -> Result<Step> {
            if self.fail_first.replace(false) {
                return Err(Error::InvalidInput("transient step error"));
            }
            if self.panic_next.replace(false) {
                panic!("transient step panic");
            }
            self.steps.set(self.steps.get() + 1);
            Ok(Step::done(Readiness::default()))
        }
    }

    #[test]
    fn step_error_does_not_strand_driver_and_unwind_clears_pumping() -> Result<()> {
        let store = cdk_rsx_store::Store::default();
        let scheduler = Scheduler::new(Default::default())?;
        let driver = Rc::new(FlakyDriver {
            fail_first: Cell::new(true),
            panic_next: Cell::new(true),
            steps: Cell::new(0),
        });
        let _lease = scheduler.register(driver.clone(), false);
        store
            .with(|scope| {
                // First attempt returns Err: driver is re-marked dirty and turn clears.
                assert!(scheduler.run(scope, || 1, || 0).is_err());
                assert_eq!(scheduler.current_turn(), None);
                assert_eq!(driver.steps.get(), 0);
                // Second attempt unwinds inside driver.step(): PumpGuard clears
                // pumping/current_turn AND SelectedDriverGuard re-marks the driver.
                let step_panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _ = scheduler.run(scope, || 2, || 0);
                }));
                assert!(step_panicked.is_err());
                assert_eq!(scheduler.current_turn(), None);
                assert_eq!(driver.steps.get(), 0);
                // Without any external notify(), the next run processes the driver.
                let plan = scheduler.run(scope, || 3, || 0).expect("retry run");
                assert!(!plan.immediate);
                assert_eq!(driver.steps.get(), 1);
                // Unwinding out of run_inline also clears pumping/current_turn.
                let inline_panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let _ = scheduler.run_inline(
                        scope,
                        Priority::Interactive,
                        || 4,
                        || 0,
                        || true,
                        || panic!("inline panic"),
                    );
                }));
                assert!(inline_panicked.is_err());
                assert_eq!(scheduler.current_turn(), None);
                let plan = scheduler.run(scope, || 5, || 0).expect("post-panic run");
                assert!(!plan.immediate);
                Ok(())
            })
            .expect("native actor scope");
        scheduler.shutdown()?;
        Ok(())
    }
}
