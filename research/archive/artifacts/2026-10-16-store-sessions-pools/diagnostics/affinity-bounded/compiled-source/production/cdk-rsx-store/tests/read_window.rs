//! Window admission, byte budgets, and lending/copying share the same contract.
use cdk_rsx_store::storage::{BlockWrite, read_block_with, read_window_into};
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::RefCell;
use std::rc::Rc;

const OWNER: OwnerId = OwnerId(1_451);

#[derive(Default, Clone, Debug, PartialEq, Eq)]
struct Traffic {
    reads: usize,
    windows: Vec<usize>,
}

struct Observed<const LEND: bool> {
    memory: VecMemory,
    traffic: Rc<RefCell<Traffic>>,
}
impl<const LEND: bool> Memory for Observed<LEND> {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.memory.grow_to(len)
    }
    fn read(&self, offset: u64, bytes: &mut [u8]) -> Result<()> {
        self.traffic.borrow_mut().reads += 1;
        self.memory.read(offset, bytes)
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
        self.traffic.borrow_mut().windows.push(len);
        if LEND {
            self.memory.with_bytes(offset, len, scratch, |bytes| {
                let start = usize::try_from(offset).unwrap();
                assert_eq!(bytes.as_ptr(), self.memory.as_bytes()[start..].as_ptr());
                f(bytes)
            })
        } else {
            scratch.resize(len, 0);
            self.read(offset, scratch)?;
            f(scratch)
        }
    }
}
type Backing = HybridMemory<Observed<true>, Observed<false>>;

fn setup(
    storage: Storage,
) -> Result<(
    Store<Backing>,
    ResourceId,
    [BlockId; 2],
    Rc<RefCell<Traffic>>,
)> {
    let traffic = Rc::new(RefCell::new(Traffic::default()));
    let retained = Observed {
        memory: VecMemory::new(),
        traffic: traffic.clone(),
    };
    let stable = Observed {
        memory: VecMemory::new(),
        traffic: traffic.clone(),
    };
    let mut store = Store::format(HybridMemory::new(retained, stable))?;
    let (id, blocks) = store.write(OWNER, |write| {
        write.with_storage(storage, |write| {
            let id = write.create(123, 456)?;
            let first = write.alloc(id, 128)?;
            let second = write.alloc(id, 128)?;
            write.write_blocks(
                id,
                &[
                    BlockWrite {
                        block: first,
                        offset: 0,
                        data: &[7; 128],
                    },
                    BlockWrite {
                        block: second,
                        offset: 0,
                        data: &[9; 128],
                    },
                ],
                None,
            )?;
            Ok((id, [first, second]))
        })
    })?;
    Ok((store, id, blocks, traffic))
}

#[test]
fn budget_and_allocation_bounds_reject_before_payload_access() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (store, id, [first, _], traffic) = setup(storage)?;
        store.read(OWNER, |read| {
            let before = traffic.borrow().clone();
            let mut output = vec![111];
            let capacity = output.capacity();
            assert_eq!(
                read_window_into(read, id, first, 0, 65, 64, &mut output),
                Err(Error::Capacity)
            );
            assert_eq!(
                *traffic.borrow(),
                before,
                "budget rejection touched backing memory"
            );

            assert_eq!(output, [111]);
            assert_eq!(output.capacity(), capacity);
            read.block_len(id, first)?;
            let before = traffic.borrow().clone();
            assert_eq!(
                read_window_into(read, id, first, 127, 2, 64, &mut output),
                Err(Error::Bounds)
            );
            assert_eq!(
                read_window_into(read, id, first, u64::MAX, 2, 64, &mut output),
                Err(Error::Bounds)
            );
            assert_eq!(
                *traffic.borrow(),
                before,
                "range rejection entered a payload window"
            );
            assert!(output.is_empty());
            *traffic.borrow_mut() = Traffic::default();
            read_window_into(read, id, first, 17, 32, 64, &mut output)?;
            assert_eq!(output, [7; 32]);
            assert_eq!(traffic.borrow().reads, 1);
            assert!(
                traffic.borrow().windows.is_empty(),
                "owned output took an extra scratch path"
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn nested_immutable_windows_keep_outer_bytes_and_read_only_requested_ranges() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (store, id, [first, second], traffic) = setup(storage)?;
        store.read(OWNER, |read| {
            read.block_len(id, first)?;
            read.block_len(id, second)?;
            *traffic.borrow_mut() = Traffic::default();
            let total = read_block_with(read, id, first, 17, 8, |outer| {
                assert_eq!(outer, &[7; 8]);
                let inner = read_block_with(read, id, second, 65, 16, |inner| {
                    assert_eq!(inner, &[9; 16]);
                    Ok(inner.iter().map(|n| *n as u64).sum::<u64>())
                })?;
                assert_eq!(outer, &[7; 8]);
                Ok(inner + outer.iter().map(|n| *n as u64).sum::<u64>())
            })?;
            assert_eq!(total, 200);
            assert_eq!(traffic.borrow().windows, [8, 16]);
            assert_eq!(
                traffic.borrow().reads,
                if storage == Storage::Stable { 2 } else { 0 }
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn window_does_not_relax_owner_identity_or_free_reuse_checks() -> Result<()> {
    for storage in [Storage::Retained, Storage::Stable] {
        let (mut store, id, [first, _], _) = setup(storage)?;
        assert_eq!(
            store.read(OwnerId(OWNER.0 + 1), |read| {
                read_window_into(read, id, first, 0, 8, 32, &mut Vec::new())
            }),
            Err(Error::WrongOwner)
        );

        let (other, _, _, _) = setup(storage)?;
        assert_eq!(
            other.read(OWNER, |read| {
                read_window_into(read, id, first, 0, 8, 32, &mut Vec::new())
            }),
            Err(Error::WrongStore)
        );

        store.write(OWNER, |write| {
            write.free(id, first)?;
            let replacement = write.alloc(id, 128)?;
            assert_ne!(replacement, first);
            Ok(())
        })?;
        assert_eq!(
            store.read(OWNER, |read| {
                read_window_into(read, id, first, 0, 8, 32, &mut Vec::new())
            }),
            Err(Error::StaleHandle)
        );
    }
    Ok(())
}
