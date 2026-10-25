from pathlib import Path
p=Path(__file__).parent/'ver1/crates/cdk-rsx-store/src/storage.rs'
s=p.read_text().replace('use std::cell::RefCell;','use std::cell::RefCell;\nuse std::rc::Rc;')
s=s.replace('    blocks: InlineCache<(ResourceId, BlockId), Block>,\n}', '''    blocks: InlineCache<(ResourceId, BlockId), Block>,
    payloads: InlineCache<(ResourceId, BlockId), (Block, Rc<Vec<u8>>)>,
    payload_bytes: usize,
}''')
needle="    fn block(&self, resource: ResourceId, id: BlockId) -> Result<Block> {"
pos=s.index(needle)
s=s[:pos]+'''    fn remember_payload(&self, key: (ResourceId, BlockId), block: Block, bytes: Vec<u8>) {
        // Immutable Read owns this cache. Rc keeps a lent window alive through
        // nested reads and eviction. Neither mutations nor await can overlap it.
        let cost = bytes.capacity();
        if cost > 16 * 1024 {
            let mut scratch = self.scratch.borrow_mut();
            if bytes.capacity() > scratch.capacity() { *scratch = bytes; }
            return;
        }
        let mut cache = self.cache.borrow_mut();
        if let Some((_, old)) = cache.payloads.remove(&key) { cache.payload_bytes -= old.capacity(); }
        while cache.payload_bytes + cost > 128 * 1024 || cache.payloads.len() >= 128 {
            let (_, (_, old)) = cache.payloads.pop_first().expect("cache accounting");
            cache.payload_bytes -= old.capacity();
        }
        cache.payload_bytes += cost;
        cache.payloads.insert(key, (block, Rc::new(bytes)));
    }
'''+s[pos:]
old='''        let b = self.block(resource, block)?;
        if offset.checked_add(out.len() as u64).ok_or(Error::Bounds)? > b.len {
            return Err(Error::Bounds);
        }
        self.store
            .memory
            .read(block.offset + BLOCK_HEADER + offset, out)
    }
    fn with_bounded_block_bytes('''
new='''        if Storage::of_address(block.offset) == Storage::Stable {
            let end = offset.checked_add(out.len() as u64).ok_or(Error::Bounds)?;
            let fetched = BLOCK_HEADER.checked_add(end).ok_or(Error::Bounds)?;
            if let Some((checked, bytes)) = self.cache.borrow().payloads.get(&(resource, block)).cloned() {
                if end > checked.len { return Err(Error::Bounds); }
                if fetched <= bytes.len() as u64 {
                    out.copy_from_slice(&bytes[(BLOCK_HEADER+offset) as usize..fetched as usize]);
                    return Ok(());
                }
            }
            // Only cold identities need a header read. Coalesce it with the
            // already-bounded selected byte range, then validate before copyout.
            if !self.cache.borrow().blocks.contains_key(&(resource, block)) {
                let storage = self.descriptor_field(resource, |d| d.storage)?;
                if storage != Storage::Stable { return Err(Error::StaleHandle); }
                let (base, relative) = self.store.arena(block.offset)?;
                if fetched > ARENA_DATA-relative { return Err(Error::Bounds); }
                let mut bytes = std::mem::take(&mut *self.scratch.borrow_mut());
                bytes.resize(fetched as usize, 0);
                self.store.memory.read(block.offset, &mut bytes)?;
                let checked = self.store.raw_block_from_header(block.offset, base, relative, &bytes)?;
                if checked.incarnation != block.incarnation { return Err(Error::StaleHandle); }
                if checked.resource != resource { return Err(Error::WrongOwner); }
                if end > checked.len { return Err(Error::Bounds); }
                {
                    let mut cache = self.cache.borrow_mut();
                    if cache.blocks.len() >= 128 { cache.blocks.pop_first(); }
                    cache.blocks.insert((resource, block), checked);
                }
                out.copy_from_slice(&bytes[(BLOCK_HEADER+offset) as usize..]);
                self.remember_payload((resource, block), checked, bytes);
                return Ok(());
            }
        }
        let b = self.block(resource, block)?;
        if offset.checked_add(out.len() as u64).ok_or(Error::Bounds)? > b.len {
            return Err(Error::Bounds);
        }
        self.store
            .memory
            .read(block.offset + BLOCK_HEADER + offset, out)
    }
    fn with_bounded_block_bytes('''
assert s.count(old)==1;s=s.replace(old,new)
old='''        let storage = self.descriptor_field(resource, |d| d.storage)?;
        if storage != Storage::of_address(block.offset) { return Err(Error::StaleHandle); }
        if storage == Storage::Stable && !self.cache.borrow().blocks.contains_key(&(resource, block)) {'''
new='''        if Storage::of_address(block.offset) == Storage::Stable {
            let cached = self.cache.borrow().payloads.get(&(resource, block)).cloned();
            if let Some((checked, bytes)) = cached {
                if checked.len < minimum || checked.len > maximum { return Err(Error::Corrupt("block allocation length")); }
                let end = (BLOCK_HEADER + checked.len) as usize;
                if end <= bytes.len() { return f(&bytes[BLOCK_HEADER as usize..end]); }
            }
        }
        if Storage::of_address(block.offset) == Storage::Stable && !self.cache.borrow().blocks.contains_key(&(resource, block)) {
            let storage = self.descriptor_field(resource, |d| d.storage)?;
            if storage != Storage::Stable { return Err(Error::StaleHandle); }'''
assert s.count(old)==1;s=s.replace(old,new)
s=s.replace('''            let result = (|| {
                self.store.memory.read(block.offset, &mut bytes)?;''','''            let mut checked_for_cache = None;
            let result = (|| {
                self.store.memory.read(block.offset, &mut bytes)?;''',1)
s=s.replace('''                f(&bytes[BLOCK_HEADER as usize..end])
            })();
            let mut cached = self.scratch.borrow_mut();
            if bytes.capacity() > cached.capacity() { *cached = bytes; }
            return result;''','''                checked_for_cache = Some(checked);
                f(&bytes[BLOCK_HEADER as usize..end])
            })();
            if let Some(checked) = checked_for_cache {
                self.remember_payload((resource, block), checked, bytes);
            } else {
                let mut cached = self.scratch.borrow_mut();
                if bytes.capacity() > cached.capacity() { *cached = bytes; }
            }
            return result;''',1)
p.write_text(s)
p=Path(__file__).parent/'bench/runner/src/main.rs';s=p.read_text().replace('rsx-proof-retained','rsx-cached-retained').replace('rsx-proof-stable','rsx-cached-stable').replace('checked resource proof plus bounded coalesced node reads','bounded coalesced nodes and value ranges with immutable Read cache');p.write_text(s)
