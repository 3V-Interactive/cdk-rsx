//! Demand-scheduled bounded maintenance on the shared Reactor scheduler.
//! Port of Takt adapters/RechainCleanup: Control priority and known-failure backoff.
//! Heap expiry indexes and reducer commits remain owned by the caller.
use hrrt_common::Result;
use hrrt_reactor::{
    Priority,
    scheduler::{Driver, Lease, Readiness, Scheduler, Step},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
const SECOND: u64 = 1_000_000_000;
#[derive(Default)]
pub struct Cleanup {
    registration: RefCell<Option<(Lease, Rc<Pruner>)>>,
    retry: Rc<Retry>,
}
struct Retry {
    at: Cell<Option<u64>>,
    delay: Cell<u64>,
    expiry: Cell<Option<u64>>,
}
impl Default for Retry {
    fn default() -> Self {
        Self {
            at: Cell::new(None),
            delay: Cell::new(SECOND),
            expiry: Cell::new(None),
        }
    }
}
impl Retry {
    fn reset(&self) {
        self.at.set(None);
        self.delay.set(SECOND);
    }
    fn rejected(&self, now: u64) {
        self.at.set(Some(now.saturating_add(self.delay.get())));
        self.delay.set((self.delay.get() * 2).min(60 * SECOND));
    }
}
impl Cleanup {
    /// Publish the owner's new expiry state after synchronous dispatch.
    /// Passing the already-read deadline avoids reentering an active root scope.
    pub fn changed(&self, next_expiry: Option<u64>) {
        if next_expiry.is_none() {
            self.retry.reset();
        }
        // Unchanged expiry cannot change scheduling. Avoid dirtying Control on
        // every business commit: that would unnecessarily inhibit inline work.
        if self.retry.expiry.replace(next_expiry) == next_expiry {
            return;
        }
        if let Some((lease, _)) = self.registration.borrow().as_ref() {
            lease.changed();
        }
    }
    /// Inspect the owner's current expiry from a owner selector. Unlike
    /// `changed`, this calls the supplied selector and must run outside a scope.
    pub fn is_scheduled(&self) -> Result<bool> {
        match self.registration.borrow().as_ref() {
            None => Ok(false),
            Some((_, driver)) => (driver.next)().map(|next| next.is_some()),
        }
    }
    /// Register once after actor binding. Both callbacks open owner selectors.
    /// A known dispatch rejection backs off; Invariant failures remain errors/traps.
    pub fn start<B, E>(
        &self,
        scheduler: Scheduler,
        next: impl Fn() -> Result<Option<u64>> + 'static,
        collect: impl Fn(u64) -> Result<core::result::Result<B, E>> + 'static,
    ) {
        assert!(
            self.registration.borrow().is_none(),
            "one cleanup driver per owner"
        );
        let driver = Rc::new(Pruner {
            next: Box::new(next),
            collect: Box::new(move |now| collect(now).map(|r| r.is_ok())),
            retry: self.retry.clone(),
        });
        let lease = scheduler.register(driver.clone(), false);
        *self.registration.borrow_mut() = Some((lease, driver));
    }
}
struct Pruner {
    next: Box<dyn Fn() -> Result<Option<u64>>>,
    collect: Box<dyn Fn(u64) -> Result<bool>>,
    retry: Rc<Retry>,
}
impl Driver for Pruner {
    fn readiness(&self, now: u64) -> Readiness {
        let expiry = (self.next)().expect("cleanup expiry storage");
        self.retry.expiry.set(expiry);
        let at = expiry.map(|at| self.retry.at.get().map_or(at, |retry| at.max(retry)));
        Readiness {
            priority: at.filter(|at| *at <= now).map(|_| Priority::Control),
            deadline: at.filter(|at| *at > now),
            backlog: u64::from(at.is_some()),
        }
    }
    fn step(&self, _: Priority, now: u64) -> Result<Step> {
        if (self.collect)(now)? {
            self.retry.reset();
        } else {
            self.retry.rejected(now);
        }
        Ok(Step::done(self.readiness(now)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejection_backs_off_then_success_drains_through_control_driver() -> Result<()> {
        let scheduler = Scheduler::new(Default::default())?;
        let cleanup = Cleanup::default();
        let next = Rc::new(Cell::new(Some(0)));
        let attempts = Rc::new(Cell::new(0));
        let ready = next.clone();
        let pending = next.clone();
        let calls = attempts.clone();
        cleanup.start(
            scheduler.clone(),
            move || Ok(ready.get()),
            move |_| {
                calls.set(calls.get() + 1);
                if calls.get() < 3 {
                    Ok(Err(()))
                } else {
                    pending.set(None);
                    Ok(Ok(()))
                }
            },
        );
        scheduler.run(|| 0, || 0)?;
        assert_eq!(attempts.get(), 1);
        assert_eq!(scheduler.refresh(0).deadline, Some(SECOND));
        scheduler.run(|| SECOND - 1, || 0)?;
        assert_eq!(attempts.get(), 1);
        scheduler.run(|| SECOND, || 0)?;
        assert_eq!(attempts.get(), 2);
        assert_eq!(scheduler.refresh(SECOND).deadline, Some(3 * SECOND));
        scheduler.run(|| 3 * SECOND, || 0)?;
        assert_eq!(attempts.get(), 3);
        assert_eq!(scheduler.refresh(3 * SECOND).deadline, None);
        assert_eq!(scheduler.stats().ready, 0);
        assert!(!cleanup.is_scheduled()?);
        Ok(())
    }
    #[test]
    fn changed_is_deferred_and_nonempty_updates_preserve_existing_backoff() -> Result<()> {
        let scheduler = Scheduler::new(Default::default())?;
        let cleanup = Cleanup::default();
        let scope_active = Rc::new(Cell::new(false));
        let reads = Rc::new(Cell::new(0));
        let check = scope_active.clone();
        let observed = reads.clone();
        cleanup.start(
            scheduler.clone(),
            move || {
                assert!(
                    !check.get(),
                    "expiry selector must not reenter caller scope"
                );
                observed.set(observed.get() + 1);
                Ok(Some(0))
            },
            |_| Ok(Err::<(), _>(())),
        );
        scheduler.run(|| 0, || 0)?;
        assert!(cleanup.is_scheduled()?);
        let reads_before = reads.get();
        scope_active.set(true);
        cleanup.changed(Some(0));
        cleanup.changed(Some(1));
        assert_eq!(reads.get(), reads_before);
        assert_eq!(cleanup.retry.at.get(), Some(SECOND));
        assert_eq!(cleanup.retry.delay.get(), 2 * SECOND);
        scope_active.set(false);
        assert_eq!(scheduler.refresh(0).deadline, Some(SECOND));
        Ok(())
    }
    #[test]
    fn unchanged_expiry_does_not_dirty_control_or_block_inline_work() -> Result<()> {
        let scheduler = Scheduler::new(Default::default())?;
        let cleanup = Cleanup::default();
        cleanup.start(scheduler.clone(), || Ok(None), |_| Ok(Ok::<(), ()>(())));
        scheduler.refresh(0);
        cleanup.changed(None);
        let ran = Cell::new(false);
        scheduler.run_inline(
            Priority::Interactive,
            || 0,
            || 0,
            || !ran.get(),
            || {
                ran.set(true);
                Ok(())
            },
        )?;
        assert!(
            ran.get(),
            "empty cleanup must not interrupt unrelated inline work"
        );
        Ok(())
    }
    #[test]
    fn earlier_later_empty_and_retry_deadlines_remain_exact() -> Result<()> {
        let scheduler = Scheduler::new(Default::default())?;
        let cleanup = Cleanup::default();
        let expiry = Rc::new(Cell::new(Some(30 * SECOND)));
        let current = expiry.clone();
        cleanup.start(
            scheduler.clone(),
            move || Ok(current.get()),
            |_| Ok(Err::<(), _>(())),
        );
        assert_eq!(scheduler.refresh(0).deadline, Some(30 * SECOND));
        expiry.set(Some(10 * SECOND));
        cleanup.changed(expiry.get());
        assert_eq!(scheduler.refresh(0).deadline, Some(10 * SECOND));
        expiry.set(Some(20 * SECOND));
        cleanup.changed(expiry.get());
        assert_eq!(scheduler.refresh(0).deadline, Some(20 * SECOND));
        scheduler.run(|| 20 * SECOND, || 0)?;
        assert_eq!(scheduler.refresh(20 * SECOND).deadline, Some(21 * SECOND));
        expiry.set(Some(5 * SECOND));
        cleanup.changed(expiry.get());
        assert_eq!(scheduler.refresh(20 * SECOND).deadline, Some(21 * SECOND));
        expiry.set(Some(100 * SECOND));
        cleanup.changed(expiry.get());
        assert_eq!(scheduler.refresh(20 * SECOND).deadline, Some(100 * SECOND));
        expiry.set(None);
        cleanup.changed(None);
        assert_eq!(scheduler.refresh(20 * SECOND).deadline, None);
        assert_eq!(cleanup.retry.at.get(), None);
        assert_eq!(cleanup.retry.delay.get(), SECOND);
        expiry.set(Some(20 * SECOND));
        cleanup.changed(expiry.get());
        scheduler.run(|| 20 * SECOND, || 0)?;
        assert_eq!(scheduler.refresh(20 * SECOND).deadline, Some(21 * SECOND));
        Ok(())
    }
    #[test]
    fn source_backoff_caps_and_empty_owner_resets_it() {
        let cleanup = Cleanup::default();
        for _ in 0..20 {
            cleanup.retry.rejected(100);
        }
        assert_eq!(cleanup.retry.at.get(), Some(100 + 60 * SECOND));
        assert_eq!(cleanup.retry.delay.get(), 60 * SECOND);
        cleanup.changed(None);
        assert_eq!(cleanup.retry.at.get(), None);
        assert_eq!(cleanup.retry.delay.get(), SECOND);
        cleanup.retry.rejected(100);
        assert_eq!(cleanup.retry.at.get(), Some(100 + SECOND));
    }
    #[test]
    fn due_cleanup_precedes_interactive_work_and_does_not_hide_invariant_failure() -> Result<()> {
        let retry = Rc::new(Retry::default());
        let driver = Pruner {
            next: Box::new(|| Ok(Some(0))),
            collect: Box::new(|_| Err(hrrt_common::Error::Capacity)),
            retry,
        };
        assert_eq!(driver.readiness(0).priority, Some(Priority::Control));
        assert_eq!(
            driver.step(Priority::Control, 0),
            Err(hrrt_common::Error::Capacity)
        );
        assert_eq!(driver.retry.at.get(), None);
        Ok(())
    }
}
