//! Qualification of collection ownership in a separately composed module.
pub mod memory;
mod qualification;
use crate::api::RecordsSnapshot;
use cdk_rsx_collections::hylix::{self, Blob, Shared, ownership, transform};
use cdk_rsx_engine_hylix::Codec;
use cdk_rsx_store::{Access, ModuleRef, Result, Scope, hylix::binding};
use memory::current as Mem;

pub struct Records {
    memory: binding::Memory<Mem::Memory>,
}
impl Records {
    pub(crate) fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: binding::Memory::bind(reference, &Mem::KEY),
        }
    }
    pub(crate) fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            memory: self.memory.view(access),
        }
    }
}
pub struct View<'a, A: Access> {
    memory: binding::MemoryView<'a, A, Mem::Memory>,
}
impl<A: Access> View<'_, A> {
    pub fn summary(&self) -> Result<crate::api::RecordsSummary> {
        let data = self.memory.read()?;
        let mut carrier = cdk_rsx_engine_hylix::encode(&data.entries);
        carrier.extend_from_slice(&cdk_rsx_engine_hylix::encode(&data.pending));
        carrier.extend_from_slice(&cdk_rsx_engine_hylix::encode(&data.watch));
        #[cfg(feature = "v2")]
        let version = data.version;
        #[cfg(not(feature = "v2"))]
        let version = 1;
        Ok(crate::api::RecordsSummary {
            entries: data.entries.len() as u64,
            pending: data.pending.len() as u64,
            edits: data.edits,
            version,
            watch: *data.watch.read().read(),
            carrier,
        })
    }

    pub fn snapshot(&self) -> Result<RecordsSnapshot> {
        let data = self.memory.read()?;
        let mut keys = Vec::new();
        let mut values = Vec::new();
        let mut owners = Vec::new();
        for (key, value) in data.entries.iter() {
            keys.push(*key);
            values.push(value.value.read().to_transient());
            owners.push(value.value.strong_count());
        }
        let mut queue = Vec::new();
        let mut queue_owners = Vec::new();
        for value in data.pending.iter() {
            queue.push(value.read().to_transient());
            queue_owners.push(value.strong_count());
        }
        let mut carrier = cdk_rsx_engine_hylix::encode(&data.entries);
        carrier.extend_from_slice(&cdk_rsx_engine_hylix::encode(&data.pending));
        carrier.extend_from_slice(&cdk_rsx_engine_hylix::encode(&data.watch));
        #[cfg(feature = "v2")]
        let version = data.version;
        #[cfg(not(feature = "v2"))]
        let version = 1;
        Ok(RecordsSnapshot {
            keys,
            values,
            owners,
            queue,
            queue_owners,
            carrier,
            edits: data.edits,
            version,
            watch: *data.watch.read().read(),
            watch_owners: data.watch.strong_count(),
        })
    }
    pub fn get(&self, key: u64) -> Result<Option<Vec<u8>>> {
        let data = self.memory.read()?;
        Ok(data
            .entries
            .get(&key)
            .map(|value| value.value.read().to_transient()))
    }
}
impl View<'_, Scope<'_>> {
    pub fn seed(&self, start: u64, count: u64) -> Result<()> {
        assert!(count <= 512 && start.checked_add(count).is_some());
        let mut data = self.memory.write()?;
        ownership::scope(|owners| {
            // Abandoning a newly constructed owner must reclaim it before KEEP.
            let _unused = owners.blob(b"unused temporary owner").shared().cell();
            for key in start..start + count {
                let value = owners.blob(&[key as u8; 24]).shared();
                owners.push_back(&mut data.pending, owners.share(&value));
                owners.insert(
                    &mut data.entries,
                    owners.plain(key),
                    Mem::Row::from_owned_fields(owners, Mem::RowFields { value }),
                );
                data.edits += 1;
            }
        });
        *data.watch.read().edit() += count;
        Ok(())
    }
    pub fn pop(&self, count: u64) -> Result<Vec<Vec<u8>>> {
        assert!(count <= 512);
        let mut data = self.memory.write()?;
        let mut values = Vec::new();
        ownership::scope(|owners| {
            for _ in 0..count {
                let Some(value) = owners.pop_front(&mut data.pending) else {
                    break;
                };
                values.push(value.read().to_transient());
                data.edits += 1;
            }
        });
        Ok(values)
    }
    pub fn replace(&self, key: u64, bytes: Vec<u8>) -> Result<()> {
        assert!(bytes.len() <= 1024);
        let mut data = self.memory.write()?;
        ownership::scope(|owners| {
            owners.insert(
                &mut data.entries,
                owners.plain(key),
                Mem::Row::from_owned_fields(
                    owners,
                    Mem::RowFields {
                        value: owners.blob(&bytes).shared(),
                    },
                ),
            );
        });
        data.edits += 1;
        Ok(())
    }
    pub fn move_to_queue(&self, key: u64) -> Result<bool> {
        let mut data = self.memory.write()?;
        let moved = ownership::scope(|owners| {
            let Some(value) = owners.remove(&mut data.entries, &key) else {
                return false;
            };
            let Mem::RowFields { value } = Mem::Row::split_owned(value);
            owners.push_back(&mut data.pending, value);
            true
        });
        if moved {
            data.edits += 1;
        }
        Ok(moved)
    }
    pub fn remove(&self, key: u64) -> Result<bool> {
        let mut data = self.memory.write()?;
        let removed = ownership::scope(|owners| owners.remove(&mut data.entries, &key).is_some());
        if removed {
            data.edits += 1;
        }
        Ok(removed)
    }
    pub fn clear(&self) -> Result<()> {
        let mut data = self.memory.write()?;
        ownership::scope(|owners| {
            owners.take(&mut data.entries);
            owners.take(&mut data.pending);
        });
        data.edits += 1;
        Ok(())
    }

    pub(crate) fn forget_cell_guard(&self) -> Result<()> {
        let data = self.memory.read()?;
        let cell = data.watch.read();
        let mut guard = cell.edit();
        *guard += 999;
        std::mem::forget(guard);
        Ok(())
    }

    pub fn set_watch(&self, value: u64) -> Result<()> {
        let data = self.memory.read()?;
        *data.watch.read().edit() = value;
        Ok(())
    }

    pub(crate) fn forget_map_guard(&self, key: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        let mut row = data
            .entries
            .get_mut(&key)
            .expect("qualification row exists");
        hylix::replace(
            &mut *row,
            Mem::Row {
                value: Shared::new(Blob::from_slice(b"unpublished")),
            },
        );
        std::mem::forget(row);
        Ok(())
    }

    pub(crate) fn forget_owner(&self) -> Result<()> {
        ownership::scope(|owners| std::mem::forget(owners.blob(b"unpublished temporary")));
        Ok(())
    }

    pub fn compact(&self) -> Result<()> {
        let mut data = self.memory.write()?;
        ownership::scope(|owners| {
            transform::values(owners, owners.take(&mut data.entries), |value| {
                Mem::Row::from_owned_fields(owners, Mem::Row::split_owned(value))
            })
            .replace(&mut data.entries);
        });
        data.edits += 1;
        Ok(())
    }

    pub fn touch(&self, key: u64) -> Result<bool> {
        let mut data = self.memory.write()?;
        {
            let Some(row) = data.entries.get_mut(&key) else {
                return Ok(false);
            };
            assert!(row.value.strong_count() > 0);
        }
        if let Some(row) = data.pending.front_mut() {
            assert!(row.strong_count() > 0);
        }
        Ok(true)
    }
}

const _: () = {
    // These fixed headers contain no serialized collection contents.
    assert!(<Mem::Row as Codec>::SIZE == <Shared<Blob> as Codec>::SIZE);
    assert!(<cdk_rsx_collections::hylix::Map<u64, Mem::Row> as Codec>::SIZE == 24);
    assert!(<cdk_rsx_collections::hylix::Queue<Shared<Blob>> as Codec>::SIZE == 40);
};

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_platform::memory::VecMemory;

    #[test]
    fn wrapped_operations_and_compaction_preserve_payloads_and_shared_edges() -> Result<()> {
        let arena = cdk_rsx_engine_hylix::Arena::format(VecMemory::new(), [53; 32]).unwrap();
        let store = cdk_rsx_store::Store::default().with_hylix(arena)?;
        let actor = store.install(&Mem::KEY, memory::new)?;
        let records = Records::bind(actor.root());
        actor.with(|scope, _| records.view(scope).seed(0, 96))?;
        let before = actor.read(|scope, _| records.view(scope).snapshot())?;
        assert_eq!(before.owners, vec![2; 96]);
        actor.with(|scope, _| records.view(scope).compact())?;
        let after = actor.read(|scope, _| records.view(scope).snapshot())?;
        assert_eq!(after.keys, before.keys);
        assert_eq!(after.values, before.values);
        assert_eq!(after.owners, before.owners);
        assert_eq!(after.queue, before.queue);
        assert_eq!(after.queue_owners, before.queue_owners);
        assert_eq!(after.watch, before.watch);
        assert_eq!(after.watch_owners, before.watch_owners);
        assert_eq!(after.edits, before.edits + 1);
        assert_eq!(&after.carrier[24..], &before.carrier[24..]);
        actor.with(|scope, _| {
            let view = records.view(scope);
            view.replace(10, b"replacement".to_vec())?;
            assert!(view.move_to_queue(20)?);
            assert!(view.remove(30)?);
            assert!(!view.remove(1000)?);
            assert_eq!(
                view.pop(5)?,
                (0..5u8).map(|key| vec![key; 24]).collect::<Vec<_>>()
            );
            Ok(())
        })?;
        let after = actor.read(|scope, _| records.view(scope).snapshot())?;
        assert_eq!(
            after.values[after.keys.iter().position(|key| *key == 10).unwrap()],
            b"replacement"
        );
        assert_eq!(
            after.owners[after.keys.iter().position(|key| *key == 10).unwrap()],
            1
        );
        assert!(!after.keys.contains(&20) && !after.keys.contains(&30));
        actor.with(|scope, _| records.view(scope).clear())?;
        let empty = actor.read(|scope, _| records.view(scope).snapshot())?;
        assert!(empty.keys.is_empty() && empty.queue.is_empty());
        assert_eq!(empty.watch, 96);
        Ok(())
    }
}
