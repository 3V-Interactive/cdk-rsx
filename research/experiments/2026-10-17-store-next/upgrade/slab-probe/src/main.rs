//! Read-only format diagnostic. No SDK changes and no timing claims.
use cdk_rsx_collections::{Map, UpgradeCollections};
use cdk_rsx_store::module::{MigrationPhase, Module, UpgradeContext, UpgradePlan, WorkBudget};
use cdk_rsx_store::{BlockId, MemoryContract, Persistent, Result, Store, StoreRead, VecMemory};
type Value = (u64, [u8; 2048]);
#[derive(Persistent)]
struct Old {
    values: Map<u64, [u8; 2048]>,
}
impl MemoryContract for Old {
    const VERSION: u32 = 1;
}
#[derive(Persistent)]
struct New {
    values: Map<u64, Value>,
}
impl MemoryContract for New {
    const VERSION: u32 = 2;
}
fn convert(cx: &mut UpgradeContext<'_>, old: &Old) -> Result<New> {
    Ok(New {
        values: cx.rebuild_map(old.values, |bytes| Ok((77, bytes)))?,
    })
}
fn link(bytes: &[u8]) -> Option<BlockId> {
    let offset = u64::from_le_bytes(bytes[..8].try_into().unwrap()) & !3;
    (offset != 0).then(|| BlockId {
        offset,
        incarnation: u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
    })
}
fn leaves(read: &dyn StoreRead, map: Map<u64, Value>) -> Result<Vec<(u16, u32)>> {
    let mut block = read.meta(map.id())?.root.unwrap();
    let mut result = Vec::new();
    loop {
        block.offset &= !3;
        let mut bytes = [0u8; 64];
        read.read_block(map.id(), block, 0, &mut bytes)?;
        if bytes[4] == 1 {
            block = link(&bytes[48..64]).unwrap();
            continue;
        }
        result.push((
            u16::from_le_bytes(bytes[5..7].try_into().unwrap()),
            u32::from_le_bytes(bytes[28..32].try_into().unwrap()),
        ));
        let Some(next) = link(&bytes[8..24]) else {
            break;
        };
        block = next;
    }
    Ok(result)
}
fn sample(label: &str, store: &Store<VecMemory>, root: &Module<New>) -> Result<()> {
    let shape = root.read(store, |read, memory| leaves(read, memory.values))?;
    println!("{label}: leaves(count,usable_payload_capacity)={shape:?}");
    Ok(())
}
fn main() -> Result<()> {
    for bulk in [false, true] {
        let mut store = Store::format(VecMemory::new())?;
        let root = if bulk {
            let old = Module::<Old>::create(&mut store, |write| {
                let values = Map::new(write)?;
                for index in 0..64 {
                    values.put(write, index * 2, [4; 2048])?;
                }
                Ok(Old { values })
            })?;
            let plan = UpgradePlan::new([119; 32], convert);
            let job = plan.begin(&old, &mut store)?;
            while job.step(&mut store, WorkBudget::new(128, 65_536))?.phase
                != MigrationPhase::Complete
            {}
            Module::<New>::open(&store)?
        } else {
            Module::<New>::create(&mut store, |write| {
                let values = Map::new(write)?;
                for index in 0..64 {
                    values.put(write, index * 2, (77, [4; 2048]))?;
                }
                Ok(New { values })
            })?
        };
        let label = if bulk { "bulk" } else { "ordinary" };
        sample(&format!("{label} initial"), &store, &root)?;
        for index in 0..16 {
            root.update(&mut store, |write, memory| {
                memory
                    .values
                    .put(write, index * 2 + 1, (77, [4; 2048]))
                    .map(|_| ())
            })?;
            if index >= 14 {
                sample(
                    &format!("{label} after {} gap inserts", index + 1),
                    &store,
                    &root,
                )?;
            }
        }
    }
    Ok(())
}
