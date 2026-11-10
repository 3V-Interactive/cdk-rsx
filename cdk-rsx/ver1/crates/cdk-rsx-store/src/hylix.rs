//! Hylix records in the ordinary Store ownership tree.
//!
//! A module's retained cell contains only `Record`'s fixed allocation identity.
//! Scalar fields and fixed-size collection handles are encoded in stable memory.
//! The existing directory and child attachments remain retained kernel metadata;
//! this is not a heap-independent root or a second persistence system.
//!
//! One actor frame decodes each accessed module record once and publishes dirty
//! records before the frame ends. Guards retain the ordinary module borrow.
//! Collection handles have inert normal Drop: replacing a field must
//! explicitly retire the displaced owner or move it into another durable owner.
//! `HylixValue::retire` runs only when the actual module record is retired.

use crate::{Access, Data, DataMut, Detached, Error, MemoryKey, ModuleRef, Result, Scope};
use cdk_rsx_engine_hylix::{
    Block, Codec, Field, HylixValue, Storage, with_storage, with_storage_read,
};
use std::{
    any::{Any, TypeId},
    cell::{Cell, Ref, RefCell, RefMut},
    marker::PhantomData,
    mem::ManuallyDrop,
    ops::{Deref, DerefMut},
};

fn failure(_: cdk_rsx_engine_hylix::Error) -> Error {
    Error::Hylix
}

/// Transient decoded records belonging to exactly one Store Context. The
/// private Record owns each allocation, and every guard acquires its existing
/// native module loan before looking here. A frame epoch alone is not a pin.
#[derive(Default)]
pub(crate) struct FrameRecords {
    entries: RefCell<Vec<FrameEntry>>,
}
struct FrameEntry {
    block: Block,
    ty: TypeId,
    value: Box<dyn BufferedValue>,
}
trait BufferedValue {
    fn as_any(&self) -> &dyn Any;
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
    fn unborrowed(&self) -> bool;
    fn flush(&self, block: Block) -> Result<()>;
}
struct Buffered<T: HylixValue> {
    value: RefCell<T>,
    dirty: Cell<bool>,
}
impl<T: HylixValue> BufferedValue for Buffered<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
    fn unborrowed(&self) -> bool {
        self.value.try_borrow_mut().is_ok()
    }
    fn flush(&self, block: Block) -> Result<()> {
        if self.dirty.get() {
            let value = self.value.try_borrow().map_err(|_| Error::Borrowed)?;
            cdk_rsx_engine_hylix::with_encoded(&*value, |bytes| {
                with_storage(|storage| storage.write(block, 0, bytes))
            })
            .map_err(failure)?;
            self.dirty.set(false);
        }
        Ok(())
    }
}
impl FrameRecords {
    /// Call only while retaining the native Data/DataMut<Record<T>> loan. Its
    /// module cannot be retired, converted or replaced until that guard ends.
    fn get<T: HylixValue>(&self, block: Block) -> Result<&Buffered<T>> {
        let pointer = {
            let entries = self.entries.try_borrow().map_err(|_| Error::Borrowed)?;
            entries
                .iter()
                .find(|entry| entry.block == block && entry.ty == TypeId::of::<T>())
                .map(|entry| {
                    entry
                        .value
                        .as_any()
                        .downcast_ref::<Buffered<T>>()
                        .expect("record cache type matches its key")
                        as *const Buffered<T>
                })
        };
        if let Some(pointer) = pointer {
            // SAFETY: Vec growth moves Boxes, never this pointee. Removal first
            // proves no cached borrow exists. The caller's native module loan
            // excludes retirement, conversion and replacement of this Record.
            return Ok(unsafe { &*pointer });
        }
        let value = with_storage_read(|storage| load(storage, block)).map_err(failure)?;
        let value = Box::new(Buffered::<T> {
            value: RefCell::new(value),
            dirty: Cell::new(false),
        });
        let pointer = &*value as *const Buffered<T>;
        self.entries
            .try_borrow_mut()
            .map_err(|_| Error::Borrowed)?
            .push(FrameEntry {
                block,
                ty: TypeId::of::<T>(),
                value,
            });
        // SAFETY: same boxed-address and native module loan invariant as above.
        Ok(unsafe { &*pointer })
    }

    /// Remove before freeing/reusing a Record allocation. Conversion and
    /// destruction own the native Record and cannot coexist with its guards.
    fn take<T: HylixValue>(&self, block: Block) -> Result<Option<T>> {
        let entry = {
            let mut entries = self.entries.try_borrow_mut().map_err(|_| Error::Borrowed)?;
            let Some(index) = entries
                .iter()
                .position(|entry| entry.block == block && entry.ty == TypeId::of::<T>())
            else {
                return Ok(None);
            };
            if !entries[index].value.unborrowed() {
                return Err(Error::Borrowed);
            }
            entries.swap_remove(index)
        };
        let value = entry
            .value
            .into_any()
            .downcast::<Buffered<T>>()
            .unwrap_or_else(|_| crate::fatal(Error::Hylix));
        Ok(Some(value.value.into_inner()))
    }

    pub(crate) fn finish(&self) -> Result<()> {
        {
            let entries = self.entries.try_borrow().map_err(|_| Error::Borrowed)?;
            for entry in entries.iter() {
                entry.value.flush(entry.block)?;
            }
        }
        // Drop transient snapshots outside the table loan, before Active ends.
        let entries =
            core::mem::take(&mut *self.entries.try_borrow_mut().map_err(|_| Error::Borrowed)?);
        drop(entries);
        Ok(())
    }
}

fn take_buffered<T: HylixValue>(block: Block) -> Result<Option<T>> {
    crate::scope::with_current(|cx| cx.records.take::<T>(block)).unwrap_or(Ok(None))
}

/// A versioned owner-private Hylix record with a fixed native descriptor.
/// This descriptor participates in Store's existing module ownership, borrowing
/// and upgrade rules. It must not be cloned or placed in transient services.
#[repr(C)]
pub struct Record<T: HylixValue> {
    block: Block,
    marker: PhantomData<fn() -> T>,
}
// SAFETY: the descriptor is inline data. It has no pointer or transient owner;
// its one stable allocation is controlled by the containing Store module cell.
// HylixValue already requires 'static. Repeating it here prevents the pinned
// reflection MVP from selecting this proof for the compiled interpretation walk.
unsafe impl<T: HylixValue> crate::NyxusData for Record<T> {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "hylix-record-v1",
        &[],
        &[crate::MODULE_POLICY, cdk_rsx_engine_hylix::HYLIX_POLICY],
    );
}
// SAFETY: the descriptor has one logical argument T, the complete fixed Codec
// value stored in its stable allocation. Its native proof owns the lifecycle.
unsafe impl<T: HylixValue> cdk_rsx_engine_hylix::CodecCarrier for Record<T> {}

impl<T: HylixValue> Record<T> {
    /// Construct inside a write scope of a Store with an attached Hylix arena.
    pub fn new(value: T) -> Result<Self> {
        let block = cdk_rsx_engine_hylix::with_encoded(&value, |bytes| {
            with_storage(|storage| {
                // Empty codecs still need an independent allocation identity
                // for frame borrowing, conversion and retirement.
                let block = storage.allocate(T::SIZE.max(1) as u64)?;
                storage.write(block, 0, if T::SIZE == 0 { &[0] } else { bytes })?;
                Ok(block)
            })
        })
        .map_err(failure)?;
        // HylixValue snapshots do not own by Drop. The bytes now own exactly
        // the values passed to this constructor, without per-entry bookkeeping.
        drop(value);
        Ok(Self {
            block,
            marker: PhantomData,
        })
    }

    /// Transfer a source version's owned value during an explicit conversion.
    /// Only this small record allocation is freed; nested allocations move with
    /// the returned handles and must be saved or explicitly retired by the owner.
    pub fn into_value(self) -> Result<T> {
        let record = ManuallyDrop::new(self);
        let value = take_buffered::<T>(record.block)?;
        with_storage(|storage| {
            let value = match value {
                Some(value) => value,
                None => load::<T>(storage, record.block)?,
            };
            storage.deallocate(record.block)?;
            Ok(value)
        })
        .map_err(failure)
    }
}

impl<T: HylixValue> Drop for Record<T> {
    fn drop(&mut self) {
        let value = take_buffered::<T>(self.block).unwrap_or_else(|e| crate::fatal(e));
        with_storage(|storage| {
            let value = match value {
                Some(value) => value,
                None => load::<T>(storage, self.block)?,
            };
            value.retire(storage)?;
            storage.deallocate(self.block)
        })
        .unwrap_or_else(|_| crate::fatal(Error::Hylix));
    }
}

fn load<T: Codec>(storage: &dyn Storage, block: Block) -> cdk_rsx_engine_hylix::Result<T> {
    cdk_rsx_engine_hylix::read_value(storage, block, 0)
}

/// A statically selected Hylix module. Its ordinary native ModuleMemory
/// implementation uses `type Data = Record<Self::HylixData>` and declares the
/// same private key, opaque Children and physical contract as a native module.
///
/// # Safety
/// HylixData must be the exact frozen codec saved by this version. Its normal
/// Drop is inert; retire visits every owned stable allocation exactly once.
pub unsafe trait ModuleMemory:
    crate::ModuleMemory<Data = Record<<Self as ModuleMemory>::HylixData>>
{
    type HylixData: HylixValue + 'static;
}

/// Create a Hylix module using the same detached ticket and attachment rules.
pub fn create<'s, M: ModuleMemory>(
    scope: &Scope<'s>,
    key: &MemoryKey<M>,
    value: M::HylixData,
) -> Result<Detached<'s, M>> {
    scope.create(key, Record::new(value)?)
}

/// Borrow the frame's current decoded record under its native module binding.
pub fn read<'a, M: ModuleMemory>(
    reference: ModuleRef<M>,
    access: &'a impl Access,
    key: &MemoryKey<M>,
) -> Result<Read<'a, M::HylixData>> {
    let record = reference.read(access, key)?;
    let value = crate::scope::context(access)
        .records
        .get::<M::HylixData>(record.block)?
        .value
        .try_borrow()
        .map_err(|_| Error::Borrowed)?;
    Ok(Read {
        value,
        _record: record,
    })
}

/// Edit the frame's current decoded record. Dirty module records publish at
/// frame end; nested collection operations still publish their own rows.
pub fn write<'a, M: ModuleMemory>(
    reference: ModuleRef<M>,
    access: &'a Scope<'_>,
    key: &MemoryKey<M>,
) -> Result<Write<'a, M::HylixData>> {
    let record = reference.write(access, key)?;
    let entry = access.cx.records.get::<M::HylixData>(record.block)?;
    let value = entry.value.try_borrow_mut().map_err(|_| Error::Borrowed)?;
    entry.dirty.set(true);
    Ok(Write {
        value,
        _record: record,
    })
}

/// Borrow one compile-selected native field of the frame's current record,
/// retaining the whole module's read borrow.
pub fn read_field<'a, M: ModuleMemory, T: HylixValue>(
    reference: ModuleRef<M>,
    access: &'a impl Access,
    key: &MemoryKey<M>,
    field: Field<M::HylixData, T>,
) -> Result<Read<'a, T, M::HylixData>> {
    let record = reference.read(access, key)?;
    let value = crate::scope::context(access)
        .records
        .get::<M::HylixData>(record.block)?
        .value
        .try_borrow()
        .map_err(|_| Error::Borrowed)?;
    let value = Ref::map(value, |value| field.get(value));
    Ok(Read {
        value,
        _record: record,
    })
}

/// Edit one complete field of the frame's current record. Replacing an owning
/// field still requires explicit retirement
/// or transfer of its displaced value, exactly as whole-record editing does.
pub fn write_field<'a, M: ModuleMemory, T: HylixValue>(
    reference: ModuleRef<M>,
    access: &'a Scope<'_>,
    key: &MemoryKey<M>,
    field: Field<M::HylixData, T>,
) -> Result<Write<'a, T, M::HylixData>> {
    let record = reference.write(access, key)?;
    let entry = access.cx.records.get::<M::HylixData>(record.block)?;
    let value = entry.value.try_borrow_mut().map_err(|_| Error::Borrowed)?;
    entry.dirty.set(true);
    let value = RefMut::map(value, |value| field.get_mut(value));
    Ok(Write {
        value,
        _record: record,
    })
}

pub struct Read<'a, T: HylixValue, RecordValue: HylixValue = T> {
    value: Ref<'a, T>,
    _record: Data<'a, Record<RecordValue>>,
}
impl<T: HylixValue, RecordValue: HylixValue> Deref for Read<'_, T, RecordValue> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

pub struct Write<'a, T: HylixValue, RecordValue: HylixValue = T> {
    value: RefMut<'a, T>,
    _record: DataMut<'a, Record<RecordValue>>,
}
impl<T: HylixValue, RecordValue: HylixValue> Deref for Write<'_, T, RecordValue> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
impl<T: HylixValue, RecordValue: HylixValue> DerefMut for Write<'_, T, RecordValue> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

/// Service bindings use the same actor frame and private owner key as native
/// bindings. Only the final read/write projection selects the Hylix engine.
pub mod binding {
    use super::*;
    use crate::Children;

    pub struct Memory<M: ModuleMemory> {
        reference: ModuleRef<M>,
        key: &'static MemoryKey<M>,
    }
    impl<M: ModuleMemory> Memory<M> {
        pub const fn bind(reference: ModuleRef<M>, key: &'static MemoryKey<M>) -> Self {
            Self { reference, key }
        }
        #[inline]
        pub fn view<'a, A: Access>(&'a self, access: &'a A) -> MemoryView<'a, A, M> {
            MemoryView {
                memory: self,
                access,
            }
        }
    }
    pub struct MemoryView<'a, A: Access, M: ModuleMemory> {
        memory: &'a Memory<M>,
        access: &'a A,
    }
    impl<A: Access, M: ModuleMemory> Copy for MemoryView<'_, A, M> {}
    impl<A: Access, M: ModuleMemory> Clone for MemoryView<'_, A, M> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<'a, A: Access, M: ModuleMemory> MemoryView<'a, A, M> {
        #[inline]
        pub fn access(&self) -> &'a A {
            self.access
        }
        #[inline]
        pub fn read(&self) -> Result<Read<'a, M::HylixData>> {
            read(self.memory.reference, self.access, self.memory.key)
        }
        /// Select a private typed field without reading the enclosing record.
        #[inline]
        pub fn field<T: HylixValue>(
            &self,
            field: Field<M::HylixData, T>,
        ) -> FieldView<'a, A, M, T> {
            FieldView {
                memory: *self,
                field,
            }
        }
        #[inline]
        pub fn children(&self) -> Result<Children<'a, M::Children>> {
            self.memory.reference.children(self.access, self.memory.key)
        }
        #[inline]
        pub fn project<N: ModuleMemory>(&self, memory: &'a Memory<N>) -> MemoryView<'a, A, N> {
            memory.view(self.access)
        }
    }
    impl<'a, 's, M: ModuleMemory> MemoryView<'a, Scope<'s>, M> {
        #[inline]
        pub fn write(&self) -> Result<Write<'a, M::HylixData>> {
            write(self.memory.reference, self.access, self.memory.key)
        }
        #[inline]
        pub fn scope(&self) -> &'a Scope<'s> {
            self.access
        }
    }

    /// A typed field projection keeps the module's key and actor frame private.
    /// Query projections cannot acquire a writer.
    ///
    /// ```compile_fail
    /// use cdk_rsx_engine_hylix::{Field, HylixValue};
    /// use cdk_rsx_store::{ReadScope, hylix::{ModuleMemory, binding::Memory}};
    /// fn query<M: ModuleMemory, T: HylixValue>(
    ///     memory: &Memory<M>, scope: &ReadScope<'_>, field: Field<M::HylixData, T>,
    /// ) {
    ///     let writer = memory.view(scope).field(field).write();
    /// }
    /// ```
    pub struct FieldView<'a, A: Access, M: ModuleMemory, T: HylixValue> {
        memory: MemoryView<'a, A, M>,
        field: Field<M::HylixData, T>,
    }
    impl<A: Access, M: ModuleMemory, T: HylixValue> Copy for FieldView<'_, A, M, T> {}
    impl<A: Access, M: ModuleMemory, T: HylixValue> Clone for FieldView<'_, A, M, T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<'a, A: Access, M: ModuleMemory, T: HylixValue> FieldView<'a, A, M, T> {
        #[inline]
        pub fn read(&self) -> Result<Read<'a, T, M::HylixData>> {
            read_field(
                self.memory.memory.reference,
                self.memory.access,
                self.memory.memory.key,
                self.field,
            )
        }
        #[inline]
        pub fn field<Nested: HylixValue>(
            &self,
            field: Field<T, Nested>,
        ) -> FieldView<'a, A, M, Nested> {
            self.memory.field(self.field.then(field))
        }
    }
    impl<'a, 's, M: ModuleMemory, T: HylixValue> FieldView<'a, Scope<'s>, M, T> {
        #[inline]
        pub fn write(&self) -> Result<Write<'a, T, M::HylixData>> {
            write_field(
                self.memory.memory.reference,
                self.memory.access,
                self.memory.memory.key,
                self.field,
            )
        }
    }
}
