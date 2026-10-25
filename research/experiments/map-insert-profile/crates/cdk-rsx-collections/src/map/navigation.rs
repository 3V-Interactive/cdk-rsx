//! Ordered navigation over the existing forward-linked B+ tree layout.
use super::*;

struct Ancestor {
    children: Vec<BlockId>,
    index: usize,
}

/// A bounded reverse traversal with one transient ancestor stack.
///
/// Moving to the previous leaf walks the saved branch path rather than seeking
/// from the root for every entry. Entry steps prefetch at most 4 KiB of the same
/// leaf's payload; key-only steps do not read payloads. Mutation invalidates the
/// cursor. A structural read error requires creating a fresh cursor.
pub struct MapReverseCursor<K, V> {
    map: Map<K, V>,
    revision: u64,
    ancestors: Vec<Ancestor>,
    entries: VecDeque<CursorEntry<K>>,
    slab: Option<BlockId>,
    window: Vec<u8>,
    window_offset: u32,
    failure: Option<Error>,
}

enum KeyLookup<K> {
    Found(Option<(K, Payload)>),
    Child(BlockId),
}

impl<K: Codec + Ord, V: Codec> Map<K, V> {
    /// Return the stored key and value in one tree search.
    ///
    /// The returned key is the map's representative, which can differ from the
    /// requested key when their ordering compares equal.
    pub fn get_key_value<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        key: &K,
    ) -> Result<Option<(K, V)>> {
        let Some(mut block) = self.meta(store)?.root else {
            return Ok(None);
        };
        let layout = Layout::of::<K, V>();
        for _ in 0..MAX_HEIGHT {
            let step = self.with_node_bytes(store, block, |bytes| {
                let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
                let mut decoder = Decoder {
                    bytes: &bytes[HEADER..],
                };
                match bytes[4] {
                    0 => {
                        if count > layout.leaf_cap {
                            return Err(Error::Corrupt("map leaf count"));
                        }
                        let slab = decode_block(&bytes[32..48]);
                        for _ in 0..count {
                            let key_len = decoder.u16()? as usize;
                            let offset = decoder.u32()?;
                            let len = decoder.u32()?;
                            let refs = decoder.u16()?;
                            if key_len > K::MAX_SIZE
                                || len as usize > V::MAX_SIZE
                                || refs as usize > layout.refs
                            {
                                return Err(Error::Corrupt("map leaf entry bounds"));
                            }
                            let encoded = decoder.take(key_len)?;
                            match K::compare_encoded(encoded, key)? {
                                core::cmp::Ordering::Equal => {
                                    return Ok(KeyLookup::Found(Some((
                                        K::decode(encoded)?,
                                        Payload::Stored {
                                            block: slab,
                                            offset,
                                            len,
                                            refs,
                                        },
                                    ))));
                                }
                                core::cmp::Ordering::Greater => {
                                    return Ok(KeyLookup::Found(None));
                                }
                                core::cmp::Ordering::Less => (),
                            }
                        }
                        Ok(KeyLookup::Found(None))
                    }
                    1 => {
                        if count > layout.branch_cap {
                            return Err(Error::Corrupt("map branch count"));
                        }
                        let mut child = decoder.block()?;
                        for _ in 0..count {
                            let len = decoder.u16()? as usize;
                            if len > K::MAX_SIZE {
                                return Err(Error::Corrupt("map separator bounds"));
                            }
                            let ordering = K::compare_encoded(decoder.take(len)?, key)?;
                            let right = decoder.block()?;
                            if ordering.is_gt() {
                                break;
                            }
                            child = right;
                        }
                        Ok(KeyLookup::Child(child))
                    }
                    _ => Err(Error::Corrupt("map node kind")),
                }
            })?;
            match step {
                KeyLookup::Child(child) => block = child,
                KeyLookup::Found(entry) => {
                    return entry
                        .map(|(key, payload)| Ok((key, self.read_value(store, &payload)?)))
                        .transpose();
                }
            }
        }
        Err(Error::Corrupt("map height"))
    }

    /// Start descending traversal at the greatest key allowed by `upper`.
    pub fn reverse_cursor<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        upper: Bound<&K>,
    ) -> Result<MapReverseCursor<K, V>> {
        let meta = self.meta(store)?;
        let mut cursor = MapReverseCursor {
            map: *self,
            revision: meta.revision,
            ancestors: Vec::new(),
            entries: VecDeque::new(),
            slab: None,
            window: Vec::new(),
            window_offset: 0,
            failure: None,
        };
        if let Some(block) = meta.root {
            cursor.descend(store, block, upper)?;
            while cursor.entries.back().is_some_and(|entry| match upper {
                Bound::Included(key) => &entry.key > key,
                Bound::Excluded(key) => &entry.key >= key,
                Bound::Unbounded => false,
            }) {
                cursor.entries.pop_back();
            }
        }
        Ok(cursor)
    }

    /// Read a bounded descending page, without fetching values below `lower`.
    pub fn reverse_range<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<(K, V)>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let mut cursor = self.reverse_cursor(store, upper)?;
        let mut out = Vec::with_capacity(limit.min(32));
        while out.len() < limit {
            let Some(entry) = cursor.next_bounded_admitted(store, lower)? else {
                break;
            };
            out.push(entry);
        }
        Ok(out)
    }

    /// Read descending keys without requesting value or reference-ledger bytes.
    pub fn reverse_keys<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        lower: Bound<&K>,
        upper: Bound<&K>,
        limit: usize,
    ) -> Result<Vec<K>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let mut cursor = self.reverse_cursor(store, upper)?;
        let mut out = Vec::with_capacity(limit.min(32));
        while out.len() < limit {
            let Some(key) = cursor.next_key_admitted(store)? else {
                break;
            };
            if below_lower(&key, lower) {
                break;
            }
            out.push(key);
        }
        Ok(out)
    }
}

fn below_lower<K: Ord>(key: &K, lower: Bound<&K>) -> bool {
    match lower {
        Bound::Included(start) => key < start,
        Bound::Excluded(start) => key <= start,
        Bound::Unbounded => false,
    }
}

impl<K: Codec + Ord, V: Codec> MapReverseCursor<K, V> {
    fn check_revision<S: StoreRead + ?Sized>(&self, store: &S) -> Result<()> {
        if self.map.meta(store)?.revision != self.revision {
            return Err(Error::StaleCursor);
        }
        Ok(())
    }

    fn descend<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        mut block: BlockId,
        upper: Bound<&K>,
    ) -> Result<()> {
        let layout = Layout::of::<K, V>();
        loop {
            if self.ancestors.len() >= MAX_HEIGHT {
                return Err(Error::Corrupt("map height"));
            }
            let child = self.map.with_node_bytes(store, block, |bytes| {
                if bytes[4] == 0 {
                    let (slab, _) =
                        Map::<K, V>::decode_cursor_leaf(bytes, layout, &mut self.entries)?;
                    self.slab = slab;
                    self.window.clear();
                    Ok(None)
                } else {
                    match Map::<K, V>::decode_node(bytes, layout)? {
                        Node::Branch { keys, children } => {
                            let index = match upper {
                                Bound::Included(key) | Bound::Excluded(key) => {
                                    keys.partition_point(|separator| &separator.value <= key)
                                }
                                Bound::Unbounded => children.len() - 1,
                            };
                            let child = children[index];
                            self.ancestors.push(Ancestor { children, index });
                            Ok(Some(child))
                        }
                        Node::Leaf { .. } => unreachable!(),
                    }
                }
            })?;
            match child {
                Some(child) => block = child,
                None => return Ok(()),
            }
        }
    }

    fn prepare_leaf<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<()> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        while self.entries.is_empty() {
            let Some(ancestor) = self.ancestors.last_mut() else {
                return Ok(());
            };
            if ancestor.index == 0 {
                self.ancestors.pop();
                continue;
            }
            ancestor.index -= 1;
            let child = ancestor.children[ancestor.index];
            if let Err(error) = self.descend(store, child, Bound::Unbounded) {
                // The saved path has advanced. Do not expose partially decoded
                // keys or silently skip a failed subtree if the caller retries.
                self.entries.clear();
                self.window.clear();
                self.slab = None;
                self.failure = Some(error.clone());
                return Err(error);
            }
        }
        Ok(())
    }

    fn take_entry<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        prefetch: bool,
    ) -> Result<Option<(K, V)>> {
        let Some(entry) = self.entries.back() else {
            return Ok(None);
        };
        let value = if entry.len == 0 {
            V::decode(&[])?
        } else {
            let block = self
                .slab
                .ok_or(Error::Corrupt("missing map payload slab"))?;
            if !prefetch {
                cdk_rsx_store::storage::read_block_with(
                    store,
                    self.map.id,
                    block,
                    u64::from(entry.offset),
                    entry.len as usize,
                    V::decode,
                )?
            } else {
                let end = entry.offset as usize + entry.len as usize;
                if entry.offset < self.window_offset
                    || end > self.window_offset as usize + self.window.len()
                {
                    let mut start = entry.offset;
                    for previous in self.entries.iter().rev().skip(1) {
                        if end - previous.offset as usize > CURSOR_WINDOW_BYTES {
                            break;
                        }
                        start = previous.offset;
                    }
                    cdk_rsx_store::storage::read_window_into(
                        store,
                        self.map.id,
                        block,
                        u64::from(start),
                        end - start as usize,
                        CURSOR_WINDOW_BYTES,
                        &mut self.window,
                    )?;
                    self.window_offset = start;
                }
                let offset = (entry.offset - self.window_offset) as usize;
                V::decode(&self.window[offset..offset + entry.len as usize])?
            }
        };
        let entry = self.entries.pop_back().unwrap();
        Ok(Some((entry.key, value)))
    }

    /// Return the next descending entry, rejecting a mutation since creation.
    pub fn next<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<(K, V)>> {
        self.check_revision(store)?;
        self.next_admitted(store)
    }

    /// Return the next descending entry allowed by `lower`, fetching only that
    /// entry's value. A key below the bound is left unconsumed.
    pub fn next_bounded<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        lower: Bound<&K>,
    ) -> Result<Option<(K, V)>> {
        self.check_revision(store)?;
        self.next_bounded_admitted(store, lower)
    }

    pub(crate) fn next_bounded_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
        lower: Bound<&K>,
    ) -> Result<Option<(K, V)>> {
        self.prepare_leaf(store)?;
        if self
            .entries
            .back()
            .is_some_and(|entry| below_lower(&entry.key, lower))
        {
            return Ok(None);
        }
        self.take_entry(store, false)
    }

    /// Reuse admission only within an uninterrupted immutable read capability.
    pub(crate) fn next_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
    ) -> Result<Option<(K, V)>> {
        self.prepare_leaf(store)?;
        self.take_entry(store, true)
    }

    /// Advance without reading the next entry's value or reference ledger.
    pub fn next_key<S: StoreRead + ?Sized>(&mut self, store: &S) -> Result<Option<K>> {
        self.check_revision(store)?;
        self.next_key_admitted(store)
    }

    pub(crate) fn next_key_admitted<S: StoreRead + ?Sized>(
        &mut self,
        store: &S,
    ) -> Result<Option<K>> {
        self.prepare_leaf(store)?;
        Ok(self.entries.pop_back().map(|entry| entry.key))
    }
}
