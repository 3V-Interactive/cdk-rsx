pub mod memory;
#[cfg(test)]
mod tests;
use cdk_rsx_collections::hylix::Map;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, binding = cdk_rsx_store::hylix::binding, view = View)]
pub struct Ledger;

impl<A: Access> View<'_, A> {
    pub fn lengths(&self) -> Result<[u64; 3]> {
        let data = self.memory.read()?;
        Ok([
            data.accounts.len() as u64,
            data.inventory.len() as u64,
            data.events.len() as u64,
        ])
    }
    pub fn lookup(&self, start: u64, stride: u64, count: u64, mixed: bool) -> Result<u64> {
        assert!(count <= 4096);
        let data = self.memory.read()?;
        let len = data.accounts.len() as u64;
        assert!(len > 0);
        let mut sum = 0u64;
        for index in 0..count {
            let key = start.wrapping_add(index.wrapping_mul(stride)) % len;
            let map = match if mixed { index % 3 } else { 0 } {
                0 => &data.accounts,
                1 => &data.inventory,
                _ => &data.events,
            };
            sum = sum.wrapping_add(*map.get(&key).expect("seeded key"));
        }
        Ok(sum)
    }
    pub fn scan(&self, start: u64, count: u64) -> Result<u64> {
        assert!(count <= 4096);
        let data = self.memory.read()?;
        Ok(data
            .accounts
            .range(start..)
            .take(count as usize)
            .fold(0u64, |sum, (_, value)| sum.wrapping_add(*value)))
    }
    pub fn entries(&self, plane: u8, start: u64, count: u64) -> Result<Vec<(u64, u64)>> {
        assert!(plane < 3 && count <= 4096);
        let data = self.memory.read()?;
        let map = match plane {
            0 => &data.accounts,
            1 => &data.inventory,
            _ => &data.events,
        };
        Ok(map.range(start..).take(count as usize)
            .map(|(key, value)| (*key, *value)).collect())
    }
}

fn seed_map(map: &mut Map<u64, u64>, key: u64, plane: u64) {
    assert!(map.insert(key, key * 3 + plane).is_none());
}

impl View<'_, Scope<'_>> {
    pub fn seed(&self, start: u64, count: u64) -> Result<()> {
        assert!(count <= 1000 && start.checked_add(count).is_some());
        let mut data = self.memory.write()?;
        let before = data.accounts.len();
        assert_eq!(data.inventory.len(), before);
        assert_eq!(data.events.len(), before);
        let expected = before.checked_add(count as usize).expect("population length");
        for key in start..start + count {
            seed_map(&mut data.accounts, key, 0);
            seed_map(&mut data.inventory, key, 1);
            seed_map(&mut data.events, key, 2);
        }
        assert_eq!(data.accounts.len(), expected);
        assert_eq!(data.inventory.len(), expected);
        assert_eq!(data.events.len(), expected);
        Ok(())
    }
    pub fn append(&self, start: u64, count: u64) -> Result<()> {
        self.seed(start, count)
    }
    pub fn insert(&self, key: u64) -> Result<bool> {
        let mut data = self.memory.write()?;
        Ok(data.accounts.insert(key, key * 3).is_none())
    }
    pub fn transfer(&self, start: u64, stride: u64, count: u64) -> Result<u64> {
        assert!(count <= 512);
        let mut data = self.memory.write()?;
        let len = data.accounts.len() as u64;
        assert!(len > 1);
        let mut sum = 0u64;
        for index in 0..count {
            let from = start.wrapping_add(index.wrapping_mul(stride)) % len;
            let to = (from + 1) % len;
            let old_from = *data.accounts.get(&from).expect("seeded source");
            let old_to = *data.accounts.get(&to).expect("seeded destination");
            let stock = *data.inventory.get(&from).expect("seeded stock");
            let event = *data.events.get(&from).expect("seeded event");
            let amount = old_from.min(1);
            data.accounts.insert(from, old_from - amount);
            data.accounts.insert(to, old_to + amount);
            sum = sum
                .wrapping_add(old_from)
                .wrapping_add(old_to)
                .wrapping_add(stock)
                .wrapping_add(event);
        }
        Ok(sum)
    }
    pub fn remove(&self, keys: Vec<u64>) -> Result<crate::api::Mutation> {
        assert!(keys.len() <= 128);
        let mut data = self.memory.write()?;
        let removed = keys.into_iter().map(|key| data.accounts.remove_entry(&key)).collect();
        Ok(crate::api::Mutation {
            removed,
            lengths: [data.accounts.len() as u64, data.inventory.len() as u64, data.events.len() as u64],
        })
    }
    pub fn pop_first(&self, count: u64) -> Result<crate::api::Mutation> {
        assert!(count <= 128);
        let mut data = self.memory.write()?;
        let removed = (0..count).map(|_| data.accounts.pop_first()).collect();
        Ok(crate::api::Mutation {
            removed,
            lengths: [data.accounts.len() as u64, data.inventory.len() as u64, data.events.len() as u64],
        })
    }
}
