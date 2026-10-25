//! Sparse, persistent indexes for store metadata.
//!
//! A compressed binary Patricia trie stores exact u64 keys. Branch bits strictly
//! decrease, so every lookup visits at most 64 branches and one leaf, regardless
//! of the number of resources or owners. Nodes and owner records are store
//! metadata: they live in retained storage and are never reclaimed or relocated.
//! Their validated block offsets therefore do not require incarnation words in
//! every link. Publication and updates use scoped writes; the IC owns rollback.
use super::*;

pub(super) const H_OWNER_INDEX: u64 = 184;
pub(super) const OWNER_RETIRED: u64 = 0;
pub(super) const OWNER_KINDS: u64 = 8;
const OWNER_ROOT: u64 = 32;

const INDEX_MAGIC: u64 = 0x494e445830303031;
const OWNER_MAGIC: u64 = 0x4f574e5230303031;
const METADATA_BYTES: u64 = 64;
const LEAF: u64 = 64;
const N_BIT: u64 = 8;
const N_KEY: u64 = 16;
const N_VALUE: u64 = 24;
const N_CHILDREN: u64 = 32;
const N_INDEX: u64 = 48;
const OWNER_MAGIC_AT: u64 = 16;
const OWNER_ID_AT: u64 = 24;

#[derive(Clone, Copy)]
struct IndexNode {
    bit: u64,
    key: u64,
    value: u64,
    children: [u64; 2],
}

fn prefix_mask(bit: u64) -> u64 {
    if bit == 63 { 0 } else { u64::MAX << (bit + 1) }
}

fn differing_bit(a: u64, b: u64) -> u64 {
    debug_assert_ne!(a, b);
    63 - u64::from((a ^ b).leading_zeros())
}

impl<M: Memory> Store<M> {
    fn metadata_payload(&self, offset: u64) -> Result<u64> {
        if offset == 0 || Storage::of_address(offset) != Storage::Retained {
            return Err(Error::Corrupt("metadata storage"));
        }
        let block = self.raw_block(offset)?;
        if block.resource != ResourceId::default()
            || block.len != METADATA_BYTES
            || block.flags != 0
            || block.group.is_some()
            || block.prev != 0
            || block.next != 0
        {
            return Err(Error::Corrupt("metadata allocation"));
        }
        Ok(offset + BLOCK_HEADER)
    }

    fn index_node(&self, offset: u64, root_field: u64) -> Result<IndexNode> {
        let payload = self.metadata_payload(offset)?;
        let mut bytes = [0; METADATA_BYTES as usize];
        self.memory.read(payload, &mut bytes)?;
        if get64(&bytes, 0) != INDEX_MAGIC
            || get64(&bytes, N_INDEX as usize) != root_field
            || get64(&bytes, 56) != 0
        {
            return Err(Error::Corrupt("metadata index node"));
        }
        let node = IndexNode {
            bit: get64(&bytes, N_BIT as usize),
            key: get64(&bytes, N_KEY as usize),
            value: get64(&bytes, N_VALUE as usize),
            children: [
                get64(&bytes, N_CHILDREN as usize),
                get64(&bytes, N_CHILDREN as usize + 8),
            ],
        };
        if node.bit > LEAF
            || (node.bit == LEAF && node.children != [0, 0])
            || (node.bit < LEAF
                && (node.value != 0
                    || node.key & prefix_mask(node.bit) != node.key
                    || node.children[0] == 0
                    || node.children[1] == 0
                    || node.children[0] == node.children[1]
                    || node.children.contains(&offset)
                    || node
                        .children
                        .iter()
                        .any(|&child| Storage::of_address(child) != Storage::Retained)))
        {
            return Err(Error::Corrupt("metadata index shape"));
        }
        Ok(node)
    }

    /// Read a sparse metadata index. Zero is a valid stored value; only a zero
    /// root pointer or an absent exact key returns `None`.
    pub(super) fn index_get(&self, root_field: u64, key: u64) -> Result<Option<u64>> {
        let _profile_span = Span::enter(Phase::StoreDirectory);
        if !root_field.is_multiple_of(8) || Storage::of_address(root_field) != Storage::Retained {
            return Err(Error::Corrupt("metadata index anchor"));
        }
        let mut offset = self.u64(root_field)?;
        let mut parent_bit = LEAF;
        let mut expected_prefix = 0;
        let mut expected_mask = 0;
        while offset != 0 {
            let node = self.index_node(offset, root_field)?;
            if node.key & expected_mask != expected_prefix {
                return Err(Error::Corrupt("metadata index prefix"));
            }
            if node.bit == LEAF {
                return Ok((node.key == key).then_some(node.value));
            }
            if node.bit >= parent_bit {
                return Err(Error::Corrupt("metadata index order"));
            }
            let mask = prefix_mask(node.bit);
            if key & mask != node.key {
                return Ok(None);
            }
            let direction = ((key >> node.bit) & 1) as usize;
            expected_mask = mask | (1 << node.bit);
            expected_prefix = key & expected_mask;
            parent_bit = node.bit;
            offset = node.children[direction];
        }
        Ok(None)
    }

    /// The returned address is the owner record's payload, not its block header.
    pub(super) fn owner_metadata(&self, owner: OwnerId) -> Result<Option<u64>> {
        let _profile_span = Span::enter(Phase::StoreDirectory);
        if let Some(payload) = self.owner_records.borrow().get(&owner).copied() {
            return Ok(Some(payload));
        }
        let Some(offset) = self.index_get(H_OWNER_INDEX, owner.0)? else {
            return Ok(None);
        };
        let payload = self.metadata_payload(offset)?;
        let mut bytes = [0; METADATA_BYTES as usize];
        self.memory.read(payload, &mut bytes)?;
        if get64(&bytes, OWNER_MAGIC_AT as usize) != OWNER_MAGIC
            || get64(&bytes, OWNER_ID_AT as usize) != owner.0
            || bytes[48..].iter().any(|&byte| byte != 0)
            || ((get64(&bytes, 32) == 0) != (get64(&bytes, 40) == 0))
        {
            return Err(Error::Corrupt("owner metadata"));
        }
        self.cache_owner_metadata(owner, payload);
        Ok(Some(payload))
    }

    pub(crate) fn owner_root(&self, owner: OwnerId) -> Result<Option<ResourceId>> {
        let Some(metadata) = self.owner_metadata(owner)? else {
            return Ok(None);
        };
        let mut bytes = [0; 16];
        self.memory.read(metadata + OWNER_ROOT, &mut bytes)?;
        let slot = get64(&bytes, 0);
        let serial = get64(&bytes, 8);
        if slot == 0 && serial == 0 {
            return Ok(None);
        }
        if slot == 0 || serial == 0 {
            return Err(Error::Corrupt("owner root identity"));
        }
        Ok(Some(ResourceId::new(self.id, slot, serial)))
    }

    // Owner allocations are never freed or relocated. Cache only their checked
    // addresses, never their mutable queue heads or kind-index roots. The store
    // starts this bounded derived cache empty on reopen; IC traps restore memory.
    fn cache_owner_metadata(&self, owner: OwnerId, payload: u64) {
        let mut cache = self.owner_records.borrow_mut();
        if cache.len() >= 64 {
            cache.clear();
        }
        cache.insert(owner, payload);
    }
}

impl<M: Memory> Write<'_, M> {
    /// Establish the only unretained anchor before any application allocation.
    pub(crate) fn create_owner_root(&mut self, kind: u32, schema: u64) -> Result<ResourceId> {
        mutation(self, |write| {
            let metadata = write.ensure_owner_metadata(write.owner)?;
            if write.store.u64(metadata + OWNER_KINDS)? != 0
                || write.store.owner_root(write.owner)?.is_some()
            {
                return Err(Error::AlreadyExists);
            }
            let root = write.create_resource(kind, schema, None)?;
            write.u64(metadata + OWNER_ROOT, root.slot())?;
            write.u64(metadata + OWNER_ROOT + 8, root.serial())?;
            Ok(root)
        })
    }

    fn allocate_index_node(&mut self, root_field: u64, node: IndexNode) -> Result<u64> {
        let block = self.alloc_raw(ResourceId::default(), Storage::Retained, METADATA_BYTES)?;
        let mut bytes = [0; METADATA_BYTES as usize];
        put64(&mut bytes, 0, INDEX_MAGIC);
        put64(&mut bytes, N_BIT as usize, node.bit);
        put64(&mut bytes, N_KEY as usize, node.key);
        put64(&mut bytes, N_VALUE as usize, node.value);
        put64(&mut bytes, N_CHILDREN as usize, node.children[0]);
        put64(&mut bytes, N_CHILDREN as usize + 8, node.children[1]);
        put64(&mut bytes, N_INDEX as usize, root_field);
        self.write(block.offset + BLOCK_HEADER, &bytes)?;
        Ok(block.offset)
    }

    pub(super) fn index_set(&mut self, root_field: u64, key: u64, value: u64) -> Result<()> {
        mutation(self, |write| write.set_index(root_field, key, value))
    }

    fn set_index(&mut self, root_field: u64, key: u64, value: u64) -> Result<()> {
        let _profile_span = Span::enter(Phase::StoreDirectory);
        if !root_field.is_multiple_of(8) || Storage::of_address(root_field) != Storage::Retained {
            return Err(Error::Corrupt("metadata index anchor"));
        }
        let leaf = IndexNode {
            bit: LEAF,
            key,
            value,
            children: [0, 0],
        };
        let mut link = root_field;
        let mut offset = self.store.u64(link)?;
        let mut parent_bit = LEAF;
        let mut expected_prefix = 0;
        let mut expected_mask = 0;
        while offset != 0 {
            let node = self.store.index_node(offset, root_field)?;
            if node.key & expected_mask != expected_prefix {
                return Err(Error::Corrupt("metadata index prefix"));
            }
            if node.bit < LEAF && node.bit >= parent_bit {
                return Err(Error::Corrupt("metadata index order"));
            }
            if node.bit == LEAF && node.key == key {
                if node.value != value {
                    self.u64(offset + BLOCK_HEADER + N_VALUE, value)?;
                }
                return Ok(());
            }
            let insertion_bit = if node.bit == LEAF || key & prefix_mask(node.bit) != node.key {
                Some(differing_bit(node.key, key))
            } else {
                None
            };
            if let Some(bit) = insertion_bit {
                if bit >= parent_bit {
                    return Err(Error::Corrupt("metadata index prefix"));
                }
                let new_leaf = self.allocate_index_node(root_field, leaf)?;
                let direction = ((key >> bit) & 1) as usize;
                let mut children = [offset; 2];
                children[direction] = new_leaf;
                let branch = self.allocate_index_node(
                    root_field,
                    IndexNode {
                        bit,
                        key: key & prefix_mask(bit),
                        value: 0,
                        children,
                    },
                )?;
                return self.u64(link, branch);
            }
            let direction = ((key >> node.bit) & 1) as usize;
            expected_mask = prefix_mask(node.bit) | (1 << node.bit);
            expected_prefix = key & expected_mask;
            parent_bit = node.bit;
            link = offset + BLOCK_HEADER + N_CHILDREN + direction as u64 * 8;
            offset = node.children[direction];
        }
        let new_leaf = self.allocate_index_node(root_field, leaf)?;
        self.u64(link, new_leaf)
    }

    pub(super) fn ensure_owner_metadata(&mut self, owner: OwnerId) -> Result<u64> {
        mutation(self, |write| {
            if let Some(payload) = write.store.owner_metadata(owner)? {
                return Ok(payload);
            }
            let block =
                write.alloc_raw(ResourceId::default(), Storage::Retained, METADATA_BYTES)?;
            let payload = block.offset + BLOCK_HEADER;
            let mut bytes = [0; METADATA_BYTES as usize];
            put64(&mut bytes, OWNER_RETIRED as usize, NONE);
            put64(&mut bytes, OWNER_MAGIC_AT as usize, OWNER_MAGIC);
            put64(&mut bytes, OWNER_ID_AT as usize, owner.0);
            write.write(payload, &bytes)?;
            write.index_set(H_OWNER_INDEX, owner.0, block.offset)?;
            write.store.cache_owner_metadata(owner, payload);
            Ok(payload)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VecMemory;

    // Isolated test index in unused header space, never a runtime directory.
    const TEST_INDEX_ANCHOR: u64 = 168;

    #[derive(Default)]
    struct CountedMemory {
        inner: VecMemory,
        reads: std::cell::Cell<u64>,
    }

    impl Memory for CountedMemory {
        fn len(&self) -> u64 {
            self.inner.len()
        }
        fn grow_to(&mut self, new_len: u64) -> Result<()> {
            self.inner.grow_to(new_len)
        }
        fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
            self.reads.set(self.reads.get() + 1);
            self.inner.read(offset, out)
        }
        fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
            self.inner.write(offset, bytes)
        }
    }

    #[test]
    fn maximum_depth_lookup_has_a_fixed_validation_cost() -> Result<()> {
        let mut store = Store::format(CountedMemory::default())?;
        store.write(OwnerId(0), |write| {
            write.index_set(TEST_INDEX_ANCHOR, 0, 10)
        })?;
        for bit in 0..64 {
            store.write(OwnerId(0), |write| {
                write.index_set(TEST_INDEX_ANCHOR, 1 << bit, bit)
            })?;
        }
        let mut offset = store.u64(TEST_INDEX_ANCHOR)?;
        let mut count = 0;
        loop {
            let node = store.index_node(offset, TEST_INDEX_ANCHOR)?;
            count += 1;
            if node.bit == LEAF {
                break;
            }
            offset = node.children[0];
        }
        assert_eq!(count, 65);
        store.memory.reads.set(0);
        assert_eq!(store.index_get(TEST_INDEX_ANCHOR, 0)?, Some(10));
        // One root-pointer read; each small node checks its allocation header,
        // one live-start byte, and its payload. Arena membership uses the
        // geometry admitted at open, without a backend access. These are
        // retained byte accesses, not page faults or IC instruction measurements.
        assert_eq!(store.memory.reads.get(), 1 + 65 * 3);
        Ok(())
    }

    #[test]
    fn exact_keys_zero_values_and_all_branch_bits_survive_reopen() -> Result<()> {
        let mut store = Store::format(VecMemory::new())?;
        let mut expected = BTreeMap::new();
        let mut keys = vec![0, u64::MAX];
        for bit in 0..64 {
            keys.push(1u64 << bit);
            keys.push(!(1u64 << bit));
        }
        let mut state = 0x8ca1_e743_b22d_4c59u64;
        for _ in 0..2048 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            keys.push(state);
        }
        // Isolate the generic index in reserved test header space.
        for (i, &key) in keys.iter().enumerate() {
            let value = i as u64;
            store.write(OwnerId(0), |write| {
                write.index_set(TEST_INDEX_ANCHOR, key, value)
            })?;
            expected.insert(key, value);
        }
        store = Store::open(store.into_memory())?;
        for (&key, &value) in &expected {
            assert_eq!(store.index_get(TEST_INDEX_ANCHOR, key)?, Some(value));
        }
        assert_eq!(store.index_get(TEST_INDEX_ANCHOR, 7)?, None);
        store.write(OwnerId(0), |write| {
            write.index_set(TEST_INDEX_ANCHOR, u64::MAX, 0)
        })?;
        assert_eq!(store.index_get(TEST_INDEX_ANCHOR, u64::MAX)?, Some(0));
        Ok(())
    }

    #[test]
    fn metadata_insert_update_and_owner_creation_roll_back() -> Result<()> {
        let mut store = Store::format(VecMemory::new())?;
        store.write(OwnerId(0), |write| {
            write.index_set(TEST_INDEX_ANCHOR, 9, 17)
        })?;
        let before = store.stats()?;
        assert_eq!(
            crate::test_host::write(&mut store, OwnerId(0), |write| {
                write.index_set(TEST_INDEX_ANCHOR, 9, 99)?;
                write.index_set(TEST_INDEX_ANCHOR, u64::MAX, 45)?;
                write.ensure_owner_metadata(OwnerId(u64::MAX))?;
                Err::<(), _>(Error::InvalidInput("abort index changes"))
            }),
            Err(Error::InvalidInput("abort index changes"))
        );
        assert_eq!(store.stats()?, before);
        store = Store::open(store.into_memory())?;
        assert_eq!(store.index_get(TEST_INDEX_ANCHOR, 9)?, Some(17));
        assert_eq!(store.index_get(TEST_INDEX_ANCHOR, u64::MAX)?, None);
        assert_eq!(store.owner_metadata(OwnerId(u64::MAX))?, None);
        let owner = store.write(OwnerId(0), |write| {
            write.ensure_owner_metadata(OwnerId(u64::MAX))
        })?;
        assert_eq!(store.u64(owner + OWNER_RETIRED)?, NONE);
        assert_eq!(store.u64(owner + OWNER_KINDS)?, 0);
        assert_eq!(store.owner_metadata(OwnerId(u64::MAX))?, Some(owner));
        Ok(())
    }

    #[test]
    fn corrupt_branches_cannot_cycle_or_cross_index_boundaries() -> Result<()> {
        for corruption in 0..3 {
            let mut store = Store::format(VecMemory::new())?;
            store.write(OwnerId(0), |write| {
                write.index_set(TEST_INDEX_ANCHOR, 0, 11)?;
                write.index_set(TEST_INDEX_ANCHOR, 8, 22)?;
                write.index_set(TEST_INDEX_ANCHOR, 9, 33)?;
                write.index_set(H_OWNER_INDEX, 0, 44)
            })?;
            let root = store.u64(TEST_INDEX_ANCHOR)?;
            let inner = store.u64(root + BLOCK_HEADER + N_CHILDREN + 8)?;
            match corruption {
                0 => store
                    .memory
                    .write(inner + BLOCK_HEADER + N_CHILDREN + 8, &root.to_le_bytes())?,
                1 => store
                    .memory
                    .write(inner + BLOCK_HEADER + N_BIT, &3u64.to_le_bytes())?,
                _ => {
                    let other = store.u64(H_OWNER_INDEX)?;
                    store
                        .memory
                        .write(inner + BLOCK_HEADER + N_CHILDREN + 8, &other.to_le_bytes())?;
                }
            }
            assert!(matches!(
                store.index_get(TEST_INDEX_ANCHOR, 9),
                Err(Error::Corrupt(_))
            ));
            assert!(matches!(
                crate::test_host::write(&mut store, OwnerId(0), |write| {
                    write.index_set(TEST_INDEX_ANCHOR, 9, 0)
                }),
                Err(Error::Corrupt(_))
            ));
        }
        Ok(())
    }
}
