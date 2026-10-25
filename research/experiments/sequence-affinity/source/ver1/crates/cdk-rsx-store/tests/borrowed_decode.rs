//! Decode through the checked Store boundary on direct and copying backends.
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::{cell::Cell, map::Map, sequence::Deque};
use cdk_rsx_store::{
    Codec, Error, Memory, OwnerId, Result, Store, StoreRead, StoreWrite, VecMemory,
};
use std::{cell::Cell as Counter, rc::Rc};
const OWNER: OwnerId = OwnerId(123);
struct Backend {
    inner: VecMemory,
    borrowed: bool,
    lends: Rc<Counter<usize>>,
}
impl Memory for Backend {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.inner.grow_to(n)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, b: &[u8]) -> Result<()> {
        self.inner.write(offset, b)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if self.borrowed {
            self.lends.set(self.lends.get() + 1);
            self.inner.with_bytes(offset, len, scratch, f)
        } else {
            scratch.resize(len, 0);
            self.inner.read(offset, scratch)?;
            f(scratch)
        }
    }
}
#[test]
fn borrowed_and_fallback_reads_keep_owned_snapshots_and_checks() -> Result<()> {
    for borrowed in [false, true] {
        let lends = Rc::new(Counter::new(0));
        let mut store = Store::format(Backend {
            inner: VecMemory::new(),
            borrowed,
            lends: lends.clone(),
        })?;
        let (cell, map, inline, external, empty_cell, empty_map, boolean) =
            store.write(OWNER, |tx| {
                let cell = Cell::new(tx, BoundedString::<256>::new("before")?)?;
                let map = Map::<u64, BoundedString<256>>::new(tx)?;
                map.put(tx, 7, BoundedString::new("before")?)?;
                let inline = Deque::<BoundedString<32>>::new(tx)?;
                inline.push_back(tx, BoundedString::new("before")?)?;
                let external = Deque::<BoundedString<256>>::new(tx)?;
                external.push_back(tx, BoundedString::new("before")?)?;
                let empty_cell = Cell::new(tx, ())?;
                let empty_map = Map::<u64, ()>::new(tx)?;
                empty_map.put(tx, 1, ())?;
                let boolean = Cell::new(tx, false)?;
                Ok((cell, map, inline, external, empty_cell, empty_map, boolean))
            })?;
        lends.set(0);
        let snapshots = store.read(OWNER, |r| {
            let c = cell.get(r)?.into_string();
            assert_eq!(lends.get(), usize::from(borrowed));
            let before = lends.get();
            let m = map.get(r, &7)?.unwrap().into_string();
            // Map may lend both index and payload bytes. Check each operation's
            // route without coupling later assertions to its traversal depth.
            assert_eq!(lends.get() > before, borrowed);
            let before = lends.get();
            let i = inline.get(r, 0)?.unwrap().into_string();
            assert_eq!(lends.get() > before, borrowed);
            let before = lends.get();
            let e = external.get(r, 0)?.unwrap().into_string();
            assert_eq!(lends.get() > before, borrowed);
            assert_eq!(empty_cell.get(r)?, ());
            assert_eq!(empty_map.get(r, &1)?, Some(()));
            let b = r.meta(boolean.resource())?.root.unwrap();
            assert_eq!(
                cdk_rsx_store::storage::read_block_with(r, boolean.resource(), b, 1, 1, |_| Ok(())),
                Err(Error::Bounds)
            );
            Ok([c, m, i, e])
        })?;
        store.write(OWNER, |tx| {
            cell.set(tx, BoundedString::new("after")?)?;
            map.put(tx, 7, BoundedString::new("after")?)?;
            inline.pop_front(tx)?;
            inline.push_back(tx, BoundedString::new("after")?)?;
            external.pop_front(tx)?;
            external.push_back(tx, BoundedString::new("after")?)?;
            let b = tx.meta(boolean.resource())?.root.unwrap();
            tx.write_block(boolean.resource(), b, 0, &[2])?;
            Ok(())
        })?;
        assert!(snapshots.iter().all(|s| s == "before"));
        let store = Store::open(store.into_memory())?;
        store.read(OWNER, |r| {
            assert_eq!(cell.get(r)?.as_str(), "after");
            assert_eq!(map.get(r, &7)?.unwrap().as_str(), "after");
            assert_eq!(inline.get(r, 0)?.unwrap().as_str(), "after");
            assert_eq!(external.get(r, 0)?.unwrap().as_str(), "after");
            assert!(matches!(boolean.get(r), Err(Error::Codec(_))));
            Ok(())
        })?;
    }
    Ok(())
}
#[test]
fn reference_free_set_skips_old_decode_but_edit_decodes_once() -> Result<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DECODES: AtomicUsize = AtomicUsize::new(0);
    struct Counted(u64);
    impl Codec for Counted {
        const SCHEMA: u64 = 0x636f756e746564;
        const MAX_SIZE: usize = 8;
        const REFERENCE_DEPTH: Option<u32> = Some(0);
        fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
            self.0.encode(out)
        }
        fn decode(bytes: &[u8]) -> Result<Self> {
            DECODES.fetch_add(1, Ordering::SeqCst);
            Ok(Self(u64::decode(bytes)?))
        }
    }
    let mut store = Store::format(VecMemory::new())?;
    store.write(OWNER, |tx| {
        let cell = Cell::new(tx, Counted(1))?;
        DECODES.store(0, Ordering::SeqCst);
        cell.set(tx, Counted(2))?;
        assert_eq!(DECODES.load(Ordering::SeqCst), 0);
        cell.edit(tx, |v| {
            v.0 = 3;
            Ok(())
        })?;
        assert_eq!(DECODES.load(Ordering::SeqCst), 1);
        assert_eq!(cell.get(tx)?.0, 3);
        Ok(())
    })
}
