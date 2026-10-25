//! Real-entrypoint scaling probes, separate from the small collection samples.
//! Setup is spread across messages; timed reads reopen the complete store and
//! module, then follow a retained map into a mixed-placement child module.
use super::{checked, fail, performance_counter, reply, store};
use cdk_rsx_store::collections::{cell::Cell, map::Map};
use cdk_rsx_store::module::{Module, ModuleRef};
use cdk_rsx_store::{Error, Persistent, Result, Storage, StoreWrite};

mod child {
    use super::*;
    #[derive(Persistent)]
    pub(super) struct Memory {
        pub values: Map<u64, u64>,
        pub opposite: Cell<u64>,
    }
    impl cdk_rsx_store::MemoryContract for Memory {
        const VERSION: u32 = 1;
    }
}
mod root {
    use super::*;
    #[derive(Persistent)]
    pub(super) struct Memory {
        pub children: Map<u64, ModuleRef<child::Memory>>,
        pub count: u64,
    }
    impl cdk_rsx_store::MemoryContract for Memory {
        const VERSION: u32 = 1;
    }
}
const NAME: &str = "scale-probe";

fn argument() -> u64 {
    if unsafe { super::msg_arg_data_size() } != 8 {
        fail("expected one u64");
    }
    let mut bytes = [0; 8];
    unsafe { super::msg_arg_data_copy(bytes.as_mut_ptr() as i64, 0, 8) };
    u64::from_le_bytes(bytes)
}
fn reply_words(values: &[u64]) {
    let mut bytes = Vec::with_capacity(values.len() * 8);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    reply(&bytes);
}

#[unsafe(export_name = "canister_update scale_init")]
pub extern "C" fn init() {
    let mut k = store();
    checked(Module::create_named(&mut k, NAME, |write| {
        Ok(root::Memory {
            children: Map::new(write)?,
            count: 0,
        })
    }));
    reply(&[]);
}

#[unsafe(export_name = "canister_update scale_add_children")]
pub extern "C" fn add_children() {
    let count = argument();
    if !(1..=16).contains(&count) {
        fail("child setup batch must be 1..=16");
    }
    let mut k = store();
    let root = checked(Module::<root::Memory>::open_named(&k, NAME));
    let total = checked(root.update(&mut k, |write, root| {
        for id in root.count..root.count + count {
            let placement = if id.is_multiple_of(2) {
                Storage::Retained
            } else {
                Storage::Stable
            };
            let child = ModuleRef::new_in(write, placement, |write| {
                let values = Map::new(write)?;
                for key in 0..8 {
                    values.put(write, key, id * 100 + key)?;
                }
                let opposite = write.with_storage(
                    if placement == Storage::Retained {
                        Storage::Stable
                    } else {
                        Storage::Retained
                    },
                    |write| Cell::new(write, id * 100 + 7),
                )?;
                Ok(child::Memory { values, opposite })
            })?;
            root.children.put(write, id, child)?;
        }
        root.count += count;
        Ok(root.count)
    }));
    reply_words(&[total]);
}

#[unsafe(export_name = "canister_update scale_add_retired")]
pub extern "C" fn add_retired() {
    let count = argument();
    if !(1..=64).contains(&count) {
        fail("retirement setup batch must be 1..=64");
    }
    let mut k = store();
    let root = checked(Module::<root::Memory>::open_named(&k, NAME));
    // Fixture setup deliberately uses the raw owner write scope: Module::update
    // would perform automatic cleanup and shrink the controlled backlog.
    let previous = checked(k.stats()).retired_resources;
    checked(k.write(root.owner(), |write| {
        for id in previous..previous + count {
            write.with_storage(
                if id.is_multiple_of(2) {
                    Storage::Retained
                } else {
                    Storage::Stable
                },
                |write| Cell::new(write, id)?.retire(write),
            )?;
        }
        Ok(())
    }));
    let total = previous + count;
    assert_eq!(checked(k.stats()).retired_resources, total);
    reply_words(&[total]);
}

#[unsafe(export_name = "canister_update scale_read")]
pub extern "C" fn read() {
    let start = unsafe { performance_counter(0) };
    let k = store();
    let store_opened = unsafe { performance_counter(0) };
    let root = checked(Module::<root::Memory>::open_named(&k, NAME));
    let module_opened = unsafe { performance_counter(0) };
    let (count, value) = checked(root.read(&k, |read, root| -> Result<_> {
        if root.count == 0 {
            return Ok((0, 0));
        }
        let id = root.count - 1;
        let child = root.children.get(read, &id)?.ok_or(Error::NotFound)?;
        let value = child.read(read, |read, child| {
            let value = child.values.get(read, &7)?.ok_or(Error::NotFound)?;
            assert_eq!(value, child.opposite.get(read)?);
            Ok(value)
        })?;
        Ok((root.count, value))
    }));
    let read_finished = unsafe { performance_counter(0) };
    let instructions = read_finished - start;
    // Counters are inspected after the measured interval, as are reply encoding
    // and the IC reply itself. No setup or reclamation occurs during the sample.
    let stats = checked(k.stats());
    reply_words(&[
        instructions as u64,
        count,
        stats.retired_resources,
        value,
        stats.live_resources,
        stats.descriptor_pages,
        (store_opened - start) as u64,
        (module_opened - store_opened) as u64,
        (read_finished - module_opened) as u64,
        stats.physical_bytes,
    ]);
}

#[unsafe(export_name = "canister_update scale_reclaim")]
pub extern "C" fn reclaim() {
    let mut k = store();
    let root = checked(Module::<root::Memory>::open_named(&k, NAME));
    let start = unsafe { performance_counter(0) };
    checked(k.write(root.owner(), |write| write.reclaim_step(256)));
    let instructions = unsafe { performance_counter(0) } - start;
    reply_words(&[checked(k.stats()).retired_resources, instructions as u64]);
}
