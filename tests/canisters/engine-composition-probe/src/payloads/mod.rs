pub mod memory;
use crate::{api::MinimaSnapshot, root::Provider};
use cdk_rsx_collections_minima::{FixedVec, NodeBuffer};
use cdk_rsx_engine_minima::Fixed;
use cdk_rsx_platform::memory::Memory;
use cdk_rsx_store::{Access, Error, ModuleRef, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Payloads {
    provider: Provider,
}
pub(crate) fn checked<T>(result: cdk_rsx_engine_minima::Result<T>) -> Result<T> {
    result.map_err(|_| Error::Arena)
}
pub(crate) fn descriptor(
    access: &impl Access,
    child: ModuleRef<Mem::Memory>,
) -> Result<cdk_rsx_engine_minima::Root> {
    Ok(child.read(access, &Mem::KEY)?.arena.clone())
}
fn fixed<T: Fixed>(value: &T) -> Vec<u8> {
    let mut bytes = vec![0; T::WIDTH];
    value.encode(&mut bytes);
    bytes
}
fn value(index: u64, salt: u64) -> u64 {
    index * 17 + salt * 1009 + 3
}
impl<A: Access> View<'_, A> {
    pub(crate) fn snapshot(&self) -> Result<MinimaSnapshot> {
        let data = self.memory.read()?;
        let arena = self.service.provider.borrow();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut values = Vec::new();
        for index in 0..data.values.len() {
            values.push(checked(data.values.get(&*arena, index, &mut workspace))?.unwrap());
        }
        let slot_value = if data.initialized {
            checked(data.slots.get(&*arena, data.current, &mut workspace))?.unwrap()
        } else {
            0
        };
        let previous_valid = if data.has_previous {
            checked(data.slots.get(&*arena, data.previous, &mut workspace))?.is_some()
        } else {
            false
        };
        Ok(MinimaSnapshot {
            schema: {
                #[cfg(feature = "v2")]
                {
                    data.migration
                }
                #[cfg(not(feature = "v2"))]
                {
                    1
                }
            },
            values,
            owner: fixed(&data.slots.identity()),
            current_slot: if data.initialized {
                fixed(&data.current)
            } else {
                Vec::new()
            },
            previous_slot: if data.has_previous {
                fixed(&data.previous)
            } else {
                Vec::new()
            },
            previous_valid,
            slot_value,
            revision: data.revision,
            payload_blocks: (data.values.block_count() + data.slots.block_count()) as u64,
            allocated_blocks: data.arena.allocated_blocks(),
            physical_bytes: arena.with_memory(Memory::len),
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn seed(&self, count: u32) -> Result<()> {
        let mut data = self.memory.write()?;
        assert!(data.values.is_empty() && !data.initialized);
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        for index in 0..u64::from(count) {
            checked(
                data.values
                    .push(&mut *arena, &value(index, 0), &mut workspace),
            )?;
        }
        data.current = checked(
            data.slots
                .allocate(&mut *arena, &value(0, 0), &mut workspace),
        )?;
        data.initialized = true;
        Ok(())
    }
    pub(crate) fn rewrite(&self, salt: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        if !data.initialized {
            return Err(Error::NotInstalled);
        }
        let current = data.current;
        let count = data.values.len();
        let mut arena = self.service.provider.borrow_mut();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        // Drop an actual owning vector, then repopulate a replacement through
        // the same authority, exercising whole-block reuse beside Hylix pages.
        let physical_before = arena.with_memory(Memory::len);
        let replacement = checked(FixedVec::new(&mut *arena))?;
        drop(core::mem::replace(&mut data.values, replacement));
        for index in 0..count {
            checked(
                data.values
                    .push(&mut *arena, &value(index, salt), &mut workspace),
            )?;
        }
        assert_eq!(arena.with_memory(Memory::len), physical_before);
        assert!(checked(data.slots.remove(&mut *arena, current, &mut workspace))?.is_some());
        let next = checked(
            data.slots
                .allocate(&mut *arena, &value(0, salt), &mut workspace),
        )?;
        assert_eq!(current.index(), next.index());
        assert_ne!(current.generation(), next.generation());
        data.previous = current;
        data.has_previous = true;
        data.current = next;
        data.revision = salt;
        Ok(())
    }
}

#[cfg(feature = "v2")]
pub(crate) fn descriptor_v1(
    access: &impl Access,
    child: ModuleRef<memory::v1::Memory>,
) -> Result<cdk_rsx_engine_minima::Root> {
    Ok(child.read(access, &memory::v1::KEY)?.arena.clone())
}
