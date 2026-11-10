//! Demand-scheduled bounded maintenance on the shared Reactor scheduler.
//! Port of Takt adapters/RechainCleanup: Control priority and known-failure backoff.
//! Heap expiry indexes and reducer commits remain owned by the caller.
use cdk_rsx_reactor::Result;
use cdk_rsx_reactor::{
    Priority,
    scheduler::{Driver, Lease, Readiness, Scheduler, Step},
};
use cdk_rsx_store::{ReadScope, Scope};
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
    /// Unregister callbacks that can retain their command owner in a cycle.
    /// The shared scheduler subsequently drops its detached driver references.
    pub fn shutdown(&self) {
        let registration = self.registration.borrow_mut().take();
        self.retry.reset();
        self.retry.expiry.set(None);
        drop(registration);
    }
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
    /// `changed`, this calls the supplied selector with the existing read frame.
    pub fn is_scheduled(&self, scope: &ReadScope<'_>) -> Result<bool> {
        match self.registration.borrow().as_ref() {
            None => Ok(false),
            Some((_, driver)) => (driver.next)(scope).map(|next| next.is_some()),
        }
    }
    /// Register once after actor binding. Both callbacks borrow owner views in the supplied shared frame.
    /// A known dispatch rejection backs off; Invariant failures remain errors/traps.
    pub fn start<B, E>(
        &self,
        scheduler: Scheduler,
        next: impl Fn(&ReadScope<'_>) -> Result<Option<u64>> + 'static,
        collect: impl Fn(&Scope<'_>, u64) -> Result<core::result::Result<B, E>> + 'static,
    ) {
        assert!(
            self.registration.borrow().is_none(),
            "one cleanup driver per owner"
        );
        let driver = Rc::new(Pruner {
            next: Box::new(next),
            collect: Box::new(move |scope, now| collect(scope, now).map(|r| r.is_ok())),
            retry: self.retry.clone(),
        });
        let lease = scheduler.register(driver.clone(), false);
        *self.registration.borrow_mut() = Some((lease, driver));
    }
}
struct Pruner {
    next: Box<dyn Fn(&ReadScope<'_>) -> Result<Option<u64>>>,
    collect: Box<dyn Fn(&Scope<'_>, u64) -> Result<bool>>,
    retry: Rc<Retry>,
}
impl Driver for Pruner {
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness {
        let expiry = (self.next)(scope).expect("cleanup expiry storage");
        self.retry.expiry.set(expiry);
        let at = expiry.map(|at| self.retry.at.get().map_or(at, |retry| at.max(retry)));
        Readiness {
            priority: at.filter(|at| *at <= now).map(|_| Priority::Control),
            deadline: at.filter(|at| *at > now),
            backlog: u64::from(at.is_some()),
        }
    }
    fn step(&self, scope: &Scope<'_>, _: Priority, now: u64) -> Result<Step> {
        if (self.collect)(scope, now)? {
            self.retry.reset();
        } else {
            self.retry.rejected(now);
        }
        Ok(Step::done(self.readiness(&scope.read_only(), now)))
    }
}

#[cfg(test)]
fn with_frame<R>(f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
    cdk_rsx_store::Store::default().with(|scope| Ok(f(scope)))?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejection_backs_off_then_success_drains_through_control_driver() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            let next = Rc::new(Cell::new(Some(0)));
            let attempts = Rc::new(Cell::new(0));
            let ready = next.clone();
            let pending = next.clone();
            let calls = attempts.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| Ok(ready.get()),
                move |_, _| {
                    calls.set(calls.get() + 1);
                    if calls.get() < 3 {
                        Ok(Err(()))
                    } else {
                        pending.set(None);
                        Ok(Ok(()))
                    }
                },
            );
            scheduler.run(scope, || 0, || 0)?;
            assert_eq!(attempts.get(), 1);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(SECOND)
            );
            scheduler.run(scope, || SECOND - 1, || 0)?;
            assert_eq!(attempts.get(), 1);
            scheduler.run(scope, || SECOND, || 0)?;
            assert_eq!(attempts.get(), 2);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), SECOND).deadline,
                Some(3 * SECOND)
            );
            scheduler.run(scope, || 3 * SECOND, || 0)?;
            assert_eq!(attempts.get(), 3);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 3 * SECOND).deadline,
                None
            );
            assert_eq!(scheduler.stats().ready, 0);
            assert!(!cleanup.is_scheduled(&scope.read_only())?);
            Ok(())
        })
    }
    #[test]
    fn changed_is_deferred_and_nonempty_updates_preserve_existing_backoff() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            let scope_active = Rc::new(Cell::new(false));
            let reads = Rc::new(Cell::new(0));
            let check = scope_active.clone();
            let observed = reads.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| {
                    assert!(
                        !check.get(),
                        "expiry selector must not reenter caller scope"
                    );
                    observed.set(observed.get() + 1);
                    Ok(Some(0))
                },
                |_, _| Ok(Err::<(), _>(())),
            );
            scheduler.run(scope, || 0, || 0)?;
            assert!(cleanup.is_scheduled(&scope.read_only())?);
            let reads_before = reads.get();
            scope_active.set(true);
            cleanup.changed(Some(0));
            cleanup.changed(Some(1));
            assert_eq!(reads.get(), reads_before);
            assert_eq!(cleanup.retry.at.get(), Some(SECOND));
            assert_eq!(cleanup.retry.delay.get(), 2 * SECOND);
            scope_active.set(false);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(SECOND)
            );
            Ok(())
        })
    }
    #[test]
    fn unchanged_expiry_does_not_dirty_control_or_block_inline_work() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            cleanup.start(scheduler.clone(), |_| Ok(None), |_, _| Ok(Ok::<(), ()>(())));
            scheduler.refresh(&scope.read_only(), 0);
            cleanup.changed(None);
            let ran = Cell::new(false);
            scheduler.run_inline(
                scope,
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
        })
    }
    #[test]
    fn earlier_later_empty_and_retry_deadlines_remain_exact() -> Result<()> {
        with_frame(|scope| {
            let scheduler = Scheduler::new(Default::default())?;
            let cleanup = Cleanup::default();
            let expiry = Rc::new(Cell::new(Some(30 * SECOND)));
            let current = expiry.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| Ok(current.get()),
                |_, _| Ok(Err::<(), _>(())),
            );
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(30 * SECOND)
            );
            expiry.set(Some(10 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(10 * SECOND)
            );
            expiry.set(Some(20 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 0).deadline,
                Some(20 * SECOND)
            );
            scheduler.run(scope, || 20 * SECOND, || 0)?;
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(21 * SECOND)
            );
            expiry.set(Some(5 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(21 * SECOND)
            );
            expiry.set(Some(100 * SECOND));
            cleanup.changed(expiry.get());
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(100 * SECOND)
            );
            expiry.set(None);
            cleanup.changed(None);
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                None
            );
            assert_eq!(cleanup.retry.at.get(), None);
            assert_eq!(cleanup.retry.delay.get(), SECOND);
            expiry.set(Some(20 * SECOND));
            cleanup.changed(expiry.get());
            scheduler.run(scope, || 20 * SECOND, || 0)?;
            assert_eq!(
                scheduler.refresh(&scope.read_only(), 20 * SECOND).deadline,
                Some(21 * SECOND)
            );
            Ok(())
        })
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
        with_frame(|scope| {
            let retry = Rc::new(Retry::default());
            let driver = Pruner {
                next: Box::new(|_| Ok(Some(0))),
                collect: Box::new(|_, _| Err(cdk_rsx_reactor::Error::Capacity)),
                retry,
            };
            assert_eq!(
                driver.readiness(&scope.read_only(), 0).priority,
                Some(Priority::Control)
            );
            assert_eq!(
                driver.step(scope, Priority::Control, 0),
                Err(cdk_rsx_reactor::Error::Capacity)
            );
            assert_eq!(driver.retry.at.get(), None);
            Ok(())
        })
    }
}

#[cfg(test)]
mod shutdown_tests {
    use super::*;
    struct Commands {
        cleanup: Rc<Cleanup>,
    }
    #[test]
    fn explicit_cleanup_and_scheduler_shutdown_release_the_command_cycle() -> Result<()> {
        with_frame(|_scope| {
            let cleanup = Rc::new(Cleanup::default());
            let scheduler = Scheduler::new(Default::default())?;
            let commands = Rc::new(Commands {
                cleanup: cleanup.clone(),
            });
            let weak = Rc::downgrade(&commands);
            let selector = commands.clone();
            let dispatch = commands.clone();
            cleanup.start(
                scheduler.clone(),
                move |_| {
                    let _ = &selector.cleanup;
                    Ok(None)
                },
                move |_, _| {
                    let _ = &dispatch.cleanup;
                    Ok(Ok::<_, ()>(()))
                },
            );
            drop(commands);
            assert!(weak.upgrade().is_some());
            cleanup.shutdown();
            assert!(
                weak.upgrade().is_some(),
                "scheduler still owns the detached callbacks"
            );
            scheduler.shutdown()?;
            assert!(weak.upgrade().is_none());
            Ok(())
        })
    }
}
