//! A cold bounded read admits header + payload in one backing operation.
use cdk_rsx_store::storage::read_bounded_block_with;
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::RefCell;
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(17_017);
type Windows = Rc<RefCell<Vec<(u64, usize)>>>;
struct Observed<const COPY: bool> {
    memory: VecMemory,
    windows: Windows,
}
impl<const COPY: bool> Memory for Observed<COPY> {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.memory.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.memory.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.windows.borrow_mut().push((offset, len));
        if COPY {
            scratch.resize(len, 0);
            self.memory.read(offset, scratch)?;
            f(scratch)
        } else {
            self.memory.with_bytes(offset, len, scratch, f)
        }
    }
}

fn exercise(
    read: &impl StoreRead,
    id: ResourceId,
    other: ResourceId,
    blocks: [BlockId; 2],
    windows: &Windows,
    storage: Storage,
) -> Result<()> {
    let [first, second] = blocks;
    windows.borrow_mut().clear();
    read_bounded_block_with(read, id, first, 0, 128, |outer| {
        assert_eq!(outer, &[7; 8]);
        read_bounded_block_with(read, id, second, 0, 64, |inner| {
            assert_eq!(inner, &[9; 16]);
            Ok(())
        })?;
        assert_eq!(
            outer, &[7; 8],
            "nested scratch must not replace outer bytes"
        );
        Ok(())
    })?;
    // The first two callbacks expose exact allocation lengths. Stable reads use
    // a larger private preflight; retained reads keep their exact windows. A later cached access reads just the actual payload.
    read_bounded_block_with(read, id, first, 0, 128, |bytes| {
        assert_eq!(bytes, &[7; 8]);
        Ok(())
    })?;
    assert_eq!(
        windows
            .borrow()
            .iter()
            .map(|(_, len)| *len)
            .collect::<Vec<_>>(),
        if storage == Storage::Stable {
            [192, 128, 8]
        } else {
            [8, 16, 8]
        }
    );
    let forged = BlockId {
        incarnation: first.incarnation + 1,
        ..first
    };
    assert_eq!(
        read_bounded_block_with::<()>(read, id, forged, 0, 128, |_| {
            panic!("stale payload must not be exposed")
        }),
        Err(Error::StaleHandle)
    );
    assert_eq!(
        read_bounded_block_with::<()>(read, other, first, 0, 128, |_| {
            panic!("another resource's payload must not be exposed")
        }),
        Err(Error::WrongOwner)
    );
    Ok(())
}

#[test]
fn bounded_preflight_keeps_payload_authority_and_nested_borrows() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let windows = Windows::default();
        let mut store = Store::format(HybridMemory::new(
            Observed::<false> {
                memory: VecMemory::new(),
                windows: windows.clone(),
            },
            Observed::<true> {
                memory: VecMemory::new(),
                windows: windows.clone(),
            },
        ))?;
        let (id, other, blocks) = store.write(OWNER, |write| {
            write.with_storage(storage, |write| {
                let id = write.create(17, 17)?;
                let other = write.create(17, 17)?;
                let first = write.alloc_initialized(id, 8, &[7; 8])?;
                let second = write.alloc_initialized(id, 16, &[9; 16])?;
                Ok((id, other, [first, second]))
            })
        })?;
        store.read(OWNER, |read| {
            exercise(read, id, other, blocks, &windows, storage)
        })?;
        store.write(OWNER, |write| {
            exercise(write, id, other, blocks, &windows, storage)
        })?;
        // An invalid cold length can copy only bounded private scratch and must
        // reject before invoking application code.
        store.read(OWNER, |read| {
            assert_eq!(
                read_bounded_block_with::<()>(read, id, blocks[0], 0, 4, |_| {
                    panic!("invalid allocation length must not reach callback")
                }),
                Err(Error::Corrupt("block allocation length"))
            );
            Ok(())
        })?;
    }
    Ok(())
}
