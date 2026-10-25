//! Certification of local chain histories on the shared Reactor scheduler.
use crate::{
    View,
    certification::{ApplicationWitnessError, Publisher, Tip},
};
use cdk_rsx::Principal;
use cdk_rsx_common::Result;
use cdk_rsx_reactor::{
    Priority,
    scheduler::{Driver, Lease, Readiness, Scheduler, Step},
};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};
thread_local! {static CONTROLLER:RefCell<Option<Rc<Controller>>>=const{RefCell::new(None)};}
struct Controller {
    publisher: RefCell<Publisher>,
    lease: RefCell<Option<Lease>>,
}
/// Drop the old certification controller; history and tips remain root-owned.
pub fn shutdown() {
    let controller = CONTROLLER.with_borrow_mut(Option::take);
    drop(controller);
}
/// Allocation-free inspection for the root's explicit transient inventory.
pub fn is_shutdown() -> bool {
    CONTROLLER.with_borrow(Option::is_none)
}
fn publish(hash: [u8; 32]) {
    #[cfg(target_family = "wasm")]
    cdk_rsx::api::certified_data_set(hash);
    #[cfg(not(target_family = "wasm"))]
    let _ = hash;
}
pub fn start<A: cdk_rsx_store::Access>(runtime: View<'_, A>, scheduler: Scheduler) {
    let tips = runtime
        .chain_ids()
        .expect("chain ids")
        .into_iter()
        .map(|id| (id, Tip::from(&runtime.stats(id).unwrap().unwrap())));
    let publisher = Publisher::restore(tips);
    publish(publisher.digest());
    let controller = Rc::new(Controller {
        publisher: RefCell::new(publisher),
        lease: RefCell::new(None),
    });
    let lease = scheduler.register(
        Rc::new(Maintenance {
            controller: Rc::downgrade(&controller),
        }),
        false,
    );
    *controller.lease.borrow_mut() = Some(lease);
    CONTROLLER.with_borrow_mut(|slot| {
        assert!(slot.is_none(), "one Rechain runtime per process");
        *slot = Some(controller);
    });
}
/// Add the application's complete labeled subtree to the one certified root.
/// Call from init/restore or a replicated transition, after Rechain starts.
/// Ordinary Rechain publication keeps this branch until the next registration.
pub fn set_application_root(root: [u8; 32]) -> [u8; 32] {
    CONTROLLER.with_borrow(|slot| {
        let c = slot.as_ref().expect("Rechain runtime not started");
        let hash = c.publisher.borrow_mut().set_application_root(root);
        publish(hash);
        hash
    })
}
/// Build a query witness under the same root as `get_tip_certificate`.
/// Obtain the IC data certificate in this query after composing the witness.
pub fn application_witness(
    witness: ic_certification::HashTree,
) -> core::result::Result<ic_certification::HashTree, ApplicationWitnessError> {
    CONTROLLER.with_borrow(|slot| {
        let c = slot.as_ref().expect("Rechain runtime not started");
        c.publisher.borrow().application_witness(witness)
    })
}
pub(crate) fn recorded(id: u8, tip: Tip, now: u64) {
    CONTROLLER.with_borrow(|slot| {
        if let Some(c) = slot {
            let before = c.publisher.borrow().deadline();
            let hash = c.publisher.borrow_mut().recorded(id, tip, now);
            if let Some(hash) = hash {
                publish(hash)
            }
            if before != c.publisher.borrow().deadline() {
                if let Some(l) = c.lease.borrow().as_ref() {
                    l.changed();
                }
            }
        }
    });
}
pub fn get_tip_certificate(
    selected: Option<u8>,
) -> core::result::Result<Option<crate::wire::DataCertificate>, crate::wire::ChainError> {
    CONTROLLER.with_borrow(|slot| {
        let c = slot.as_ref().expect("Rechain runtime not started");
        #[cfg(target_family = "wasm")]
        let certificate = cdk_rsx::api::data_certificate();
        #[cfg(not(target_family = "wasm"))]
        let certificate = None;
        crate::wire::tip_certificate(&c.publisher.borrow(), certificate, selected)
    })
}
pub fn retry_maintenance() {
    CONTROLLER.with_borrow(|c| {
        if let Some(c) = c {
            if let Some(l) = c.lease.borrow().as_ref() {
                l.changed();
            }
        }
    });
}
struct Maintenance {
    controller: Weak<Controller>,
}
impl Driver for Maintenance {
    fn owner(&self) -> bool {
        self.controller.strong_count() > 0
    }
    fn readiness(&self, _: &cdk_rsx_store::ReadScope<'_>, now: u64) -> Readiness {
        let at = self
            .controller
            .upgrade()
            .and_then(|c| c.publisher.borrow().deadline());
        Readiness {
            priority: at.filter(|at| *at <= now).map(|_| Priority::Control),
            deadline: at.filter(|at| *at > now),
            backlog: u64::from(at.is_some()),
        }
    }
    fn step(&self, scope: &cdk_rsx_store::Scope<'_>, _: Priority, now: u64) -> Result<Step> {
        if let Some(c) = self.controller.upgrade() {
            if let Some(hash) = c.publisher.borrow_mut().publish_due(now) {
                publish(hash)
            }
        }
        Ok(Step::done(self.readiness(&scope.read_only(), now)))
    }
}
