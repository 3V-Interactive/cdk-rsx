pub mod memory;
use crate::Snapshot;
use cdk_rsx::WritePriority;
use cdk_rsx::transient::{Reclaimable, ReclaimableKey};
use cdk_rsx_collections::nyxus::Vec as RetainedVec;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;

pub(crate) struct Cache {
    hot: Vec<Vec<u64>>,
    cold: Vec<Vec<u64>>,
}
thread_local! { pub(crate) static CACHE: Reclaimable<Option<Cache>> = const { Reclaimable::new() }; }
#[cfg(test)]
const HOT: WritePriority = WritePriority(0);
#[cfg(test)]
const COLD: WritePriority = WritePriority(255);
fn placed<T>(priority: WritePriority, f: impl FnOnce() -> T) -> T {
    if priority == WritePriority::MIXED {
        f()
    } else {
        cdk_rsx::with_allocation_priority(priority, f)
    }
}
fn value(index: u64, offset: u64) -> u64 {
    index * 37 + offset * 13 + 11
}
fn key(start: u32, step: u32, count: usize) -> u64 {
    (start as u64 + step as u64 * 97) % count as u64
}
fn sum(values: &[u64]) -> u64 {
    values.iter().copied().fold(0, u64::wrapping_add)
}
fn scratch_pressure() -> u64 {
    let mut total = 0u64;
    for size in [17, 73, 200, 1300, 4096, 17000, 65536] {
        let mut buffer = vec![0x31u8; size];
        buffer.reserve(size + 37);
        buffer.resize(size + 37, 0x29);
        buffer.truncate(size / 2);
        buffer.shrink_to_fit();
        let duplicate = buffer.clone();
        total = total.wrapping_add(duplicate.iter().map(|&b| b as u64).sum::<u64>());
    }
    total
}
pub(crate) fn refill_cache(count: u32, width: u32) {
    let mut cache = Cache {
        hot: Vec::with_capacity(count as usize),
        cold: Vec::with_capacity(count as usize),
    };
    for i in 0..count as u64 {
        cache
            .hot
            .push((0..width as u64).map(|j| value(i, j)).collect());
        cache
            .cold
            .push((0..width as u64).map(|j| value(i, j)).collect());
    }
    CACHE.with_borrow_mut(|slot| *slot = Some(cache));
}
#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Lab;
impl<A: Access> View<'_, A> {
    pub(crate) fn read(&self, start: u32, count: u32) -> Result<u64> {
        let data = self.memory.read()?;
        let mut total = 0u64;
        for i in 0..count {
            let k = key(start, i, data.hot.len());
            total = total
                .wrapping_add(sum(&data.hot[&k]))
                .wrapping_add(sum(&data.cold[&k]));
        }
        CACHE.with_borrow(|slot| {
            if let Some(cache) = slot {
                for i in 0..count {
                    let k = key(start, i, cache.hot.len()) as usize;
                    total = total
                        .wrapping_add(sum(&cache.hot[k]))
                        .wrapping_add(sum(&cache.cold[k]));
                }
            }
        });
        Ok(total)
    }
    pub(crate) fn snapshot(&self) -> Result<Snapshot> {
        let data = self.memory.read()?;
        let mut snapshot = Snapshot {
            hot: data.hot.values().map(|v| sum(v)).sum(),
            cold: data.cold.values().map(|v| sum(v)).sum(),
            cache_hot: 0,
            cache_cold: 0,
            rows: data.hot.len() as u64,
            revision: data.revision,
        };
        CACHE.with_borrow(|slot| {
            if let Some(cache) = slot {
                snapshot.cache_hot = cache.hot.iter().map(|v| sum(v)).sum();
                snapshot.cache_cold = cache.cold.iter().map(|v| sum(v)).sum();
            }
        });
        Ok(snapshot)
    }
    pub(crate) fn clone_rows(&self, start: u32, count: u32, priority: u8) -> Result<u64> {
        let data = self.memory.read()?;
        let mut total = 0u64;
        for i in 0..count {
            let k = key(start, i, data.hot.len());
            let clone = placed(WritePriority(priority), || data.cold[&k].clone());
            total = total.wrapping_add(sum(&clone));
        }
        Ok(total)
    }
    pub(crate) fn layout(&self) -> Result<Vec<u64>> {
        let data = self.memory.read()?;
        let mut output = vec![data.hot.len() as u64];
        output.extend(data.hot.values().map(|v| v.as_ptr() as u64));
        output.extend(data.cold.values().map(|v| v.as_ptr() as u64));
        CACHE.with_borrow(|slot| {
            if let Some(cache) = slot {
                output.push(cache.hot.len() as u64);
                output.extend(cache.hot.iter().map(|v| v.as_ptr() as u64));
                output.extend(cache.cold.iter().map(|v| v.as_ptr() as u64));
            } else {
                output.push(0);
            }
        });
        Ok(output)
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn seed(&self, count: u32, width: u32, hot: u8, cold: u8) -> Result<()> {
        let mut data = self.memory.write()?;
        data.hot.clear();
        data.cold.clear();
        data.revision = 0;
        for i in 0..count as u64 {
            placed(WritePriority(hot), || {
                data.hot.insert(
                    i,
                    (0..width as u64)
                        .map(|j| value(i, j))
                        .collect::<RetainedVec<_>>(),
                );
            });
            placed(WritePriority(cold), || {
                data.cold.insert(
                    i,
                    (0..width as u64)
                        .map(|j| value(i, j))
                        .collect::<RetainedVec<_>>(),
                );
            });
        }
        Ok(())
    }
    pub(crate) fn mixed(&self, start: u32, count: u32, pressure: bool) -> Result<u64> {
        let mut data = self.memory.write()?;
        let mut total = 0u64;
        for i in 0..count {
            let k = key(start, i, data.hot.len());
            data.hot.get_mut(&k).unwrap()[0] += 1;
            total = total.wrapping_add(sum(&data.cold[&k]));
        }
        data.revision += 1;
        drop(data);
        CACHE.with_borrow_mut(|slot| {
            if let Some(cache) = slot {
                for i in 0..count {
                    let k = key(start, i, cache.hot.len()) as usize;
                    cache.hot[k][0] += 1;
                    total = total.wrapping_add(sum(&cache.cold[k]));
                }
            }
        });
        if pressure {
            total = total.wrapping_add(scratch_pressure());
        }
        Ok(total)
    }
    pub(crate) fn churn(&self, rounds: u32, opposite: u8, reinsert: u8) -> Result<u64> {
        let mut data = self.memory.write()?;
        let mut total = 0u64;
        for i in 0..rounds {
            let k = key(i, i, data.hot.len());
            let mut row = data.hot.remove(&k).unwrap();
            let first = row[0];
            // Resize originates from the old allocation despite opposite scope.
            placed(WritePriority(opposite), || {
                row.resize(8192, 7);
                row.truncate(24);
                row.shrink_to_fit();
            });
            row[0] = first + 1;
            total = total.wrapping_add(sum(&row));
            placed(WritePriority(reinsert), || {
                data.hot.insert(k, row);
            });
        }
        data.revision += 1;
        drop(data);
        Ok(total.wrapping_add(scratch_pressure()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_store::{Actor, Store};
    #[test]
    fn retained_collections_clone_churn_cache_and_registered_teardown() {
        let store = Store::default();
        let actor: Actor<Mem::Memory> = store
            .install(&Mem::KEY, |scope| {
                scope.create(
                    &Mem::KEY,
                    Mem::Data {
                        hot: Default::default(),
                        cold: Default::default(),
                        revision: 0,
                    },
                )
            })
            .unwrap();
        let lab = Lab::bind(actor.root());
        actor
            .with(|scope, _| lab.view(scope).seed(64, 24, HOT.0, COLD.0))
            .unwrap();
        refill_cache(64, 24);
        let before = actor.read(|scope, _| lab.view(scope).snapshot()).unwrap();
        assert_eq!(before.hot, before.cold);
        assert_eq!(before.cache_hot, before.cache_cold);
        let read = actor.read(|scope, _| lab.view(scope).read(3, 16)).unwrap();
        assert!(read > 0);
        actor
            .with(|scope, _| lab.view(scope).mixed(3, 16, true))
            .unwrap();
        let after = actor.read(|scope, _| lab.view(scope).snapshot()).unwrap();
        assert_eq!(after.hot, before.hot + 16);
        assert_eq!(after.cache_hot, before.cache_hot + 16);
        assert_eq!(after.cold, before.cold);
        assert!(
            actor
                .read(|scope, _| lab.view(scope).clone_rows(3, 16, COLD.0))
                .unwrap()
                > 0
        );
        assert!(
            actor
                .with(|scope, _| lab.view(scope).churn(8, COLD.0, HOT.0))
                .unwrap()
                > 0
        );
        CACHE.with_borrow_mut(|slot| *slot = None);
        assert_eq!(
            cdk_rsx_platform::allocation::allocation_priority(),
            WritePriority::MIXED
        );
    }
}
