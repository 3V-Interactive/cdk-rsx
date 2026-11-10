//! Declarative attachments and sole-provider startup/restoration wiring.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::lab::{self, Lab, ScratchPool};
use cdk_rsx_engine_minima::Arena;
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
use std::{cell::RefCell, rc::Rc};
#[cfg(target_family = "wasm")]
pub(crate) type Physical = cdk_rsx_platform::StableMemory;
#[cfg(not(target_family = "wasm"))]
pub(crate) type Physical = cdk_rsx_platform::VecMemory;
pub(crate) type Provider = Rc<RefCell<Arena<Physical>>>;
#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    lab: Lab,
}
impl App {
    fn install(store: Store, arena: Arena<Physical>) -> Result<Self> {
        let provider = Rc::new(RefCell::new(arena));
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            let child = lab::memory::new(scope, &mut *provider.borrow_mut())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .lab
                .attach(scope, child)?;
            Ok(root)
        })?;
        Self::bind(actor, provider)
    }
    fn bind(actor: Actor<Mem::Memory>, provider: Provider) -> Result<Self> {
        let lab = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .lab
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Ok(Lab::bind(
                reference,
                provider,
                ScratchPool::new_in(std::alloc::Global),
            ))
        })?;
        Ok(Self::new(actor, lab))
    }
    #[cfg(target_family = "wasm")]
    fn open(store: Store) -> Result<Self> {
        let actor = store.open(&Mem::KEY)?;
        let root = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .lab
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            lab::descriptor(scope, reference)
        })?;
        // SAFETY: one physical capability, acquired only after old teardown.
        let arena = Arena::open(unsafe { Physical::acquire() }, root).map_err(|_| Error::Arena)?;
        Self::bind(actor, Rc::new(RefCell::new(arena)))
    }
}
fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    #[cfg(target_family = "wasm")]
    let physical = unsafe { Physical::acquire() };
    #[cfg(not(target_family = "wasm"))]
    let physical = Physical::new();
    let arena = Arena::format(physical).map_err(|_| Error::Arena)?;
    save(App::install(store, arena)?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        save(App::open(unsafe { Store::reopen() }?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}

#[cfg(test)]
mod tests {
    fn status() -> crate::api::State {
        super::read(|a| a.lab().status())
    }
    fn seed(start: u32, count: u16) -> crate::api::Measurement {
        super::with(|a| a.lab().seed(start, count))
    }
    fn freeze() -> crate::api::Measurement {
        super::with(|a| a.lab().freeze())
    }
    fn graph_flush(groups: u16) -> crate::api::Measurement {
        super::with(|a| a.lab().graph_flush(groups))
    }
    fn measure(kind: u8, mode: u8, start: u64, count: u16) -> crate::api::Measurement {
        super::with(|a| a.lab().measure(kind, mode, start, count))
    }
    fn phobic_indices(start: u32, count: u16) -> Vec<u64> {
        super::read(|a| a.lab().phobic_indices(start, count))
    }
    fn probe_status() -> Vec<u64> {
        super::read(|a| a.lab().probe_status())
    }
    fn refine_probe() -> Vec<u64> {
        super::with(|a| a.lab().refine_probe())
    }
    fn rateless_reset() {
        super::with(|a| a.lab().rateless_reset())
    }
    fn rateless_difference() -> Vec<crate::api::SignedId> {
        super::read(|a| a.lab().rateless_difference())
    }
    fn rebuild_static(trap: bool) {
        super::with(|a| a.lab().rebuild_static(trap))
    }
    fn mutate(trap: bool) {
        super::with(|a| a.lab().mutate(trap))
    }

    #[test]
    fn all_paper_collection_endpoints_and_cross_call_progress() {
        super::install(()).unwrap();
        assert_eq!(status().seeded, 0);
        for start in (0..crate::lab::N).step_by(32) {
            assert_eq!(seed(start, 32).found, 32);
        }
        freeze();
        while status().graph_pending != 0 {
            graph_flush(1);
        }
        let state = status();
        assert_eq!(state.seeded, 2048);
        assert!(state.frozen);
        assert_eq!(state.blocks.iter().sum::<u64>(), state.total_blocks);
        for kind in 0..13 {
            if kind == 1 {
                continue;
            }
            let r = measure(kind, 0, 17, 1);
            assert_eq!(r.found, 1, "kind {kind}");
            if matches!(kind, 0 | 2 | 4 | 9 | 10 | 11) {
                assert!(r.checksum != 0);
            }
            if matches!(kind, 3 | 5 | 8) {
                assert!(r.estimate > 1000.0);
            }
        }
        for kind in [3, 5, 8] {
            assert_eq!(measure(kind, 1, 123, 32).checksum, 0);
        }
        let joint = measure(3, 2, 0, 1);
        assert!((0.15..0.55).contains(&joint.estimate));
        let mut indices = Vec::new();
        for start in (0..2048).step_by(128) {
            indices.extend(phobic_indices(start, 128));
        }
        indices.sort_unstable();
        assert_eq!(indices, (0..2048).collect::<Vec<_>>());
        assert_eq!(probe_status()[1], 1);
        let refined = refine_probe();
        assert_eq!(&refined[1..], [1, 0, 1]);
        assert_eq!(&probe_status()[1..], [0, 1, 1, 1, 1]);
        rateless_reset();
        for _ in 0..32 {
            let p = measure(1, 0, 0, 1);
            assert!(p.work <= 1);
        }
        assert_ne!(status().rateless_state, 2);
        for _ in 0..1024 {
            if status().rateless_state == 2 {
                break;
            }
            measure(1, 0, 0, 4096);
        }
        assert_eq!(status().rateless_state, 2);
        let mut actual: Vec<_> = rateless_difference()
            .into_iter()
            .map(|x| (x.id, x.sign))
            .collect();
        actual.sort_unstable();
        let expected: Vec<_> = (0..32)
            .map(|i| (i, 1))
            .chain((96..128).map(|i| (i, -1)))
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(
            super::with(|a| a.lab().delete_roundtrip()),
            [1, 1, 1, 2048, 2048, 2048]
        );
        let before_rejection = status();
        assert_eq!(super::with(|a| a.lab().reject_build()), [1, 1, 1]);
        assert_eq!(status(), before_rejection);
        rebuild_static(false);
        assert_eq!(status().static_epoch, 1);
        mutate(false);
        while status().graph_pending != 0 {
            graph_flush(1);
        }
        let state = status();
        assert!(state.extra_live);
        assert_eq!(state.memento_count, 2049);
        assert_eq!(state.breadcrumb_count, 2049);
        assert_eq!(state.omni_count, 2049);
        assert_eq!(state.dd_count, 2049);
    }
}
