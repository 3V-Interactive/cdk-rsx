//! Demand-scheduled bounded maintenance on the shared Reactor scheduler.
//! Port of Takt adapters/RechainCleanup: Control priority and known-failure backoff.
//! Heap expiry indexes and reducer commits remain owned by the caller.
use cdk_rsx_common::Result;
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
#[path="cleanup_tests.rs"]
mod tests;

#[cfg(test)]
#[path="cleanup_shutdown_tests.rs"]
mod shutdown_tests;
