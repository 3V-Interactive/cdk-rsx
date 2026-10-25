//! Small committed-state clear oracle; all data remains owned by Probe.
use super::{Mem, ProbeView};
use cdk_rsx_collections::{Cell, Map};
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{Error, Result, Store, StoreRead};

const COUNTS: [u64; 3] = [48, 114, 114];

// The deliberately controlled hash groups have this current traversal order.
// Survivors are checked by independent direct lookup and sorted iteration.
fn hash_order() -> Vec<u64> {
    [113, 97, 81, 65]
        .into_iter()
        .chain((0..50).rev())
        .chain((1..16).flat_map(|branch| [97 + branch, 81 + branch, 65 + branch, 49 + branch]))
        .collect()
}
fn key(cell: Cell<u64>, id: u64) -> Mem::ClearKey {
    Mem::ClearKey { id, cell }
}
fn marker(id: u64) -> u8 {
    (id * 11 + 5) as u8
}
fn payload_len(id: u64) -> usize {
    if id % 2 == 0 { 24 } else { 3000 }
}
fn value(cell: Cell<u64>, id: u64) -> Result<Mem::ClearValue> {
    Ok(Mem::ClearValue {
        left: cell,
        right: cell,
        bytes: BoundedBytes::new(vec![marker(id); payload_len(id)])?,
    })
}
fn check_value(value: &Mem::ClearValue, cell: Cell<u64>, id: u64) {
    assert_eq!(value.left, cell);
    assert_eq!(value.right, cell);
    assert_eq!(value.bytes.as_slice().len(), payload_len(id));
    assert!(
        value
            .bytes
            .as_slice()
            .iter()
            .all(|byte| *byte == marker(id))
    );
}

pub(crate) struct ClearSnapshot {
    cell: Cell<u64>,
    report: Vec<u64>,
}

impl<A: Access> ProbeView<'_, A> {
    pub(crate) fn clear_snapshot(&self) -> Result<ClearSnapshot> {
        let saved = self.memory.get()?;
        let removed = saved.clear_removed;
        assert!(
            removed
                .iter()
                .zip(COUNTS)
                .all(|(done, total)| *done <= total)
        );
        let expected_ordered: Vec<_> = (removed[0]..COUNTS[0]).collect();
        let order = hash_order();
        let mut expected_hash = order[removed[1] as usize..].to_vec();
        let mut expected_set = order[removed[2] as usize..].to_vec();
        expected_hash.sort_unstable();
        expected_set.sort_unstable();
        let ordered = self.memory.clear_ordered()?;
        let hashed = self.memory.clear_hash()?;
        let set = self.memory.clear_set()?;
        assert_eq!(ordered.len()?, expected_ordered.len() as u64);
        assert_eq!(hashed.len()?, expected_hash.len() as u64);
        assert_eq!(set.len()?, expected_set.len() as u64);
        assert_eq!(ordered.storage()?, hashed.storage()?);
        assert_eq!(hashed.storage()?, set.storage()?);
        for id in 0..48 {
            let got = ordered.get(&id)?;
            assert_eq!(got.is_some(), expected_ordered.contains(&id));
            if let Some(value) = got {
                check_value(&value, saved.clear_cell, id);
            }
        }
        for id in 0..114 {
            let lookup = key(saved.clear_cell, id);
            let got = hashed.get(&lookup)?;
            assert_eq!(got.is_some(), expected_hash.contains(&id));
            if let Some(value) = got {
                check_value(&value, saved.clear_cell, id);
            }
            let got = set.get(&lookup)?;
            assert_eq!(got.is_some(), expected_set.contains(&id));
            if let Some(key) = got {
                assert_eq!(key.cell, saved.clear_cell);
            }
        }
        assert!(ordered.get(&48)?.is_none());
        assert!(hashed.get(&key(saved.clear_cell, 114))?.is_none());
        assert!(!set.contains(&key(saved.clear_cell, 114))?);
        let actual_ordered = ordered
            .iter()?
            .map(|entry| {
                let (id, value) = entry?;
                check_value(&value, saved.clear_cell, id);
                Ok(id)
            })
            .collect::<Result<Vec<_>>>()?;
        let mut actual_hash = hashed
            .iter()?
            .map(|entry| {
                let (key, value) = entry?;
                assert_eq!(key.cell, saved.clear_cell);
                check_value(&value, saved.clear_cell, key.id);
                Ok(key.id)
            })
            .collect::<Result<Vec<_>>>()?;
        let mut actual_set = set
            .iter()?
            .map(|entry| {
                let key = entry?;
                assert_eq!(key.cell, saved.clear_cell);
                Ok(key.id)
            })
            .collect::<Result<Vec<_>>>()?;
        actual_hash.sort_unstable();
        actual_set.sort_unstable();
        assert_eq!(actual_ordered, expected_ordered);
        assert_eq!(actual_hash, expected_hash);
        assert_eq!(actual_set, expected_set);
        assert_eq!(self.memory.clear_cell()?.get()?, 777);
        let lengths = [ordered.len()?, hashed.len()?, set.len()?];
        let refs = 1 + 2 * lengths[0] + 3 * lengths[1] + lengths[2];
        let mut report = vec![lengths[0], lengths[1], lengths[2], refs];
        report.extend(actual_ordered);
        report.extend(actual_hash);
        report.extend(actual_set);
        Ok(ClearSnapshot {
            cell: saved.clear_cell,
            report,
        })
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub fn clear_prepare(&self) -> Result<()> {
        if !self.memory.clear_ordered()?.is_empty()?
            || !self.memory.clear_hash()?.is_empty()?
            || !self.memory.clear_set()?.is_empty()?
        {
            return Err(Error::AlreadyExists);
        }
        let cell = self.memory.get()?.clear_cell;
        // Ascending insertion yields a minimum left leaf and full right donor.
        let entries = (0..48)
            .map(|id| Ok((id, value(cell, id)?)))
            .collect::<Result<Vec<_>>>()?;
        let ordered = self.memory.create(|tx| Map::from_iter(tx, entries))?;
        self.memory.set_clear_ordered(ordered)?;
        let hashed = self.memory.clear_hash()?;
        let set = self.memory.clear_set()?;
        for id in 0..114 {
            hashed.put(key(cell, id), value(cell, id)?)?;
            assert!(set.insert(key(cell, id))?);
        }
        self.memory.set_clear_removed([0; 3])
    }

    pub fn clear_step(&self, kind: u8, budget: u64) -> Result<Vec<u64>> {
        if kind > 2 {
            return Err(Error::InvalidInput("unknown clear kind"));
        }
        let index = usize::from(kind);
        let mut done = self.memory.clear_removed()?;
        let before = COUNTS[index] - done[index];
        let budget = usize::try_from(budget).map_err(|_| Error::Bounds)?;
        let removed = match kind {
            0 => self.memory.clear_ordered()?.clear(budget)?,
            1 => self.memory.clear_hash()?.clear(budget)?,
            2 => self.memory.clear_set()?.clear(budget)?,
            _ => unreachable!(),
        } as u64;
        assert_eq!(removed, before.min(budget as u64));
        if removed != 0 {
            done[index] += removed;
            self.memory.set_clear_removed(done)?;
        }
        Ok(vec![removed, before - removed])
    }
}

/// Read-only qualification diagnostics after the owning root scope has ended.
pub(crate) fn inspect_clear<M: cdk_rsx_store::Memory>(
    store: &Store<M>,
    snapshot: ClearSnapshot,
) -> Result<Vec<u64>> {
    let owner = Module::<crate::root::memory::current::Memory>::open(store)?.owner();
    store.read(owner, |read| {
        assert_eq!(snapshot.cell.get(read)?, 777);
        assert_eq!(
            read.inbound_refs(snapshot.cell.resource())?,
            snapshot.report[3]
        );
        Ok(snapshot.report)
    })
}
