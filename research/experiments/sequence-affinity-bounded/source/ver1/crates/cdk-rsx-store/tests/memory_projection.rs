#![cfg(feature = "derive")]
use cdk_rsx_store::binding::{Access, Actor, Memory, MemoryField};
use cdk_rsx_store::codec::{BoundedBytes, BoundedString, Record, object};
use cdk_rsx_store::collections::map::Map;
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{
    Bindings, Codec, Error, HybridMemory, MemoryContract, Persistent, Result, Storage, Store,
    StoreRead, StoreWrite, VecMemory,
};

thread_local! { static DECODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
struct Counted(BoundedBytes<32_768>);
impl Codec for Counted {
    const SCHEMA: u64 = BoundedBytes::<32_768>::SCHEMA;
    const MAX_SIZE: usize = BoundedBytes::<32_768>::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        DECODES.with(|count| count.set(count.get() + 1));
        Ok(Self(BoundedBytes::decode(bytes)?))
    }
}
impl MemoryField for Counted {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct State {
        pub(super) entries: Map<u64, u64>,
        pub(super) name: BoundedString<64>,
        pub(super) unrelated: Counted,
    }
    #[derive(Clone, Copy, Persistent)]
    #[persistent(transparent)]
    pub(super) struct MemoryHandle {
        pub(super) inner: ModuleRef<State>,
    }
}
mod v2 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub(super) struct State {
        pub(super) entries: Map<u64, u64>,
        pub(super) name: BoundedString<64>,
        pub(super) unrelated: Counted,
    }
}
#[derive(Persistent)]
struct Root {
    child: v1::MemoryHandle,
}
impl MemoryContract for Root {
    const VERSION: u32 = 1;
}
#[derive(Bindings)]
struct Service {
    memory: Memory<v1::State>,
}
#[derive(Bindings)]
struct Services {
    root: Module<Root>,
    child: Service,
}
type Backing = HybridMemory<VecMemory, VecMemory>;
fn setup(
    storage: Storage,
) -> Result<(Store<Backing>, Actor<Root, Services>, ModuleRef<v1::State>)> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let root = Module::create(&mut store, |tx| {
        let inner = ModuleRef::new_in(tx, storage, |tx| {
            let entries = Map::new(tx)?;
            entries.put(tx, 1, 11)?;
            Ok(v1::State {
                entries,
                name: BoundedString::new("before")?,
                unrelated: Counted(BoundedBytes::new(vec![9; 32_768])?),
            })
        })?;
        Ok(Root {
            child: v1::MemoryHandle { inner },
        })
    })?;
    let saved = root.read(&store, |_, root| Ok(root.child.inner))?;
    let actor = Actor::bind(&store, root, |root, saved| {
        Ok(Services {
            root,
            child: Service::bind(saved.child),
        })
    })?;
    Ok((store, actor, saved))
}

#[test]
fn selected_field_avoids_other_value_decoding_and_observes_replacement() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, _) = setup(storage)?;
        DECODES.with(|count| count.set(0));
        let name = actor.read(&store, |app| {
            assert_eq!(app.child().memory.entries()?.get(&1)?, Some(11));
            app.child().memory.name()
        })?;
        assert_eq!(DECODES.with(|count| count.get()), 0);
        actor.update(&mut store, |app| {
            let memory = app.child().memory;
            let before = memory.entries()?;
            let replacement = memory.create(|tx| {
                let map = Map::new(tx)?;
                map.put(tx, 1, 22)?;
                Ok(map)
            })?;
            memory.edit(|state| {
                state.entries = replacement;
                state.name = BoundedString::new("after")?;
                Ok(())
            })?;
            assert_eq!(before.get(&1)?, Some(11));
            assert_eq!(memory.entries()?.get(&1)?, Some(22));
            Ok(())
        })?;
        assert_eq!(name.as_str(), "before");
        let backing = store.into_memory();
        store = Store::open(backing)?;
        assert_eq!(
            actor
                .read(&store, |app| app.child().memory.name())?
                .as_str(),
            "after"
        );
        assert_eq!(
            actor.read(&store, |app| app.child().memory.entries()?.get(&1))?,
            Some(22)
        );
    }
    Ok(())
}

#[test]
fn projections_enforce_exact_module_revision_and_current_object_framing() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, actor, saved) = setup(storage)?;
        let wrong = ModuleRef::<v2::State>::from_resource(saved.resource());
        assert_eq!(
            actor.read(&store, |app| {
                let bound = app.child().memory.service(&wrong);
                v2::StateView::__from_bound(bound).name()
            }),
            Err(Error::SchemaMismatch)
        );
        let owner = actor.bindings().root.owner();
        // Resolve the compiled layout in the contract's field order. Mixed
        // records have fixed slots and tail descriptors, not canonical TLV tags.
        let fields = v1::State::schema().fields;
        let layouts: Vec<_> = fields
            .iter()
            .map(|field| match field.name {
                "entries" => (Map::<u64, u64>::OBJECT_SIZE, Map::<u64, u64>::OBJECT_ALIGN),
                "name" => (
                    BoundedString::<64>::OBJECT_SIZE,
                    BoundedString::<64>::OBJECT_ALIGN,
                ),
                "unrelated" => (Counted::OBJECT_SIZE, Counted::OBJECT_ALIGN),
                _ => unreachable!("fixture's complete declared contract"),
            })
            .collect();
        let layout: object::ObjectLayout<3> = object::record_layout(layouts.try_into().unwrap());
        assert_eq!(layout.prefix, v1::State::OBJECT_PREFIX_SIZE);
        let name = layout.offsets[fields
            .iter()
            .position(|field| field.name == "name")
            .unwrap()];
        let unrelated = layout.offsets[fields
            .iter()
            .position(|field| field.name == "unrelated")
            .unwrap()];
        store.write(owner, |tx| {
            let meta = tx.meta(saved.resource())?;
            // A fixed bounded string starts with its actual byte length. Break
            // that selected field while preserving the module/schema metadata.
            tx.write_block(
                saved.resource(),
                meta.root.unwrap(),
                name as u64,
                &65u32.to_le_bytes(),
            )
        })?;
        assert!(matches!(
            actor.read(&store, |app| app.child().memory.name()),
            Err(Error::Codec(_))
        ));
        store.write(owner, |tx| {
            let block = tx.meta(saved.resource())?.root.unwrap();
            tx.write_block(saved.resource(), block, name as u64, &6u32.to_le_bytes())?;
            // Restore the fixed string, then point the dynamic tail into the
            // prefix. Whole/dynamic projections must reject this overlap.
            tx.write_block(
                saved.resource(),
                block,
                unrelated as u64,
                &0u32.to_le_bytes(),
            )
        })?;
        assert_eq!(
            actor
                .read(&store, |app| app.child().memory.name())?
                .as_str(),
            "before"
        );
        assert!(matches!(
            actor.read(&store, |app| app.child().memory.unrelated()),
            Err(Error::Codec(_))
        ));
    }
    Ok(())
}
