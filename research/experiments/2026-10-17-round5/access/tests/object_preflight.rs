//! Fixed-object projections retain their authority while combining cold reads.
use cdk_rsx_store::storage::ObjectType;
use cdk_rsx_store::{
    BlockId, Error, HybridMemory, Memory, OwnerId, ResourceId, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use std::{cell::RefCell, rc::Rc};

const OWNER: OwnerId = OwnerId(17_103);
const OBJECT: ObjectType = ObjectType {
    kind: 17_103,
    schema: 0x17103,
    size: 32,
};
const FIELD_OFFSET: usize = 9;
const FIELD_LEN: usize = 3;
const ORIGINAL: &[u8; 32] = b"012345678abcdefghijklmnopqrstuvw";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadKind {
    Copy,
    Window,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ReadEvent {
    storage: Storage,
    kind: ReadKind,
    offset: u64,
    len: usize,
}
type Trace = Rc<RefCell<Vec<ReadEvent>>>;

/// The stable side copies, while the retained side lends its native slice.
struct Observed<const COPY: bool> {
    inner: VecMemory,
    trace: Trace,
}
impl<const COPY: bool> Observed<COPY> {
    fn event(&self, kind: ReadKind, offset: u64, len: usize) {
        self.trace.borrow_mut().push(ReadEvent {
            storage: if COPY {
                Storage::Stable
            } else {
                Storage::Retained
            },
            kind,
            offset,
            len,
        });
    }
}
impl<const COPY: bool> Memory for Observed<COPY> {
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.event(ReadKind::Copy, offset, out.len());
        self.inner.read(offset, out)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.inner.write(offset, bytes)
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.event(ReadKind::Window, offset, len);
        if COPY {
            scratch.resize(len, 0);
            self.inner.read(offset, scratch)?;
            f(scratch)
        } else {
            self.inner.with_bytes(offset, len, scratch, f)
        }
    }
}
type Backing = HybridMemory<Observed<false>, Observed<true>>;

fn store() -> Result<(Store<Backing>, Trace)> {
    let trace = Trace::default();
    let memory = HybridMemory::new(
        Observed {
            inner: VecMemory::new(),
            trace: trace.clone(),
        },
        Observed {
            inner: VecMemory::new(),
            trace: trace.clone(),
        },
    );
    Ok((Store::format(memory)?, trace))
}

fn create(
    write: &mut impl StoreWrite,
    tier: Storage,
    capacity: u64,
    bytes: &[u8],
) -> Result<(ResourceId, BlockId)> {
    write.with_storage(tier, |write| {
        let id = write.create(OBJECT.kind, OBJECT.schema)?;
        let root = write.alloc_initialized(id, capacity, bytes)?;
        let mut meta = write.meta(id)?;
        meta.root = Some(root);
        meta.len = OBJECT.size as u64;
        write.set_meta(id, meta)?;
        Ok((id, root))
    })
}

fn field(read: &(impl StoreRead + ?Sized), id: ResourceId) -> Result<Vec<u8>> {
    let mut result = Vec::new();
    read.with_object_bytes(id, OBJECT, FIELD_OFFSET, FIELD_LEN, &mut |bytes| {
        assert_eq!(bytes.len(), FIELD_LEN);
        result.extend_from_slice(bytes);
        Ok(())
    })?;
    Ok(result)
}

fn check_windows(
    read: &(impl StoreRead + ?Sized),
    id: ResourceId,
    root: BlockId,
    tier: Storage,
    query: bool,
    trace: &Trace,
) -> Result<()> {
    let local_root = root.offset & !(1 << 63);
    let header = root.payload_address()? - root.offset;
    let narrow = ReadEvent {
        storage: tier,
        kind: ReadKind::Window,
        offset: local_root + header + FIELD_OFFSET as u64,
        len: FIELD_LEN,
    };
    trace.borrow_mut().clear();
    assert_eq!(field(read, id)?, b"abc");
    let cold = trace.borrow().clone();
    println!("cold object projection {tier:?}, immutable={query}: {cold:?}");
    let windows: Vec<_> = cold
        .iter()
        .copied()
        .filter(|e| e.kind == ReadKind::Window)
        .collect();
    if tier == Storage::Stable {
        assert_eq!(
            windows,
            [ReadEvent {
                storage: tier,
                kind: ReadKind::Window,
                offset: local_root,
                len: header as usize + FIELD_OFFSET + FIELD_LEN,
            }]
        );
        assert!(
            !cold.iter().any(|event| event.storage == tier
                && event.kind == ReadKind::Copy
                && event.offset >= local_root
                && event.offset < local_root + header),
            "cold stable admission must not copy its header separately"
        );
    } else {
        assert_eq!(windows, [narrow]);
    }
    trace.borrow_mut().clear();
    assert_eq!(field(read, id)?, b"abc");
    assert_eq!(
        *trace.borrow(),
        [narrow],
        "an admitted object reads just its selected field"
    );
    Ok(())
}

#[test]
fn cold_fixed_field_fuses_stable_admission_in_both_scopes_then_reads_narrowly() -> Result<()> {
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, trace) = store()?;
        // Logical layout is 32 bytes, but its allocation has room to grow.
        let (id, root) = store.write(OWNER, |write| create(write, tier, 96, ORIGINAL))?;
        store.read(OWNER, |read| {
            check_windows(read, id, root, tier, true, &trace)
        })?;
        store.write(OWNER, |write| {
            check_windows(write, id, root, tier, false, &trace)
        })?;
        // No scope-local admission survives opening a new Store instance.
        let mut store = Store::open(store.into_memory())?;
        store.write(OWNER, |write| {
            check_windows(write, id, root, tier, false, &trace)
        })?;
        store.read(OWNER, |read| {
            check_windows(read, id, root, tier, true, &trace)
        })?;
    }
    Ok(())
}

#[test]
fn distant_fields_use_bounded_header_and_narrow_payload_reads() -> Result<()> {
    const LARGE: ObjectType = ObjectType {
        size: 8192,
        ..OBJECT
    };
    const OFFSET: usize = 4096;
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, trace) = store()?;
        let (id, root) = store.write(OWNER, |write| {
            write.with_storage(tier, |write| {
                let id = write.create(LARGE.kind, LARGE.schema)?;
                let mut value = vec![0; LARGE.size];
                value[OFFSET..OFFSET + 3].copy_from_slice(b"far");
                let root = write.alloc_initialized(id, LARGE.size as u64, &value)?;
                let mut meta = write.meta(id)?;
                meta.root = Some(root);
                meta.len = LARGE.size as u64;
                write.set_meta(id, meta)?;
                Ok((id, root))
            })
        })?;
        let local_root = root.offset & !(1 << 63);
        let header = root.payload_address()? - root.offset;
        let narrow = ReadEvent {
            storage: tier,
            kind: ReadKind::Window,
            offset: local_root + header + OFFSET as u64,
            len: 3,
        };
        let check = |read: &dyn StoreRead| -> Result<()> {
            trace.borrow_mut().clear();
            read.with_object_bytes(id, LARGE, OFFSET, 3, &mut |bytes| {
                assert_eq!(bytes, b"far");
                Ok(())
            })?;
            let cold = trace.borrow().clone();
            println!("distant object projection {tier:?}: {cold:?}");
            assert!(cold.contains(&ReadEvent {
                storage: tier,
                kind: ReadKind::Copy,
                offset: local_root,
                len: header as usize,
            }));
            assert_eq!(
                cold.iter()
                    .copied()
                    .filter(|event| event.kind == ReadKind::Window)
                    .collect::<Vec<_>>(),
                [narrow],
                "a distant field must not prefetch its whole prefix or object"
            );
            trace.borrow_mut().clear();
            read.with_object_bytes(id, LARGE, OFFSET, 3, &mut |bytes| {
                assert_eq!(bytes, b"far");
                Ok(())
            })?;
            assert_eq!(*trace.borrow(), [narrow]);
            Ok(())
        };
        store.read(OWNER, |read| check(read))?;
        store.write(OWNER, |write| check(write))?;
    }
    Ok(())
}

fn rejected(
    read: &(impl StoreRead + ?Sized),
    id: ResourceId,
    layout: ObjectType,
    offset: usize,
    len: usize,
    error: Error,
) {
    let mut called = false;
    assert_eq!(
        read.with_object_bytes(id, layout, offset, len, &mut |_| {
            called = true;
            Ok(())
        }),
        Err(error)
    );
    assert!(
        !called,
        "failed admission must not expose private preflight bytes"
    );
}

#[test]
fn cold_invalid_identity_layout_and_range_never_reach_the_callback() -> Result<()> {
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = store()?;
        let (id, _) = store.write(OWNER, |write| create(write, tier, 96, ORIGINAL))?;
        let check = |read: &dyn StoreRead| -> Result<()> {
            for (offset, len) in [(OBJECT.size, 1), (usize::MAX, 2)] {
                rejected(read, id, OBJECT, offset, len, Error::Bounds);
            }
            rejected(
                read,
                id,
                ObjectType {
                    schema: OBJECT.schema + 1,
                    ..OBJECT
                },
                FIELD_OFFSET,
                FIELD_LEN,
                Error::SchemaMismatch,
            );
            rejected(
                read,
                id,
                ObjectType {
                    kind: OBJECT.kind + 1,
                    ..OBJECT
                },
                FIELD_OFFSET,
                FIELD_LEN,
                Error::WrongKind,
            );
            Ok(())
        };
        store.read(OWNER, |read| check(read))?;
        store.write(OWNER, |write| check(write))?;
        store.read(OwnerId(OWNER.0 + 1), |read| {
            rejected(read, id, OBJECT, FIELD_OFFSET, FIELD_LEN, Error::WrongOwner);
            Ok(())
        })?;
        store.write(OwnerId(OWNER.0 + 1), |write| {
            rejected(
                write,
                id,
                OBJECT,
                FIELD_OFFSET,
                FIELD_LEN,
                Error::WrongOwner,
            );
            Ok(())
        })?;
        store.write(OWNER, |write| write.retire(id))?;
        store.read(OWNER, |read| {
            rejected(read, id, OBJECT, FIELD_OFFSET, FIELD_LEN, Error::Retired);
            Ok(())
        })?;
        store.write(OWNER, |write| {
            rejected(write, id, OBJECT, FIELD_OFFSET, FIELD_LEN, Error::Retired);
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn cold_preflight_checks_allocation_capacity_identity_and_owner() -> Result<()> {
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = store()?;
        let short = store
            .write(OWNER, |write| create(write, tier, 8, &[0; 8]))?
            .0;
        store.read(OWNER, |read| {
            rejected(read, short, OBJECT, 0, 3, Error::Bounds);
            Ok(())
        })?;
        store.write(OWNER, |write| {
            rejected(write, short, OBJECT, 0, 3, Error::Bounds);
            Ok(())
        })?;
        let (stale, foreign, control) = store.write(OWNER, |write| {
            Ok((
                create(write, tier, 96, ORIGINAL)?,
                create(write, tier, 96, ORIGINAL)?,
                create(write, tier, 96, ORIGINAL)?,
            ))
        })?;
        // Corrupt distinct current-format header fields after closing the Store.
        // Safe Store mutation deliberately refuses these invalid publications.
        let mut memory = store.into_memory();
        memory.write(stale.1.offset, &(stale.1.incarnation + 1).to_le_bytes())?;
        memory.write(foreign.1.offset + 8, &stale.0.slot().to_le_bytes())?;
        memory.write(control.1.offset + 29, &[1])?;
        let mut store = Store::open(memory)?;
        let check = |read: &dyn StoreRead| -> Result<()> {
            rejected(
                read,
                stale.0,
                OBJECT,
                FIELD_OFFSET,
                FIELD_LEN,
                Error::StaleHandle,
            );
            rejected(
                read,
                foreign.0,
                OBJECT,
                FIELD_OFFSET,
                FIELD_LEN,
                Error::WrongOwner,
            );
            rejected(
                read,
                control.0,
                OBJECT,
                FIELD_OFFSET,
                FIELD_LEN,
                Error::WrongKind,
            );
            Ok(())
        };
        store.read(OWNER, |read| check(read))?;
        store.write(OWNER, |write| check(write))?;
    }
    Ok(())
}

#[test]
fn nested_cold_projections_do_not_replace_outer_scratch() -> Result<()> {
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = store()?;
        let (a, b) = store.write(OWNER, |write| {
            Ok((
                create(write, tier, 96, ORIGINAL)?.0,
                create(write, tier, 96, &[b'!'; 32])?.0,
            ))
        })?;
        let check = |read: &dyn StoreRead| -> Result<()> {
            read.with_object_bytes(a, OBJECT, FIELD_OFFSET, FIELD_LEN, &mut |outer| {
                assert_eq!(outer, b"abc");
                assert_eq!(field(read, b)?, b"!!!");
                assert_eq!(field(read, a)?, b"abc");
                assert_eq!(outer, b"abc");
                Ok(())
            })
        };
        store.read(OWNER, |read| check(read))?;
        store.write(OWNER, |write| check(write))?;
    }
    Ok(())
}

#[test]
fn write_aliases_see_mutation_and_relocation_after_prior_admission() -> Result<()> {
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = store()?;
        let (id, previous) = store.write(OWNER, |write| create(write, tier, 96, ORIGINAL))?;
        store.write(OWNER, |write| {
            assert_eq!(field(write, id)?, b"abc");
            write.write_object_bytes(id, OBJECT, FIELD_OFFSET, b"NEW")?;
            assert_eq!(field(write, id)?, b"NEW");
            write.write_block(id, previous, 0, &[b'?'; 32])?;
            assert_eq!(field(write, id)?, b"???");
            let root = write.alloc_initialized(id, 96, &[b'!'; 32])?;
            let mut meta = write.meta(id)?;
            meta.root = Some(root);
            write.set_meta(id, meta)?;
            assert_eq!(field(write, id)?, b"!!!");
            write.free(id, previous)?;
            assert_eq!(field(write, id)?, b"!!!");
            Ok(())
        })?;
        let mut store = Store::open(store.into_memory())?;
        store.write(OWNER, |write| {
            assert_eq!(field(write, id)?, b"!!!");
            Ok(())
        })?;
        store.read(OWNER, |read| {
            assert_eq!(field(read, id)?, b"!!!");
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn fused_write_admission_does_not_survive_free_retirement_or_reuse() -> Result<()> {
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = store()?;
        let (id, previous) = store.write(OWNER, |write| create(write, tier, 96, ORIGINAL))?;
        store.write(OWNER, |write| {
            assert_eq!(field(write, id)?, b"abc");
            write.free(id, previous)?;
            rejected(
                write,
                id,
                OBJECT,
                FIELD_OFFSET,
                FIELD_LEN,
                Error::Corrupt("object root missing"),
            );
            let root = write.alloc_initialized(id, 96, &[b'!'; 32])?;
            assert_eq!(root.offset, previous.offset);
            assert_ne!(root.incarnation, previous.incarnation);
            let mut meta = write.meta(id)?;
            meta.root = Some(root);
            write.set_meta(id, meta)?;
            assert_eq!(field(write, id)?, b"!!!");
            let mut old = [0; FIELD_LEN];
            assert_eq!(
                write.read_block(id, previous, FIELD_OFFSET as u64, &mut old),
                Err(Error::StaleHandle)
            );
            write.retire(id)?;
            rejected(write, id, OBJECT, FIELD_OFFSET, FIELD_LEN, Error::Retired);
            assert!(write.reclaim_step(16)? > 0);
            rejected(
                write,
                id,
                OBJECT,
                FIELD_OFFSET,
                FIELD_LEN,
                Error::StaleHandle,
            );
            let (replacement, _) = create(write, tier, 96, ORIGINAL)?;
            assert_eq!(replacement.slot(), id.slot());
            assert_ne!(replacement.serial(), id.serial());
            assert_eq!(field(write, replacement)?, b"abc");
            rejected(
                write,
                id,
                OBJECT,
                FIELD_OFFSET,
                FIELD_LEN,
                Error::StaleHandle,
            );
            Ok(())
        })?;
    }
    Ok(())
}

#[test]
fn typed_full_record_and_fixed_field_writes_share_current_object_bytes() -> Result<()> {
    use cdk_rsx_store::object::Object;
    for tier in [Storage::Retained, Storage::Stable] {
        let (mut store, _) = store()?;
        let object = store.write(OWNER, |write| {
            write.with_storage(tier, |write| Object::new(write, [1u64, 2, 3, 4]))
        })?;
        store.write(OWNER, |write| {
            let alias = object;
            assert_eq!(alias.get(write)?, [1, 2, 3, 4]);
            let meta = write.meta(object.resource())?;
            let layout = ObjectType {
                kind: meta.kind,
                schema: meta.schema,
                size: 32,
            };
            write.write_object_bytes(object.resource(), layout, 8, &9u64.to_le_bytes())?;
            assert_eq!(alias.get(write)?, [1, 9, 3, 4]);
            object.set(write, [11, 12, 13, 14])?;
            assert_eq!(alias.get(write)?, [11, 12, 13, 14]);
            write.with_object_bytes(object.resource(), layout, 8, 8, &mut |bytes| {
                assert_eq!(bytes, 12u64.to_le_bytes());
                Ok(())
            })?;
            Ok(())
        })?;
        let mut store = Store::open(store.into_memory())?;
        store.write(OWNER, |write| {
            assert_eq!(object.get(write)?, [11, 12, 13, 14]);
            Ok(())
        })?;
    }
    Ok(())
}
