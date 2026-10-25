//! Mutable branch separators stay encoded. Fixed-width branches move whole
//! encoded ranges instead of decoding keys and rebuilding every child record.
use super::*;

pub(super) enum Branch {
    Packed {
        bytes: Vec<u8>,
        width: usize,
    },
    Variable {
        keys: Vec<EncodedBytes>,
        children: Vec<NodeId>,
    },
}

impl Branch {
    pub(super) fn new(width: Option<usize>, left: NodeId) -> Self {
        match width {
            Some(width) => {
                let mut bytes = vec![0; HEADER];
                bytes[..4].copy_from_slice(&MAGIC.to_le_bytes());
                bytes[4] = 1;
                append_block(&mut bytes, left.0);
                Self::set_count(&mut bytes, 0);
                Self::Packed { bytes, width }
            }
            None => Self::Variable {
                keys: Vec::new(),
                children: vec![left],
            },
        }
    }

    pub(super) fn decode<K: Codec>(bytes: &[u8], layout: Layout) -> Result<Self> {
        let count = u16::from_le_bytes(bytes[5..7].try_into().unwrap()) as usize;
        if count > layout.branch_cap {
            return Err(Error::Corrupt("map branch count"));
        }
        if let Some(width) = K::FIXED_SIZE {
            if bytes.len() != HEADER + 16 + count * (18 + width) {
                return Err(Error::Corrupt("map fixed branch length"));
            }
            return Ok(Self::Packed {
                bytes: bytes.to_vec(),
                width,
            });
        }
        let mut decoder = Decoder {
            bytes: &bytes[HEADER..],
        };
        let mut keys = Vec::with_capacity(count);
        let mut children = Vec::with_capacity(count + 1);
        children.push(decoder.block()?);
        for _ in 0..count {
            let len = decoder.u16()? as usize;
            if len > K::MAX_SIZE {
                return Err(Error::Corrupt("map separator bounds"));
            }
            keys.push(EncodedBytes::from_slice(decoder.take(len)?));
            children.push(decoder.block()?);
        }
        if !decoder.bytes.is_empty() {
            return Err(Error::Corrupt("map trailing bytes"));
        }
        Ok(Self::Variable { keys, children })
    }

    pub(super) fn count(&self) -> usize {
        match self {
            Self::Packed { bytes, width } => (bytes.len() - HEADER - 16) / (18 + width),
            Self::Variable { keys, .. } => keys.len(),
        }
    }

    pub(super) fn child(&self, index: usize) -> Result<NodeId> {
        match self {
            Self::Packed { bytes, width } => {
                let offset = HEADER + index * (18 + width);
                decode_link(&bytes[offset..offset + 16])?
                    .ok_or(Error::Corrupt("missing map branch child"))
            }
            Self::Variable { children, .. } => Ok(children[index]),
        }
    }

    pub(super) fn children(&self) -> Result<Vec<NodeId>> {
        (0..=self.count()).map(|index| self.child(index)).collect()
    }

    pub(super) fn key(&self, index: usize) -> EncodedBytes {
        match self {
            Self::Packed { bytes, width } => {
                let offset = HEADER + 18 + index * (18 + width);
                EncodedBytes::from_slice(&bytes[offset..offset + width])
            }
            Self::Variable { keys, .. } => keys[index].clone(),
        }
    }

    pub(super) fn replace_key(&mut self, index: usize, key: EncodedBytes) -> EncodedBytes {
        match self {
            Self::Packed { bytes, width } => {
                let offset = HEADER + 18 + index * (18 + *width);
                let old = EncodedBytes::from_slice(&bytes[offset..offset + *width]);
                bytes[offset..offset + *width].copy_from_slice(&key);
                old
            }
            Self::Variable { keys, .. } => core::mem::replace(&mut keys[index], key),
        }
    }

    pub(super) fn insert(&mut self, index: usize, key: EncodedBytes, right: NodeId) {
        match self {
            Self::Packed { bytes, width } => {
                let stride = 18 + *width;
                let offset = HEADER + 16 + index * stride;
                let old_len = bytes.len();
                bytes.resize(old_len + stride, 0);
                bytes.copy_within(offset..old_len, offset + stride);
                bytes[offset..offset + 2].copy_from_slice(&(*width as u16).to_le_bytes());
                bytes[offset + 2..offset + 2 + *width].copy_from_slice(&key);
                put_block_at(&mut bytes[offset + 2 + *width..offset + stride], right.0);
                Self::set_count(bytes, (old_len - HEADER - 16) / stride + 1);
            }
            Self::Variable { keys, children } => {
                keys.insert(index, key);
                children.insert(index + 1, right);
            }
        }
    }

    pub(super) fn remove(&mut self, index: usize) -> (EncodedBytes, NodeId) {
        let key = self.key(index);
        let right = self.child(index + 1).expect("live branch child");
        match self {
            Self::Packed { bytes, width } => {
                let stride = 18 + *width;
                let offset = HEADER + 16 + index * stride;
                bytes.copy_within(offset + stride.., offset);
                bytes.truncate(bytes.len() - stride);
                let count = (bytes.len() - HEADER - 16) / stride;
                Self::set_count(bytes, count);
            }
            Self::Variable { keys, children } => {
                keys.remove(index);
                children.remove(index + 1);
            }
        }
        (key, right)
    }

    pub(super) fn pop_back(&mut self) -> (EncodedBytes, NodeId) {
        self.remove(self.count() - 1)
    }

    pub(super) fn pop_front(&mut self) -> (NodeId, EncodedBytes) {
        let left = self.child(0).expect("live branch child");
        let (key, right) = self.remove(0);
        match self {
            Self::Packed { bytes, .. } => put_block_at(&mut bytes[HEADER..HEADER + 16], right.0),
            Self::Variable { children, .. } => children[0] = right,
        }
        (left, key)
    }

    pub(super) fn prepend(&mut self, left: NodeId, key: EncodedBytes) {
        let old_left = self.child(0).expect("live branch child");
        self.insert(0, key, old_left);
        match self {
            Self::Packed { bytes, .. } => put_block_at(&mut bytes[HEADER..HEADER + 16], left.0),
            Self::Variable { children, .. } => children[0] = left,
        }
    }

    pub(super) fn split(&mut self) -> (EncodedBytes, Self) {
        let mid = self.count() / 2;
        match self {
            Self::Packed { bytes, width } => {
                let stride = 18 + *width;
                let separator = HEADER + 18 + mid * stride;
                let key = EncodedBytes::from_slice(&bytes[separator..separator + *width]);
                let right_start = HEADER + (mid + 1) * stride;
                let mut right = bytes[..HEADER].to_vec();
                right.extend_from_slice(&bytes[right_start..]);
                bytes.truncate(HEADER + 16 + mid * stride);
                Self::set_count(bytes, mid);
                let right_count = (right.len() - HEADER - 16) / stride;
                Self::set_count(&mut right, right_count);
                (
                    key,
                    Self::Packed {
                        bytes: right,
                        width: *width,
                    },
                )
            }
            Self::Variable { keys, children } => {
                let right_keys = keys.split_off(mid + 1);
                let key = keys.pop().unwrap();
                let right_children = children.split_off(mid + 1);
                (
                    key,
                    Self::Variable {
                        keys: right_keys,
                        children: right_children,
                    },
                )
            }
        }
    }

    pub(super) fn append(&mut self, separator: EncodedBytes, right: Self) {
        match (self, right) {
            (Self::Packed { bytes, width }, Self::Packed { bytes: right, .. }) => {
                bytes.extend_from_slice(&(*width as u16).to_le_bytes());
                bytes.extend_from_slice(&separator);
                bytes.extend_from_slice(&right[HEADER..]);
                let count = (bytes.len() - HEADER - 16) / (18 + *width);
                Self::set_count(bytes, count);
            }
            (
                Self::Variable { keys, children },
                Self::Variable {
                    keys: right_keys,
                    children: right_children,
                },
            ) => {
                keys.push(separator);
                keys.extend(right_keys);
                children.extend(right_children);
            }
            _ => unreachable!("branch codec profile is fixed for a map"),
        }
    }

    pub(super) fn with_bytes<T>(&self, f: impl FnOnce(&[u8]) -> Result<T>) -> Result<T> {
        match self {
            Self::Packed { bytes, .. } => f(bytes),
            Self::Variable { keys, children } => {
                let mut bytes = vec![0; HEADER];
                bytes[..4].copy_from_slice(&MAGIC.to_le_bytes());
                bytes[4] = 1;
                append_block(&mut bytes, children[0].0);
                for (key, child) in keys.iter().zip(&children[1..]) {
                    bytes.extend_from_slice(&(key.len() as u16).to_le_bytes());
                    bytes.extend_from_slice(key);
                    append_block(&mut bytes, child.0);
                }
                Self::set_count(&mut bytes, keys.len());
                f(&bytes)
            }
        }
    }

    fn set_count(bytes: &mut [u8], count: usize) {
        bytes[5..7].copy_from_slice(&(count as u16).to_le_bytes());
        let size = bytes.len() as u32;
        bytes[24..28].copy_from_slice(&size.to_le_bytes());
    }
}

#[cfg(test)]
#[path = "branch_tests.rs"]
mod tests;
