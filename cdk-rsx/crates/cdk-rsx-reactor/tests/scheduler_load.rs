//! Native driver call counts. The synthetic clock charges one unit per
//! readiness poll or step, regardless of internal data structure costs.
use cdk_rsx_reactor::{
    Priority, Result, SchedulerSettings, WorkPriority,
    scheduler::{Readiness, Scheduler, Step, WorkDriver},
};
use cdk_rsx_store::{ReadScope, Scope, Store};
use std::{cell::Cell, rc::Rc};

struct Job {
    due: Cell<Option<u64>>,
    polls: Cell<usize>,
    ran: Cell<bool>,
    clock: Rc<Cell<u64>>,
    capacity: Option<Scheduler>,
}

impl Job {
    fn new(clock: &Rc<Cell<u64>>, due: Option<u64>, capacity: Option<Scheduler>) -> Rc<Self> {
        Rc::new(Self {
            due: Cell::new(due),
            polls: Cell::new(0),
            ran: Cell::new(false),
            clock: clock.clone(),
            capacity,
        })
    }

    fn state(&self, now: u64) -> Readiness<WorkPriority> {
        let eligible = self.due.get().is_some_and(|at| at <= now)
            && self
                .capacity
                .as_ref()
                .is_none_or(|s| s.can_acquire(Priority::Interactive, 2));
        Readiness {
            deadline: self.due.get().filter(|at| *at > now),
            priority: eligible.then_some(WorkPriority::Interactive),
            backlog: u64::from(eligible),
        }
    }
}

impl WorkDriver for Job {
    fn readiness(&self, _: &ReadScope<'_>, now: u64) -> Readiness<WorkPriority> {
        self.clock.set(self.clock.get() + 1);
        self.polls.set(self.polls.get() + 1);
        self.state(now)
    }

    fn step(&self, _: &Scope<'_>, priority: WorkPriority, now: u64) -> Result<Step<WorkPriority>> {
        assert_eq!(self.state(now).priority, Some(priority));
        assert!(!self.ran.replace(true));
        self.clock.set(self.clock.get() + 1);
        self.due.set(None);
        Ok(Step::done(self.state(now)))
    }
}

#[test]
fn reconciliation_polls_only_affected_drivers_and_preserves_wakes_across_yields() -> Result<()> {
    for due_count in [1, 64] {
        for idle_count in [0, 32, 2048] {
            let store = Store::default();
            let clock = Rc::new(Cell::new(0));
            let scheduler = Scheduler::new(SchedulerSettings {
                max_callbacks: 2,
                reserved_control: 0,
                instruction_budget: 3,
            })?;
            let held = scheduler.acquire(Priority::Interactive, 2).unwrap();
            let mut active: Vec<_> = (0..due_count)
                .map(|_| Job::new(&clock, Some(10), None))
                .collect();
            active.push(Job::new(&clock, None, None));
            active.push(Job::new(&clock, Some(0), Some(scheduler.clone())));
            let leases: Vec<_> = active
                .iter()
                .map(|job| scheduler.register_work(job.clone(), job.capacity.is_some()))
                .collect();
            let future = Job::new(&clock, Some(11), None);
            scheduler.register_work(future.clone(), false);
            let idle = Job::new(&clock, None, None);
            for _ in 0..idle_count {
                scheduler.register_work(idle.clone(), false);
            }
            let initial = store.read(|scope| Ok(scheduler.refresh(scope, 0)))?;
            assert_eq!(initial.deadline, Some(10));
            assert!(!initial.immediate);
            let run = |now| -> Result<_> {
                clock.set(0);
                store.with(|scope| Ok(scheduler.run(scope, || now, || clock.get())))?
            };

            // Coalesce duplicate notifications, including one for an already
            // due driver. Only the returned permit wakes the last subscriber.
            active[due_count].due.set(Some(10));
            for _ in 0..128 {
                leases[0].changed();
                leases[due_count].changed();
            }
            let wakes = Rc::new(Cell::new(0));
            scheduler.set_wake({
                let wakes = wakes.clone();
                Rc::new(move || wakes.set(wakes.get() + 1))
            });
            drop(held);
            assert_eq!(wakes.get(), 1);
            let plan = run(10)?;
            assert!(plan.immediate);
            assert_eq!(plan.deadline, Some(11));
            // Reconciliation can consume more than the dispatch budget.
            assert_eq!(clock.get(), active.len() as u64);
            assert_eq!(scheduler.stats().steps, 0);
            assert_eq!(scheduler.stats().instruction_yields, 1);
            assert_eq!(scheduler.stats().ready, active.len() as u64);
            for left in (1..=active.len()).rev().step_by(3) {
                let plan = run(10)?;
                assert_eq!(plan.immediate, left > 3);
                assert_eq!(plan.deadline, Some(11));
                assert_eq!(clock.get() as usize, left.min(3));
            }
            assert!(
                active
                    .iter()
                    .all(|job| job.ran.get() && job.polls.get() == 2)
            );
            assert_eq!(future.polls.get(), 1);
            assert!(!future.ran.get());
            assert_eq!(run(11)?, Default::default());
            assert!(future.ran.get());
            assert_eq!(future.polls.get(), 2);
            assert_eq!(run(12)?, Default::default());
            assert_eq!(clock.get(), 0);
            assert_eq!(idle.polls.get(), idle_count);
            scheduler.shutdown()?;
        }
    }
    Ok(())
}

#[test]
fn stale_tickets_and_slot_reuse_do_not_hide_the_live_driver_after_yield() -> Result<()> {
    let store = Store::default();
    let scheduler = Scheduler::new(Default::default())?;
    let clock = Rc::new(Cell::new(0));
    let old = Job::new(&clock, Some(0), None);
    let stale = scheduler.register_work(old.clone(), false);
    for _ in 0..128 {
        stale.publish(old.state(0), 0);
        stale.publish(Default::default(), 0);
    }
    stale.publish(old.state(0), 0);
    stale.remove();
    let replacement = Job::new(&clock, Some(0), None);
    scheduler.register_work(replacement.clone(), false);
    stale.changed();
    stale.publish(old.state(0), 0);
    stale.remove();
    let plan = store.with(|scope| Ok(scheduler.run(scope, || 0, || u64::MAX)))??;
    assert!(plan.immediate);
    assert_eq!(scheduler.stats().ready, 1);
    let plan = store.with(|scope| Ok(scheduler.run(scope, || 0, || 0)))??;
    assert_eq!(plan, Default::default());
    assert_eq!(old.polls.get(), 0);
    assert!(!old.ran.get());
    assert_eq!(replacement.polls.get(), 1);
    assert!(replacement.ran.get());
    Ok(())
}
