#![cfg(feature = "derive")]
use cdk_rsx_store::binding::{Access, Actor, Memory, MutAccess};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Codec, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store,
    VecMemory,
};
use std::{cell::Cell, rc::Rc};

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct Child {
        pub(super) count: u64,
    }
    #[derive(Clone, Copy, Persistent)]
    #[persistent(transparent)]
    pub(super) struct MemoryHandle {
        pub(super) inner: ModuleRef<Child>,
    }
}
use v1::{Child, MemoryHandle};
#[derive(Persistent)]
struct Root {
    first: Option<MemoryHandle>,
    second: Option<MemoryHandle>,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}
#[derive(Bindings)]
struct Counter {
    memory: Memory<v1::Child>,
    #[binding(value)]
    identity: Rc<Cell<u64>>,
}
#[derive(Bindings)]
struct Dependent {
    memory: cdk_rsx_store::binding::Memory<v1::Child>,
    counter: Rc<Counter>,
    #[binding(value)]
    config: String,
    // Prove cfg-disabled dependencies do not enter the generated constructor.
    #[cfg(any())]
    absent: TypeThatDoesNotExist,
}
impl<A: Access> CounterView<'_, A> {
    fn count(&self) -> Result<u64> {
        self.identity().set(self.identity().get() + 1);
        self.memory.count()
    }
}
impl<A: MutAccess> CounterView<'_, A> {
    fn increment(&self) -> Result<()> {
        self.memory.edit(|m| {
            m.count += 1;
            Ok(())
        })
    }
}
#[derive(Bindings)]
struct Services {
    root: Module<Root>,
    one: Rc<Counter>,
    two: Rc<Counter>,
}
type Backing = HybridMemory<VecMemory, VecMemory>;
fn setup() -> Result<(Store<Backing>, Actor<Root, Services>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        let child = MemoryHandle {
            inner: ModuleRef::new_in(tx, Storage::Stable, |_| Ok(Child { count: 1 }))?,
        };
        Ok(Root {
            first: Some(child),
            second: Some(child),
        })
    })?;
    let actor = Actor::bind(&store, root, |root, m| {
        let one = Rc::new(Counter::bind(m.first.unwrap(), Rc::new(Cell::new(0))));
        Ok(Services {
            root,
            two: one.clone(),
            one,
        })
    })?;
    Ok((store, actor))
}
#[test]
fn shared_service_identity_and_pure_child_rejection() -> Result<()> {
    let (mut store, actor) = setup()?;
    assert!(Rc::ptr_eq(&actor.bindings().one, &actor.bindings().two));
    actor.update(&mut store, |s| {
        s.one().increment()?;
        assert_eq!(s.two().count()?, 2);
        assert_eq!(
            s.one().memory.edit::<()>(|m| {
                m.count = 999;
                Err(Error::Capacity)
            }),
            Err(Error::Capacity)
        );
        assert_eq!(s.two().count()?, 2);
        Ok(())
    })?;
    assert_eq!(actor.bindings().one.identity.get(), 2);
    assert_eq!(actor.read(&store, |s| s.one().count())?, 2);
    Ok(())
}
#[test]
fn generated_constructor_keeps_injected_dependency_and_configuration() -> Result<()> {
    let (mut store, actor) = setup()?;
    let counter = actor.bindings().one.clone();
    let handle = actor.read(&store, |s| Ok(s.root().get()?.first.unwrap()))?;
    let service = Dependent::bind(handle, counter.clone(), "shared".into());
    assert!(Rc::ptr_eq(&service.counter, &counter));
    actor.update(&mut store, |s| {
        let dependent = s.root().service(&service);
        assert_eq!(dependent.config(), "shared");
        dependent.counter().increment()?;
        assert_eq!(dependent.memory.get()?.count, 2);
        assert_eq!(dependent.counter().count()?, 2);
        Ok(())
    })?;
    assert_eq!(counter.identity.get(), 1);
    Ok(())
}
#[test]
fn moving_handles_preserves_identity_but_transient_services_do_not_pin() -> Result<()> {
    let (mut store, actor) = setup()?;
    actor.update(&mut store, |s| {
        s.root().edit(|m| {
            m.first = None;
            Ok(())
        })
    })?;
    // Second persisted alias still retains it.
    actor.update(&mut store, |s| s.one().increment())?;
    actor.update(&mut store, |s| {
        let handle = s.root().edit(|m| Ok(m.second.take()))?;
        s.two().increment()?; // usable while detached in this scope
        s.root().edit(|m| {
            m.first = handle;
            Ok(())
        })
    })?;
    assert_eq!(actor.read(&store, |s| s.one().count())?, 3);
    actor.update(&mut store, |s| {
        s.root().edit(|m| {
            m.first = None;
            Ok(())
        })
    })?;
    assert!(actor.read(&store, |s| s.one().count()).is_err()); // captured Rc cannot pin
    Ok(())
}
#[test]
fn construct_return_use_and_attach_across_distinct_operations() -> Result<()> {
    let (mut store, actor) = setup()?;
    actor.update(&mut store, |s| {
        let handle = s.root().create(|tx| {
            Ok(MemoryHandle {
                inner: ModuleRef::new(tx, |_| Ok(Child { count: 40 }))?,
            })
        })?;
        let service = Counter::bind(handle, Rc::new(Cell::new(0)));
        s.root().service(&service).increment()?;
        s.root().edit(|m| {
            m.first = Some(handle);
            Ok(())
        })?;
        assert_eq!(s.root().service(&service).count()?, 41);
        Ok(())
    })?;
    actor.read(&store, |s| {
        let handle = s.root().get()?.first.unwrap();
        let service = Counter::bind(handle, Rc::new(Cell::new(0)));
        assert_eq!(s.root().service(&service).count()?, 41);
        Ok(())
    })
}
#[test]
fn opaque_codec_is_identical_and_visits_its_child() -> Result<()> {
    let (store, actor) = setup()?;
    let wrapper = actor.read(&store, |s| Ok(s.root().get()?.first.unwrap()))?;
    assert_eq!(MemoryHandle::CONTRACT, ModuleRef::<Child>::CONTRACT);
    assert_eq!(
        cdk_rsx_store::codec::to_bytes(&wrapper)?,
        cdk_rsx_store::codec::to_bytes(&wrapper.inner)?
    );
    let mut edges = Vec::new();
    wrapper.visit_references(&mut |id| edges.push(id));
    assert_eq!(edges.len(), 1);
    Ok(())
}
#[test]
fn nested_access_inside_edit_rejected_before_snapshot_writeback() -> Result<()> {
    let (mut store, actor) = setup()?;
    let before = store.into_memory();
    store = Store::open(before.clone())?;
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        actor.update(&mut store, |s| {
            s.one().memory.edit(|m| {
                m.count = 99;
                s.two().increment()
            })
        })
    }));
    assert!(panic.is_err());
    // The IC supplies this image restoration on trap; Store owns no journal.
    store = Store::open(before)?;
    assert_eq!(actor.read(&store, |s| s.one().count())?, 1);
    Ok(())
}

#[derive(Persistent)]
struct NextRoot {
    first: Option<MemoryHandle>,
    second: Option<MemoryHandle>,
    added: u64,
}
impl MemoryContract for NextRoot {
    const VERSION: u32 = 2;
}

#[test]
fn bound_actor_admission_rejects_frozen_and_replaced_catalogs() -> Result<()> {
    use cdk_rsx_store::module::{Migration, Step, WorkBudget};
    let (mut store, actor) = setup()?;
    let root = actor.bindings().root;
    let job = Migration::<Root, NextRoot>::begin(&root, &mut store, [91; 32], |_, old| {
        Ok(NextRoot {
            first: old.first,
            second: old.second,
            added: 42,
        })
    })?;
    assert_eq!(actor.read(&store, |_| Ok(())), Err(Error::Busy));
    assert!(matches!(
        Actor::bind(&store, root, |root, _| Ok(root)),
        Err(Error::Busy)
    ));
    job.step(&mut store, WorkBudget::new(1, 1024), |_, _, _, _, _| {
        Ok(Step::Done)
    })?;
    job.validate_step(&mut store, WorkBudget::new(1, 1024), |_, _, _, _, _| {
        Ok(Step::Done)
    })?;
    job.activate(&mut store)?;
    assert_eq!(actor.read(&store, |_| Ok(())), Err(Error::StaleHandle));
    Ok(())
}

#[test]
fn bound_actor_admission_remains_store_specific() -> Result<()> {
    let (_, actor) = setup()?;
    let (other, _) = setup()?;
    assert_eq!(actor.read(&other, |_| Ok(())), Err(Error::WrongStore));
    Ok(())
}
