//! Declarative attachments and sole-provider startup/restoration wiring.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::lab::{self, Lab};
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
            Ok(Lab::bind(reference, provider))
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
    #[test]
    fn complete_write_pipelines_and_live_block_reclamation() {
        super::install(()).unwrap();
        for n in [1, 32, 256, 1024] {
            for kind in 0..26 {
                for mode in 0..=u8::from(matches!(
                    kind,
                    0 | 2 | 7 | 8 | 9 | 10 | 15 | 16 | 18 | 20 | 21 | 23 | 24
                )) {
                    let r = super::with(|a| a.lab().exercise(kind, mode, n, 17));
                    assert_eq!(r.verified, u32::from(n), "kind {kind},mode {mode},n {n}");
                    assert_eq!(r.items, u32::from(n));
                    assert_eq!(
                        r.checksum,
                        (0..u64::from(n)).map(|i| 2 * (17 + i) + 2).sum::<u64>()
                    );
                    assert_eq!(r.body_instructions, 0);
                    assert!(
                        kind == 25 || r.reserved_blocks > 0,
                        "kind {kind},mode {mode},n {n}"
                    );
                    assert_eq!(super::read(|a| a.lab().status()).allocated_blocks, 1);
                }
            }
        }
        super::with(|a| a.lab().mark(123, false));
        assert_eq!(super::read(|a| a.lab().status()).marker, 123);
    }
    #[test]
    fn wrong_root_rejects_before_access() {
        use cdk_rsx_collections_minima::{Arena, FixedVec, NodeBuffer};
        use cdk_rsx_platform::VecMemory;
        let mut a = Arena::format(VecMemory::new()).unwrap();
        let b = Arena::format(VecMemory::new()).unwrap();
        let mut x = FixedVec::<u64>::new(&mut a).unwrap();
        x.push(&mut a, &42, &mut NodeBuffer::new().workspace())
            .unwrap();
        assert!(x.get(&b, 0, &mut NodeBuffer::new().workspace()).is_err());
    }
}
