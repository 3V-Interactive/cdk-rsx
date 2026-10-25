//! Probe operations and read-only Store diagnostics stay with their owner.
use cdk_rsx_collections::Cell;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::codec::{BoundedBytes, to_bytes};
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{Bindings, Codec, Error, ResourceId, Result, Storage, Store, StoreRead};
mod clear;
mod hash_geometry;
mod hash_inline;
pub(crate) use clear::inspect_clear;
mod inline;
mod packed;
mod radix_links;
mod timing;
pub(crate) use timing::{timing_count, timing_payload_size};
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Probe {
    memory: Memory<Mem::Memory>,
}

pub(crate) struct Snapshot {
    state: Mem::Memory,
    len: u64,
    storage: Storage,
}

fn held(cell: Cell<u64>, encoded_size: u64, revision: u8) -> Result<Mem::Held> {
    if !matches!(encoded_size, 256 | 1024 | 1025 | 2048 | 2049) {
        return Err(Error::InvalidInput(
            "expected complete size 256, 1024, 1025, 2048 or 2049",
        ));
    }
    let overhead = 8 + 2 * ResourceId::MAX_SIZE + 2 * Cell::<u64>::MAX_SIZE;
    let value = Mem::Held {
        left: cell,
        right: cell,
        bytes: BoundedBytes::new(vec![revision; encoded_size as usize - overhead])?,
    };
    assert_eq!(
        8 + 2 * ResourceId::MAX_SIZE + to_bytes(&value)?.len(),
        encoded_size as usize
    );
    Ok(value)
}

pub(crate) fn pool_capacity(size: u64) -> u64 {
    if size <= 1024 {
        size.next_power_of_two().max(64)
    } else {
        0
    }
}

impl<A: Access> ProbeView<'_, A> {
    pub(crate) fn snapshot(&self) -> Result<Snapshot> {
        let state = self.memory.get()?;
        let data = self.memory.data()?;
        let len = data.len()?;
        match state.phase {
            0 | 3 => assert_eq!(len, 0),
            1 => assert_eq!(len, 1),
            2 => assert!((1..=2).contains(&len)),
            _ => return Err(Error::InvalidInput("unknown pooling phase")),
        }
        let id = if state.phase == 1 {
            ResourceId::decode(&state.a_id)?
        } else {
            state.spare.resource()
        };
        for entry in data.iter()? {
            let (key, value) = entry?;
            assert!(key == b"existing" || (state.phase == 2 && key == b"moved"));
            assert_eq!(value.left.resource(), id);
            assert_eq!(value.right.resource(), id);
            assert!(
                value
                    .bytes
                    .as_slice()
                    .iter()
                    .all(|byte| *byte == state.revision)
            );
            assert_eq!(
                8 + 2 * ResourceId::MAX_SIZE + to_bytes(&value)?.len(),
                state.encoded_size as usize
            );
        }
        Ok(Snapshot {
            state,
            len,
            storage: data.storage()?,
        })
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub fn prepare(&self) -> Result<()> {
        if self.memory.phase()? != 0 {
            return Err(Error::AlreadyExists);
        }
        let a = self.memory.create(|tx| Cell::new(tx, 11u64))?;
        let mut a_id = [0; 32];
        a.resource().encode_fixed(&mut a_id)?;
        self.memory.data()?.put(b"existing", held(a, 1025, 1)?)?;
        self.memory.edit(|state| {
            state.a_id = a_id;
            state.phase = 1;
            state.encoded_size = 1025;
            state.revision = 1;
            Ok(())
        })
    }

    pub fn replace(&self, encoded_size: u64, revision: u8) -> Result<u64> {
        let old = self.memory.get()?;
        if old.phase != 1 {
            return Err(Error::InvalidInput("replace requires original a value"));
        }
        let a = Cell::from_resource(ResourceId::decode(&old.a_id)?);
        self.memory
            .data()?
            .put(b"existing", held(a, encoded_size, revision)?)?;
        self.memory.edit(|state| {
            state.encoded_size = encoded_size;
            state.revision = revision;
            Ok(())
        })?;
        Ok(old.encoded_size)
    }

    pub fn transition(&self) -> Result<()> {
        let old = self.memory.get()?;
        if old.phase != 1 {
            return Err(Error::InvalidInput("transition requires original a value"));
        }
        let data = self.memory.data()?;
        data.put(b"existing", held(old.spare, 256, 10)?)?;
        data.put(b"new", held(old.spare, 256, 10)?)?;
        let moved = data.take(b"new")?.ok_or(Error::NotFound)?;
        data.put(b"moved", moved)?;
        self.memory.edit(|state| {
            state.phase = 2;
            state.encoded_size = 256;
            state.revision = 10;
            Ok(())
        })
    }

    pub fn clear(&self) -> Result<u64> {
        let data = self.memory.data()?;
        let removed = data.clear(1)?;
        assert!(removed <= 1);
        if data.is_empty()? {
            self.memory.edit(|state| {
                state.phase = 3;
                state.encoded_size = 0;
                state.revision = 0;
                Ok(())
            })?;
        }
        Ok(removed as u64)
    }

    pub fn reclaim(&self) -> Result<u64> {
        let work = self.memory.reclaim(13)?;
        assert!(work <= 13);
        Ok(work as u64)
    }

    pub fn hash_geometry(&self) -> Result<Vec<u64>> {
        self.memory.create(hash_geometry::run)
    }
}

/// Test-only read diagnostics. They neither mutate the Store nor add saved pins.
pub(crate) fn inspect<M: cdk_rsx_store::Memory>(
    store: &Store<M>,
    snapshot: Snapshot,
) -> Result<Vec<u64>> {
    let Snapshot {
        state,
        len,
        storage,
    } = snapshot;
    let owner = Module::<crate::root::memory::current::Memory>::open(store)?.owner();
    store.read(owner, |read| {
        let b_refs = read.inbound_refs(state.spare.resource())?;
        let b_value = state.spare.get(read)?;
        assert_eq!(b_value, 22);
        assert_eq!(read.storage(state.spare.resource())?, storage);
        assert_eq!(b_refs, 1 + if state.phase == 2 { 2 * len } else { 0 });
        let (a_refs, a_value) = if state.phase == 0 {
            (0, 0)
        } else {
            let a_id = ResourceId::decode(&state.a_id)?;
            let a = Cell::<u64>::from_resource(a_id);
            if state.phase == 1 {
                let refs = read.inbound_refs(a_id)?;
                let value = a.get(read)?;
                assert_eq!((refs, value), (2, 11));
                (refs, value)
            } else {
                assert!(matches!(
                    a.get(read),
                    Err(Error::Retired | Error::StaleHandle)
                ));
                assert!(matches!(
                    read.inbound_refs(a_id),
                    Err(Error::Retired | Error::StaleHandle)
                ));
                (0, 0)
            }
        };
        Ok(vec![
            u64::from(state.phase),
            len,
            state.encoded_size,
            u64::from(state.revision),
            a_refs,
            b_refs,
            a_value,
            b_value,
            u64::from(storage == Storage::Stable),
        ])
    })
}
