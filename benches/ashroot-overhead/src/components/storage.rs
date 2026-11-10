//! Prepared SDK primitives: no Ashroot storage, index or planner adapter.
#[cfg(feature = "hylix")]
use crate::model::Encoded;
use crate::model::{Id, Row};
#[cfg(feature = "minima")]
use cdk_rsx_ashroot::Error;
use cdk_rsx_ashroot::Result;

#[derive(Clone, Default)]
pub struct Resources {
    #[cfg(feature = "minima")]
    inner: Option<Minima>,
}
#[cfg(feature = "minima")]
#[derive(Clone)]
struct Minima {
    root: cdk_rsx_engine_minima::Root,
    storage: std::rc::Rc<std::cell::RefCell<dyn cdk_rsx_engine_minima::Storage>>,
    buffer: std::rc::Rc<std::cell::RefCell<cdk_rsx_engine_minima::NodeBuffer>>,
}
impl Resources {
    #[cfg(feature = "minima")]
    pub fn minima<T: cdk_rsx_engine_minima::Storage + 'static>(
        root: cdk_rsx_engine_minima::Root,
        storage: std::rc::Rc<std::cell::RefCell<T>>,
    ) -> Result<Self> {
        if !storage
            .try_borrow()
            .map_err(|_| Error::Resource)?
            .same_root(&root)
        {
            return Err(Error::Resource);
        }
        Ok(Self {
            inner: Some(Minima {
                root,
                storage,
                buffer: std::rc::Rc::new(std::cell::RefCell::new(
                    cdk_rsx_engine_minima::NodeBuffer::new(),
                )),
            }),
        })
    }
    #[cfg(feature = "minima")]
    pub fn with<T>(
        &self,
        run: impl FnOnce(
            &mut dyn cdk_rsx_engine_minima::Storage,
            &mut cdk_rsx_engine_minima::Workspace<'_>,
        ) -> Result<T>,
    ) -> Result<T> {
        let r = self.inner.as_ref().ok_or(Error::Resource)?;
        let mut storage = r.storage.try_borrow_mut().map_err(|_| Error::Resource)?;
        if !storage.same_root(&r.root) {
            return Err(Error::Resource);
        }
        let mut buffer = r.buffer.try_borrow_mut().map_err(|_| Error::Resource)?;
        run(&mut *storage, &mut buffer.workspace())
    }
}

#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub type Rows = cdk_rsx_collections::nyxus::Map<Id, Row>;
#[cfg(feature = "hylix")]
pub type Rows = cdk_rsx_collections::hylix::Map<Encoded<Id>, Row>;
#[cfg(feature = "minima")]
#[derive(cdk_rsx_engine_nyxus::NyxusData)]
pub struct Rows {
    pub slots: cdk_rsx_collections_minima::SlotArena<Row>,
    pub directory: cdk_rsx_collections::nyxus::Map<Id, (u64, u64)>,
}
#[cfg(not(feature = "hylix"))]
pub type Index<K> = cdk_rsx_collections::nyxus::Set<(K, Id)>;
#[cfg(feature = "hylix")]
pub type Index<K> = cdk_rsx_collections::hylix::Set<Encoded<(K, Id)>>;

pub fn rows(resources: &Resources) -> Result<Rows> {
    #[cfg(not(feature = "minima"))]
    {
        let _ = resources;
        Ok(Rows::new())
    }
    #[cfg(feature = "minima")]
    {
        resources.with(|storage, _| {
            Ok(Rows {
                slots: cdk_rsx_collections_minima::SlotArena::new(storage)
                    .map_err(|_| Error::Resource)?,
                directory: cdk_rsx_collections::nyxus::Map::new(),
            })
        })
    }
}
pub fn len(rows: &Rows) -> usize {
    #[cfg(not(feature = "minima"))]
    {
        rows.len()
    }
    #[cfg(feature = "minima")]
    {
        rows.directory.len()
    }
}
/// Fresh-key primitive. Minima retains its vacant directory entry across the
/// slot allocation, avoiding a second directory search.
pub fn insert(rows: &mut Rows, id: Id, row: Row, resources: &Resources) -> Result<()> {
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        assert!(
            rows.insert(id, row).is_none(),
            "component key must be fresh"
        );
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        assert!(
            rows.insert(Encoded(id), row).is_none(),
            "component key must be fresh"
        );
    }
    #[cfg(feature = "minima")]
    {
        use std::collections::btree_map::Entry;
        match rows.directory.entry(id) {
            Entry::Occupied(_) => panic!("component key must be fresh"),
            Entry::Vacant(entry) => {
                let slot = resources.with(|storage, workspace| {
                    rows.slots
                        .allocate(storage, &row, workspace)
                        .map_err(|_| Error::Resource)
                })?;
                entry.insert((slot.index(), slot.generation()));
            }
        }
    }
    Ok(())
}
pub fn page(
    rows: &Rows,
    after: Option<u64>,
    limit: u16,
    resources: &Resources,
) -> Result<Vec<(u64, crate::api::Row)>> {
    use core::ops::Bound::*;
    let range = (after.map_or(Unbounded, |id| Excluded(Id(id))), Unbounded);
    let mut result = Vec::new();
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = resources;
        result.extend(
            rows.range(range)
                .take(limit as usize)
                .map(|(id, row)| (id.0, row.output())),
        );
    }
    #[cfg(feature = "hylix")]
    {
        let _ = resources;
        result.extend(
            rows.range((range.0.map(Encoded), range.1.map(Encoded)))
                .take(limit as usize)
                .map(|(id, row)| (id.0.0, row.output())),
        );
    }
    #[cfg(feature = "minima")]
    {
        for (&id, &(index, generation)) in rows.directory.range(range).take(limit as usize) {
            let slot =
                cdk_rsx_collections_minima::SlotId::new(rows.slots.identity(), index, generation)
                    .map_err(|_| Error::Corrupt)?;
            let row = resources.with(|storage, workspace| {
                rows.slots
                    .get(storage, slot, workspace)
                    .map_err(|_| Error::Corrupt)?
                    .ok_or(Error::Corrupt)
            })?;
            result.push((id.0, row.output()));
        }
    }
    Ok(result)
}
pub fn index_insert<K: cdk_rsx_ashroot::Key>(index: &mut Index<K>, key: K, id: Id) {
    #[cfg(not(feature = "hylix"))]
    assert!(index.insert((key, id)), "component index key must be fresh");
    #[cfg(feature = "hylix")]
    assert!(
        index.insert(Encoded((key, id))),
        "component index key must be fresh"
    );
}
pub fn index_page<K: cdk_rsx_ashroot::Key>(
    index: &Index<K>,
    after: Option<(K, Id)>,
    limit: u16,
    mut format: impl FnMut(K) -> crate::api::Key,
) -> Vec<(crate::api::Key, u64)> {
    use core::ops::Bound::*;
    let range = (after.map_or(Unbounded, Excluded), Unbounded);
    #[cfg(not(feature = "hylix"))]
    {
        index
            .range(range)
            .take(limit as usize)
            .map(|&(key, id)| (format(key), id.0))
            .collect()
    }
    #[cfg(feature = "hylix")]
    {
        index
            .range((range.0.map(Encoded), range.1.map(Encoded)))
            .take(limit as usize)
            .map(|entry| (format(entry.0.0), entry.0.1.0))
            .collect()
    }
}
