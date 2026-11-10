use super::{Blob, must};
use cdk_rsx_engine_hylix::{Codec, HylixValue, Result, Storage};

/// A UTF-8 string whose owned bytes live in stable memory.
pub struct String {
    bytes: Blob,
}
impl String {
    pub const fn new() -> Self {
        Self { bytes: Blob::new() }
    }
    pub fn from_str(value: &str) -> Self {
        Self {
            bytes: Blob::from_slice(value.as_bytes()),
        }
    }
    pub fn len(&self) -> usize {
        self.bytes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
    pub fn to_transient(&self) -> std::string::String {
        std::string::String::from_utf8(self.bytes.to_transient())
            .expect("invalid stable UTF-8 string")
    }
    pub fn copy(&self) -> Self {
        Self::from_str(&self.to_transient())
    }
    pub fn eq_str(&self, value: &str) -> bool {
        self.bytes.to_transient() == value.as_bytes()
    }
    pub(super) fn compare_in(&self, storage: &dyn Storage, other: &Self) -> core::cmp::Ordering {
        must(self.bytes.read_in(storage)).cmp(&must(other.bytes.read_in(storage)))
    }
}
impl Default for String {
    fn default() -> Self {
        Self::new()
    }
}
impl From<&str> for String {
    fn from(value: &str) -> Self {
        Self::from_str(value)
    }
}
impl From<std::string::String> for String {
    fn from(value: std::string::String) -> Self {
        Self::from_str(&value)
    }
}
impl core::fmt::Debug for String {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.to_transient().fmt(out)
    }
}
impl PartialEq for String {
    fn eq(&self, other: &Self) -> bool {
        self.to_transient() == other.to_transient()
    }
}
impl Eq for String {}
impl super::Key for String {
    fn compare(&self, other: &Self, storage: &dyn Storage) -> core::cmp::Ordering {
        self.compare_in(storage, other)
    }
}
impl super::Key<str> for String {
    fn compare(&self, other: &str, storage: &dyn Storage) -> core::cmp::Ordering {
        must(self.bytes.read_in(storage))
            .as_slice()
            .cmp(other.as_bytes())
    }
}
impl Codec for String {
    const __CODEC_POLICY: [u8; 32] =
        cdk_rsx_source_policy::source_policy!("mod.rs", "string.rs", "shared.rs");
    const SIZE: usize = Blob::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.bytes.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            bytes: Blob::decode(bytes)?,
        })
    }
}
// SAFETY: all owning bytes belong to the encapsulated immutable Blob.
unsafe impl HylixValue for String {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.bytes.retire(storage)
    }
}
