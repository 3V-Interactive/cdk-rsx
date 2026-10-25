//! Fixed, reference-free values keep their slots when index keys move.
use super::*;

impl<K: Codec + Ord, V: Codec> Map<K, V> {
    /// Reuse the existing slab without reading unchanged values. Cross-slab
    /// merges and exhausted capacity use the ordinary gather/repack path.
    pub(super) fn save_slots<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        block: NodeId,
        entries: &[Entry<K>],
        next: Option<NodeId>,
        slab: Slab,
        layout: Layout,
    ) -> Result<bool> {
        let Some(width) = Profile::<K, V>::SLOT_SIZE else {
            return Ok(false);
        };
        if entries.is_empty() {
            return Ok(false);
        }
        let mut occupied = 0u32;
        for entry in entries {
            if let Payload::Stored { block, offset, .. } = entry.payload {
                if block != Some(slab.block) {
                    return Ok(false);
                }
                // Codec constants prove width/reference shape; our writers
                // produce distinct aligned slots. Only their dynamic index
                // needs a checked shift while computing the occupied set.
                let slot = offset as usize / width;
                occupied |= 1u32
                    .checked_shl(slot as u32)
                    .ok_or(Error::Corrupt("map value slot"))?;
            }
        }
        let available = (slab.capacity as usize / width).min(layout.leaf_cap);
        if entries.len() > available {
            return Ok(false);
        }
        let mut bytes = Vec::with_capacity(layout.leaf_bytes);
        bytes.resize(HEADER, 0);
        bytes[..4].copy_from_slice(&MAGIC.to_le_bytes());
        bytes[5..7].copy_from_slice(&(entries.len() as u16).to_le_bytes());
        if let Some(next) = next {
            put_block_at(&mut bytes[8..24], next.0);
        }
        bytes[28..32].copy_from_slice(&slab.capacity.to_le_bytes());
        put_block_at(&mut bytes[32..48], slab.block);
        let mut writes = Vec::with_capacity(2);
        for entry in entries {
            let offset = match &entry.payload {
                Payload::Stored { offset, .. } => *offset,
                Payload::New { value, .. } => {
                    let slot = (!occupied).trailing_zeros() as usize;
                    if slot >= available {
                        return Ok(false);
                    }
                    occupied |= 1 << slot;
                    let offset = slot * width;
                    writes.push(PrivateWrite {
                        address: slab.block.payload_address()?,
                        offset: offset as u64,
                        data: value,
                    });
                    offset as u32
                }
            };
            bytes.extend_from_slice(&(entry.key.bytes.len() as u16).to_le_bytes());
            bytes.extend_from_slice(&offset.to_le_bytes());
            bytes.extend_from_slice(&(width as u32).to_le_bytes());
            bytes.extend_from_slice(&0u16.to_le_bytes());
            bytes.extend_from_slice(&entry.key.bytes);
        }
        let size = bytes.len() as u32;
        bytes[24..28].copy_from_slice(&size.to_le_bytes());
        writes.push(PrivateWrite {
            address: block.allocation().payload_address()?,
            offset: 0,
            data: &bytes,
        });
        // SAFETY: both allocations belong to the admitted live leaf. Compiled
        // entry bounds fit its index; available slots come from the exact slab
        // capacity. Private writes still publish the Store resource revision.
        unsafe {
            store.write_private_blocks(self.id, &writes, None)?;
        }
        Ok(true)
    }
}
