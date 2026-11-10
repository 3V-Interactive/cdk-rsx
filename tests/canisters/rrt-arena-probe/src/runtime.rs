//! Explicit old-code inventory. These owning statics are transient, not roots.
use crate::root::{self, Current};
use cdk_rsx::transient::{Reclaimable, ReclaimableKey, TransientRoot};
use cdk_rsx_collections::nyxus::{Rc as NyxusRc, Vec};
use cdk_rsx_store::{Actor, Result};
use std::{cell::RefCell, rc::Rc};
struct Cycle {
    back: RefCell<Option<Rc<Cycle>>>,
}
pub struct App {
    pub actor: Actor<Current>,
    cycle: Rc<Cycle>,
}
thread_local! {
    static APP:Reclaimable<Option<App>>=const{Reclaimable::new()};
    static HELD:Reclaimable<Option<NyxusRc<Vec<u8>>>>=const{Reclaimable::new()};
}
fn clear_app() {
    let saved = APP.take();
    if let Some(Some(app)) = saved {
        app.cycle.back.borrow_mut().take();
        drop(app);
    }
}
fn clear_held() {
    drop(HELD.take());
}
fn app_clear() -> bool {
    APP.inspect(|saved| saved.is_none_or(Option::is_none))
}
fn held_clear() -> bool {
    HELD.inspect(|saved| saved.is_none_or(Option::is_none))
}
static ROOTS: &[TransientRoot] = &[
    TransientRoot {
        name: "probe::APP service graph",
        clear: clear_app,
        is_clear: app_clear,
    },
    TransientRoot {
        name: "probe::HELD retained Rc alias",
        clear: clear_held,
        is_clear: held_clear,
    },
];
pub fn install(actor: Actor<Current>) -> Result<()> {
    let alias = root::alias(&actor)?;
    let cycle = Rc::new(Cycle {
        back: RefCell::new(None),
    });
    *cycle.back.borrow_mut() = Some(cycle.clone());
    HELD.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(alias);
    });
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(App { actor, cycle });
    });
    Ok(())
}
pub fn with<R>(f: impl FnOnce(&Actor<Current>) -> Result<R>) -> Result<R> {
    APP.with_borrow(|slot| f(&slot.as_ref().expect("probe runtime missing").actor))
}
pub fn shutdown() -> Result<()> {
    cdk_rsx::transient::run_registered(ROOTS);
    Ok(())
}
