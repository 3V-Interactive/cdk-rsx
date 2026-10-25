//! Precise, compiled child offsets. These static tables are not a persisted KEEP format.
use crate::arena::{Error, Result};

pub type TypeId = u32;

#[derive(Clone, Copy, Debug)]
pub enum Layout {
    /// Payload bytes contain no heap links, regardless of their length.
    Leaf,
    Record {
        links: &'static [u32],
    },
    Array {
        stride: u32,
        links: &'static [u32],
    },
}

#[derive(Clone, Copy, Debug)]
pub struct TypeDescriptor {
    pub name: &'static str,
    pub size: Option<u64>,
    pub align: u32,
    pub layout: Layout,
}

impl TypeDescriptor {
    pub const fn leaf(name: &'static str, size: Option<u64>, align: u32) -> Self {
        assert!(align.is_power_of_two());
        Self {
            name,
            size,
            align,
            layout: Layout::Leaf,
        }
    }
    pub const fn record(name: &'static str, size: u64, align: u32, links: &'static [u32]) -> Self {
        assert!(align.is_power_of_two());
        let mut index = 0;
        while index < links.len() {
            assert!(links[index] as u64 + 8 <= size);
            index += 1;
        }
        Self {
            name,
            size: Some(size),
            align,
            layout: Layout::Record { links },
        }
    }
    pub const fn array(name: &'static str, stride: u32, align: u32, links: &'static [u32]) -> Self {
        assert!(stride > 0 && align.is_power_of_two());
        let mut index = 0;
        while index < links.len() {
            assert!(links[index] as u64 + 8 <= stride as u64);
            index += 1;
        }
        Self {
            name,
            size: None,
            align,
            layout: Layout::Array { stride, links },
        }
    }
    pub fn validate_payload(&self, bytes: u64) -> Result<()> {
        if self.size.is_some_and(|size| size != bytes) {
            return Err(Error::InvalidLayout);
        }
        if let Layout::Array { stride, .. } = self.layout {
            if stride == 0 || bytes % u64::from(stride) != 0 {
                return Err(Error::InvalidLayout);
            }
        }
        Ok(())
    }
    /// A flat pointer-word cursor makes a large array interruptible without a Rust stack.
    /// Leaf payloads and arrays of pointer-free elements finish in constant time.
    pub fn link_offset(&self, cursor: u64, bytes: u64) -> Result<Option<u64>> {
        self.validate_payload(bytes)?;
        match self.layout {
            Layout::Leaf => Ok(None),
            Layout::Record { links } => Ok(usize::try_from(cursor)
                .ok()
                .and_then(|i| links.get(i))
                .map(|&n| u64::from(n))),
            Layout::Array { stride, links } => {
                if links.is_empty() {
                    return Ok(None);
                }
                let fields = links.len() as u64;
                let element = cursor / fields;
                if element >= bytes / u64::from(stride) {
                    return Ok(None);
                }
                Ok(Some(
                    element * u64::from(stride) + u64::from(links[(cursor % fields) as usize]),
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_free_half_tebibyte_is_not_scanned() {
        let blob = TypeDescriptor::leaf("blob", None, 8);
        assert_eq!(blob.link_offset(0, 500 * 1024 * 1024 * 1024).unwrap(), None);
    }
    #[test]
    fn large_array_cursor_exceeds_u32_without_scanning_prefix() {
        let array = TypeDescriptor::array("links", 16, 8, &[0, 8]);
        let bytes = 500 * 1024 * 1024 * 1024;
        let cursor = u64::from(u32::MAX) + 123;
        assert_eq!(array.link_offset(cursor, bytes).unwrap(), Some(cursor * 8));
        assert_eq!(array.link_offset(bytes / 8, bytes).unwrap(), None);
    }
    #[test]
    fn record_padding_and_array_extent_are_explicit() {
        let record = TypeDescriptor::record("node", 32, 8, &[0, 16]);
        assert_eq!(record.link_offset(1, 32).unwrap(), Some(16));
        assert_eq!(record.link_offset(2, 32).unwrap(), None);
        assert!(record.link_offset(0, 31).is_err());
        let array = TypeDescriptor::array("nodes", 32, 8, &[0, 16]);
        assert!(array.link_offset(0, 33).is_err());
    }
}
