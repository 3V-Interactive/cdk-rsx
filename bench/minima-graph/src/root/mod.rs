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
    use crate::api::{EdgeChange, EdgeInput};
    #[test]
    fn every_real_graph_owner_binds_and_runs_exact_fixture_operations() {
        super::install(()).unwrap();
        let edges = vec![
            EdgeInput {
                source: 0,
                target: 0,
                relation: 0,
                weight: 0,
            },
            EdgeInput {
                source: 0,
                target: 1,
                relation: 0,
                weight: 7,
            },
            EdgeInput {
                source: 1,
                target: 2,
                relation: 0,
                weight: 9,
            },
            EdgeInput {
                source: 0,
                target: 2,
                relation: 3,
                weight: 11,
            },
        ];
        for kind in [1, 2, 3, 0] {
            if kind == 0 {
                super::with(|a| a.lab().freeze(32, true, edges.clone(), false));
            } else {
                super::with(|a| a.lab().reset(kind, 32, true, false));
                super::with(|a| {
                    a.lab().mutate(
                        edges
                            .iter()
                            .copied()
                            .map(|edge| EdgeChange {
                                remove: false,
                                edge,
                            })
                            .collect(),
                        false,
                    )
                });
            }
            let state = super::read(|a| a.lab().status());
            assert_eq!(state.edges, 4);
            assert_eq!(state.vertices, 32);
            assert_eq!(state.blocks, state.root_blocks);
            let lookup = super::with(|a| a.lab().lookup(edges.clone()));
            assert_eq!(lookup.values, vec![Some(0), Some(7), Some(9), Some(11)]);
            let neighbors = super::with(|a| a.lab().neighbors(2, true, None, None, 16));
            assert_eq!(neighbors.edges.len(), 2);
            assert_eq!(neighbors.edges[0].target, 1);
            assert_eq!(neighbors.edges[1].target, 0);
            let empty = super::with(|a| a.lab().neighbors(0, false, None, None, 0));
            assert!(empty.has_more);
            assert!(empty.edges.is_empty());
            super::with(|a| a.lab().bfs_start(0, 2, false, Some(0), 32));
            let mut done = false;
            for _ in 0..256 {
                let progress = super::with(|a| a.lab().bfs_step(3, 1, 3));
                assert!(progress.work <= 3);
                if progress.status != 0 {
                    assert_eq!(progress.status, 1);
                    assert_eq!(progress.distance, Some(2));
                    done = true;
                    break;
                }
            }
            assert!(done);
            let intersection = super::with(|a| a.lab().intersection(0, 0, false, None, 256));
            assert!(intersection.complete);
            assert_eq!(intersection.entries.len(), 3);
            if kind != 0 {
                let state = super::with(|a| a.lab().grow(35, false));
                assert_eq!(state.vertices, 35);
                assert_eq!(state.edges, 4);
            }
        }
    }
}
