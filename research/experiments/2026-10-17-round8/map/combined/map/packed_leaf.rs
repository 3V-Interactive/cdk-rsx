//! Fixed leaf indexes stay encoded during search and fitting slot updates.
use super::*;

pub(super) struct PackedLeaf {
    bytes: Vec<u8>,
    position: core::result::Result<usize, usize>,
    offset: u32,
}
pub(super) enum InsertionNode<K> {
    Generic(RoutedNode<K>),
    Packed(PackedLeaf),
}

pub(super) struct PackedLocation {
    block: NodeId,
    key_offset: usize,
    pub(super) payload: Payload,
}
enum PackedLookup {
    Found(Option<PackedLocation>),
    Child(NodeId),
}

impl<K: Codec + Ord, V: Codec> Map<K, V> {
    // Empty fixed values also qualify: Set indexes need no payload allocation.
    pub(crate) const PACKED_LEAF: Option<(usize, usize)> = match (
        K::FIXED_SIZE,
        Profile::<K, V>::VALUE_FIXED,
        K::REFERENCE_DEPTH,
        V::REFERENCE_DEPTH,
    ) {
        (Some(key), Some(value), Some(0), Some(0)) => Some((key, value)),
        _ => None,
    };

    // Borrow the encoded index throughout descent. Only the chosen payload
    // address leaves the callback; neither the leaf nor unrelated keys is copied.
    pub(super) fn locate_packed_slot<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        key: &K,
    ) -> Result<Option<PackedLocation>> {
        let Some(mut block) = self.meta(store)?.root.map(NodeId::root) else {
            return Ok(None);
        };
        let layout = Layout::of::<K, V>();
        for _ in 0..MAX_HEIGHT {
            let next = self.with_node_bytes(store, block, |bytes| match bytes[4] {
                0 => Ok(PackedLookup::Found(
                    Self::lookup_leaf(bytes, key, layout)?.map(|(encoded, payload)| {
                        PackedLocation {
                            block,
                            key_offset: encoded.as_ptr() as usize - bytes.as_ptr() as usize,
                            payload,
                        }
                    }),
                )),
                1 => Ok(PackedLookup::Child(
                    Self::route_branch(bytes, BranchPosition::Key(key), layout)?.1,
                )),
                _ => Err(Error::Corrupt("map node kind")),
            })?;
            match next {
                PackedLookup::Found(slot) => return Ok(slot),
                PackedLookup::Child(child) => block = child,
            }
        }
        Err(Error::Corrupt("map height"))
    }

    pub(super) fn rewrite_packed_slot<S: StoreWrite + ?Sized>(
        &self,
        store: &mut S,
        slot: PackedLocation,
        key: Option<K>,
        value: V,
    ) -> Result<()> {
        mutation(store, |store| {
            let (key_width, value_width) = Self::PACKED_LEAF.unwrap();
            let mut value_bytes = vec![0; value_width];
            Profile::<K, V>::encode_slot_value(&value, &mut value_bytes)?;
            let key_bytes = key.as_ref().map(EncodedBytes::from_value).transpose()?;
            let Payload::Stored { block, offset, .. } = slot.payload else {
                unreachable!()
            };
            // A zero-width value needs no slab, but still publishes a revision.
            let (address, offset) = match block {
                Some(block) => (block.payload_address()?, u64::from(offset)),
                None if value_width == 0 => (slot.block.allocation().payload_address()?, 0),
                None => return Err(Error::Corrupt("missing map payload slab")),
            };
            let value_write = PrivateWrite {
                address,
                offset,
                data: &value_bytes,
            };
            // SAFETY: lookup admitted the live leaf and its selected payload.
            // Exact fixed codec widths preserve the existing index/slab extents;
            // the exclusive access holds no borrowed payload through publication.
            // Reference-free codecs need no edge changes. Store publishes one
            // revision even for a zero-width edit, invalidating saved cursors.
            unsafe {
                if let Some(key_bytes) = key_bytes {
                    if key_bytes.len() != key_width {
                        return Err(Error::Codec("wrong fixed map key length"));
                    }
                    store.write_private_blocks(
                        self.id,
                        &[
                            value_write,
                            PrivateWrite {
                                address: slot.block.allocation().payload_address()?,
                                offset: slot.key_offset as u64,
                                data: &key_bytes,
                            },
                        ],
                        None,
                    )
                } else {
                    store.write_private_blocks(self.id, &[value_write], None)
                }
            }
        })
    }

    fn fixed_leaf_position(
        bytes: &[u8],
        key: &K,
        count: usize,
        width: usize,
    ) -> Result<core::result::Result<usize, usize>> {
        let stride = 12 + width;
        if bytes.len() != HEADER + count * stride {
            return Err(Error::Corrupt("map fixed leaf length"));
        }
        let mut lo = 0;
        let mut hi = count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let start = HEADER + mid * stride + 12;
            match K::compare_encoded(&bytes[start..start + width], key)? {
                core::cmp::Ordering::Less => lo = mid + 1,
                core::cmp::Ordering::Equal => return Ok(Ok(mid)),
                core::cmp::Ordering::Greater => hi = mid,
            }
        }
        Ok(Err(lo))
    }

    pub(super) fn lookup_leaf<'a>(
        bytes: &'a [u8],
        key: &K,
        layout: Layout,
    ) -> Result<Option<(&'a [u8], Payload)>> {
        let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
        if count > layout.leaf_cap {
            return Err(Error::Corrupt("map leaf count"));
        }
        let slab = decode_block(&bytes[32..48]);
        if let Some(width) = K::FIXED_SIZE {
            let Ok(index) = Self::fixed_leaf_position(bytes, key, count, width)? else {
                return Ok(None);
            };
            let start = HEADER + index * (12 + width);
            let offset = u32::from_le_bytes(bytes[start + 2..start + 6].try_into().unwrap());
            let len = u32::from_le_bytes(bytes[start + 6..start + 10].try_into().unwrap());
            let refs = u16::from_le_bytes(bytes[start + 10..start + 12].try_into().unwrap());
            if len as usize > Profile::<K, V>::VALUE_MAX || refs as usize > layout.refs {
                return Err(Error::Corrupt("map leaf entry bounds"));
            }
            return Ok(Some((
                &bytes[start + 12..start + 12 + width],
                Payload::Stored {
                    block: slab,
                    offset,
                    len,
                    refs,
                },
            )));
        }
        let mut decoder = Decoder {
            bytes: &bytes[HEADER..],
        };
        for _ in 0..count {
            let width = decoder.u16()? as usize;
            let offset = decoder.u32()?;
            let len = decoder.u32()?;
            let refs = decoder.u16()?;
            if width > K::MAX_SIZE
                || len as usize > Profile::<K, V>::VALUE_MAX
                || refs as usize > layout.refs
            {
                return Err(Error::Corrupt("map leaf entry bounds"));
            }
            let encoded = decoder.take(width)?;
            match K::compare_encoded(encoded, key)? {
                core::cmp::Ordering::Equal => {
                    return Ok(Some((
                        encoded,
                        Payload::Stored {
                            block: slab,
                            offset,
                            len,
                            refs,
                        },
                    )));
                }
                core::cmp::Ordering::Greater => return Ok(None),
                core::cmp::Ordering::Less => (),
            }
        }
        Ok(None)
    }

    pub(super) fn load_for_insert<S: StoreRead + ?Sized>(
        &self,
        store: &S,
        block: NodeId,
        key: &K,
        layout: Layout,
    ) -> Result<InsertionNode<K>> {
        let Some((key_width, value_width)) = Self::PACKED_LEAF else {
            return Ok(InsertionNode::Generic(
                self.load_for_position(store, block, key, layout)?,
            ));
        };
        self.with_node_bytes(store, block, |bytes| {
            if bytes[4] == 0 {
                let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
                if count > layout.leaf_cap {
                    return Err(Error::Corrupt("map leaf count"));
                }
                let position = Self::fixed_leaf_position(bytes, key, count, key_width)?;
                // A split needs the ordinary node model, before any writes.
                if position.is_ok() || count < layout.leaf_cap {
                    let offset = if value_width == 0 {
                        Some(0)
                    } else {
                        let slab =
                            decode_slab(bytes).ok_or(Error::Corrupt("missing map payload slab"))?;
                        if let Ok(index) = position {
                            let start = HEADER + index * (12 + key_width) + 2;
                            let offset =
                                u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap());
                            if offset as usize + value_width > slab.capacity as usize {
                                return Err(Error::Corrupt("map value slot"));
                            }
                            Some(offset)
                        } else {
                            let mut occupied = 0u32;
                            for index in 0..count {
                                let start = HEADER + index * (12 + key_width) + 2;
                                let offset =
                                    u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap());
                                let slot = offset as usize / value_width;
                                occupied |= 1u32
                                    .checked_shl(slot as u32)
                                    .ok_or(Error::Corrupt("map value slot"))?;
                            }
                            let slot = (!occupied).trailing_zeros() as usize;
                            let available =
                                (slab.capacity as usize / value_width).min(layout.leaf_cap);
                            (slot < available).then_some((slot * value_width) as u32)
                        }
                    };
                    if let Some(offset) = offset {
                        let mut owned = Vec::with_capacity(
                            bytes.len() + usize::from(position.is_err()) * (12 + key_width),
                        );
                        owned.extend_from_slice(bytes);
                        return Ok(InsertionNode::Packed(PackedLeaf {
                            bytes: owned,
                            position,
                            offset,
                        }));
                    }
                }
            }
            Ok(InsertionNode::Generic(Self::decode_for_position(
                bytes, key, layout,
            )?))
        })
    }

    pub(super) fn insert_packed_leaf<S: StoreWrite + ?Sized, F>(
        &self,
        store: &mut S,
        block: NodeId,
        mut leaf: PackedLeaf,
        entry: Entry<K>,
        observe: &mut F,
    ) -> Result<bool>
    where
        F: FnMut(&S, &Payload) -> Result<()>,
    {
        let (key_width, value_width) = Self::PACKED_LEAF.unwrap();
        let stride = 12 + key_width;
        let inserted = leaf.position.is_err();
        let index = match leaf.position {
            Ok(index) => {
                observe(
                    store,
                    &Payload::Stored {
                        block: decode_block(&leaf.bytes[32..48]),
                        offset: leaf.offset,
                        len: value_width as u32,
                        refs: 0,
                    },
                )?;
                index
            }
            Err(index) => {
                let start = HEADER + index * stride;
                let old_len = leaf.bytes.len();
                leaf.bytes.resize(old_len + stride, 0);
                leaf.bytes.copy_within(start..old_len, start + stride);
                let count = (leaf.bytes.len() - HEADER) / stride;
                leaf.bytes[5..7].copy_from_slice(&(count as u16).to_le_bytes());
                let size = leaf.bytes.len() as u32;
                leaf.bytes[24..28].copy_from_slice(&size.to_le_bytes());
                index
            }
        };
        let start = HEADER + index * stride;
        leaf.bytes[start..start + 2].copy_from_slice(&(key_width as u16).to_le_bytes());
        leaf.bytes[start + 2..start + 6].copy_from_slice(&leaf.offset.to_le_bytes());
        leaf.bytes[start + 6..start + 10].copy_from_slice(&(value_width as u32).to_le_bytes());
        leaf.bytes[start + 10..start + 12].fill(0);
        leaf.bytes[start + 12..start + stride].copy_from_slice(&entry.key.bytes);
        let index_write = PrivateWrite {
            address: block.allocation().payload_address()?,
            offset: 0,
            data: &leaf.bytes,
        };
        let Payload::New { value, .. } = entry.payload else {
            unreachable!()
        };
        // SAFETY: the admitted live leaf has its compiled index extent. Compact
        // roots promote before insertion; full leaves use the split path. The
        // selected/free payload slot fits the saved exact slab capacity. Fixed
        // reference-free codecs require no edge changes. No backing borrow
        // survives, and ordinary private writes publish the resource revision.
        unsafe {
            if value_width == 0 {
                store.write_private_blocks(self.id, &[index_write], None)?;
            } else {
                let slab = decode_slab(&leaf.bytes).unwrap();
                store.write_private_blocks(
                    self.id,
                    &[
                        PrivateWrite {
                            address: slab.block.payload_address()?,
                            offset: leaf.offset as u64,
                            data: &value,
                        },
                        index_write,
                    ],
                    None,
                )?;
            }
        }
        Ok(inserted)
    }
}
