//! Counts successful public backing-memory operations, including allocator and ownership reads.
//! Counts include copied reads and checked slice reads; these are logical byte
//! access requests, not IC instructions, copy volume or physical page counts.
use cdk_rsx_store::{Error, Memory, Result, Storage, StoreId, VecMemory};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub reads: u64,
    pub read_bytes: u64,
    pub writes: u64,
    pub write_bytes: u64,
    pub growths: u64,
    pub grown_bytes: u64,
}

#[derive(Clone, Default)]
pub struct Meter(Rc<Cell<Counts>>);
impl Meter {
    pub fn snapshot(&self) -> Counts {
        self.0.get()
    }
    pub fn reset(&self) {
        self.0.set(Counts::default());
    }
    fn update(&self, f: impl FnOnce(&mut Counts)) {
        let mut counts = self.0.get();
        f(&mut counts);
        self.0.set(counts);
    }
}

pub struct CountingMemory<M> {
    inner: M,
    meter: Meter,
}
impl CountingMemory<VecMemory> {
    pub fn new() -> (Self, Meter) {
        Self::wrap(VecMemory::new())
    }
}
impl<M> CountingMemory<M> {
    pub fn wrap(inner: M) -> (Self, Meter) {
        let meter = Meter::default();
        (
            Self {
                inner,
                meter: meter.clone(),
            },
            meter,
        )
    }
}
impl<M: Memory> Memory for CountingMemory<M> {
    fn abort(&self, error: Error) -> ! {
        self.inner.abort(error)
    }
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.inner.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        self.inner.expected_store_id()
    }
    fn validate_store_id(&self, id: StoreId) -> Result<()> {
        self.inner.validate_store_id(id)
    }
    fn supports_storage(&self, storage: Storage) -> bool {
        self.inner.supports_storage(storage)
    }
    fn storage_len(&self, storage: Storage) -> Result<u64> {
        self.inner.storage_len(storage)
    }
    fn grow_storage(&mut self, storage: Storage, new_len: u64) -> Result<()> {
        let old_len = self.inner.storage_len(storage)?;
        self.inner.grow_storage(storage, new_len)?;
        let grown = self.inner.storage_len(storage)? - old_len;
        if grown > 0 {
            self.meter.update(|s| {
                s.growths += 1;
                s.grown_bytes += grown;
            });
        }
        Ok(())
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        self.grow_storage(Storage::Retained, new_len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(offset, out)?;
        self.meter.update(|s| {
            s.reads += 1;
            s.read_bytes += out.len() as u64;
        });
        Ok(())
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.inner.with_bytes(offset, len, scratch, |bytes| {
            self.meter.update(|s| {
                s.reads += 1;
                s.read_bytes += bytes.len() as u64;
            });
            f(bytes)
        })
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.inner.write(offset, bytes)?;
        self.meter.update(|s| {
            s.writes += 1;
            s.write_bytes += bytes.len() as u64;
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_the_wrapped_backends_identity_authority() {
        struct DomainMemory(VecMemory);
        impl Memory for DomainMemory {
            fn fresh_store_id(&self) -> Result<StoreId> {
                Ok(StoreId::from_bytes([7; 16]))
            }
            fn expected_store_id(&self) -> Option<StoreId> {
                Some(StoreId::from_bytes([7; 16]))
            }
            fn len(&self) -> u64 {
                self.0.len()
            }
            fn grow_to(&mut self, length: u64) -> Result<()> {
                self.0.grow_to(length)
            }
            fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
                self.0.read(offset, out)
            }
            fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
                self.0.write(offset, bytes)
            }
        }
        let memory = CountingMemory {
            inner: DomainMemory(VecMemory::new()),
            meter: Meter::default(),
        };
        assert_eq!(
            memory.expected_store_id(),
            Some(StoreId::from_bytes([7; 16]))
        );
        let store = cdk_rsx_store::Store::format(memory).unwrap();
        assert_eq!(store.store_id(), StoreId::from_bytes([7; 16]));
        assert_eq!(
            cdk_rsx_store::Store::open(store.into_memory())
                .unwrap()
                .store_id(),
            StoreId::from_bytes([7; 16])
        );
    }

    #[test]
    fn wrapper_preserves_composite_storage_and_nonempty_checks() {
        use cdk_rsx_store::{Error, HybridMemory, Store, StoreWrite};

        let mut stable = VecMemory::new();
        stable.grow_to(1).unwrap();
        let (memory, _) = CountingMemory::wrap(HybridMemory::new(VecMemory::new(), stable));
        assert_eq!(memory.len(), 0);
        assert!(!memory.is_empty());
        assert!(Store::format(memory).is_err());

        let (memory, meter) =
            CountingMemory::wrap(HybridMemory::new(VecMemory::new(), VecMemory::new()));
        assert!(memory.supports_storage(Storage::Stable));
        let mut store = Store::format(memory).unwrap();
        meter.reset();
        let cell = store
            .write(cdk_rsx_store::OwnerId(1), |tx| {
                tx.with_storage(Storage::Stable, |tx| {
                    cdk_rsx_store::collections::cell::Cell::new(tx, 7_u64)
                })
            })
            .unwrap();
        assert!(meter.snapshot().growths > 0);
        let store = Store::open(store.into_memory()).unwrap();
        assert_eq!(
            store.read(cdk_rsx_store::OwnerId(1), |read| cell.get(read)),
            Ok(7)
        );
        // A composite wrapper must validate every bound host domain, even when
        // its retained side does not itself demand an expected identity.
        struct RejectIdentity(VecMemory);
        impl Memory for RejectIdentity {
            fn validate_store_id(&self, _id: StoreId) -> Result<()> {
                Err(Error::WrongStore)
            }
            fn len(&self) -> u64 {
                self.0.len()
            }
            fn grow_to(&mut self, len: u64) -> Result<()> {
                self.0.grow_to(len)
            }
            fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
                self.0.read(offset, out)
            }
            fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
                self.0.write(offset, bytes)
            }
        }
        let (memory, _) = CountingMemory::wrap(HybridMemory::new(
            VecMemory::new(),
            RejectIdentity(VecMemory::new()),
        ));
        assert_eq!(
            memory.validate_store_id(StoreId::from_bytes([7; 16])),
            Err(Error::WrongStore)
        );
    }

    #[test]
    fn counts_ranges_and_rejects_failed_operations() {
        let (mut memory, meter) = CountingMemory::new();
        memory.grow_to(32).unwrap();
        memory.grow_to(16).unwrap();
        memory.write(4, &[1, 2, 3]).unwrap();
        let mut out = [0; 3];
        memory.read(4, &mut out).unwrap();
        assert_eq!(out, [1, 2, 3]);
        assert!(memory.write(31, &[1, 2]).is_err());
        assert_eq!(
            meter.snapshot(),
            Counts {
                reads: 1,
                read_bytes: 3,
                writes: 1,
                write_bytes: 3,
                growths: 1,
                grown_bytes: 32
            }
        );
        meter.reset();
        assert_eq!(meter.snapshot(), Counts::default());
    }

    #[test]
    fn forwards_lending_without_falling_back_to_copied_reads() {
        struct LendingOnly(VecMemory);
        impl Memory for LendingOnly {
            fn len(&self) -> u64 {
                self.0.len()
            }
            fn grow_to(&mut self, length: u64) -> Result<()> {
                self.0.grow_to(length)
            }
            fn read(&self, _: u64, _: &mut [u8]) -> Result<()> {
                panic!("the wrapper must preserve the backend lending path")
            }
            fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
                self.0.write(offset, bytes)
            }
            fn with_bytes<T>(
                &self,
                offset: u64,
                len: usize,
                scratch: &mut Vec<u8>,
                f: impl FnOnce(&[u8]) -> Result<T>,
            ) -> Result<T> {
                self.0.with_bytes(offset, len, scratch, f)
            }
        }

        let (mut memory, meter) = CountingMemory::wrap(LendingOnly(VecMemory::new()));
        memory.grow_to(16).unwrap();
        memory.write(3, &[2, 4, 6]).unwrap();
        meter.reset();
        let mut scratch = Vec::new();
        assert_eq!(
            memory.with_bytes(3, 3, &mut scratch, |bytes| Ok(bytes.iter().sum::<u8>())),
            Ok(12)
        );
        assert!(
            scratch.is_empty(),
            "a direct lend must not allocate scratch"
        );
        assert_eq!(meter.snapshot().reads, 1);
        assert_eq!(meter.snapshot().read_bytes, 3);
    }
}
