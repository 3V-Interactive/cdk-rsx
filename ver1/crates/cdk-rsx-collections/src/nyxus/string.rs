use super::{Nyxus, NyxusData, Vec};
use core::{
    borrow::{Borrow, BorrowMut},
    fmt,
    ops::{Deref, DerefMut},
    str::Utf8Error,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};

/// UTF-8 text over a Nyxus Vec. std String fixes its buffer to Global, so it
/// cannot be used as a Nyxus carrier. Only safe UTF-8 operations are exposed.
#[repr(transparent)]
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct String {
    inner: Vec<u8>,
}
impl String {
    pub const fn new() -> Self {
        Self::new_in(Nyxus)
    }
    pub const fn new_in(allocator: Nyxus) -> Self {
        Self {
            inner: Vec::new_in(allocator),
        }
    }
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: Vec::with_capacity(capacity),
        }
    }
    pub fn as_str(&self) -> &str {
        // SAFETY: constructors validate UTF-8; safe mutations preserve boundaries.
        unsafe { core::str::from_utf8_unchecked(&self.inner) }
    }
    pub fn as_mut_str(&mut self) -> &mut str {
        // SAFETY: exclusive str operations preserve UTF-8 and cannot resize it.
        unsafe { core::str::from_utf8_unchecked_mut(&mut self.inner) }
    }
    pub fn from_utf8(bytes: Vec<u8>) -> Result<Self, FromUtf8Error> {
        match core::str::from_utf8(&bytes) {
            Ok(_) => Ok(Self { inner: bytes }),
            Err(error) => Err(FromUtf8Error { bytes, error }),
        }
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.inner
    }
    pub fn into_transient(self) -> std::string::String {
        self.as_str().to_owned()
    }
    pub fn push_str(&mut self, value: &str) {
        self.inner.extend_from_slice(value.as_bytes());
    }
    pub fn push(&mut self, value: char) {
        let mut bytes = [0; 4];
        self.push_str(value.encode_utf8(&mut bytes));
    }
    pub fn pop(&mut self) -> Option<char> {
        let value = self.as_str().chars().next_back()?;
        let len = self.inner.len() - value.len_utf8();
        self.inner.truncate(len);
        Some(value)
    }
    pub fn clear(&mut self) {
        self.inner.clear();
    }
    pub fn truncate(&mut self, len: usize) {
        if len < self.len() {
            assert!(
                self.as_str().is_char_boundary(len),
                "truncate must select a UTF-8 boundary"
            );
            self.inner.truncate(len);
        }
    }
    pub fn reserve(&mut self, additional: usize) {
        self.inner.reserve(additional);
    }
    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }
    pub fn shrink_to_fit(&mut self) {
        self.inner.shrink_to_fit();
    }
}
// SAFETY: the only owned allocation is its Nyxus byte vector. Safe APIs
// preserve the valid UTF-8 representation; no code/static/transient pointer exists.
unsafe impl NyxusData for String {
    const __NYXUS_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("string.rs");
}
impl core::hash::Hash for String {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}
impl Deref for String {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}
impl DerefMut for String {
    fn deref_mut(&mut self) -> &mut str {
        self.as_mut_str()
    }
}
impl AsRef<str> for String {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl AsRef<[u8]> for String {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}
impl Borrow<str> for String {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
impl BorrowMut<str> for String {
    fn borrow_mut(&mut self) -> &mut str {
        self.as_mut_str()
    }
}
impl fmt::Display for String {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}
impl fmt::Debug for String {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}
impl fmt::Write for String {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.push_str(value);
        Ok(())
    }
    fn write_char(&mut self, value: char) -> fmt::Result {
        self.push(value);
        Ok(())
    }
}
impl From<&str> for String {
    fn from(value: &str) -> Self {
        let mut result = Self::with_capacity(value.len());
        result.push_str(value);
        result
    }
}
impl From<std::string::String> for String {
    fn from(value: std::string::String) -> Self {
        Self::from(value.as_str())
    }
}
impl FromIterator<char> for String {
    fn from_iter<I: IntoIterator<Item = char>>(values: I) -> Self {
        let mut result = Self::new();
        for value in values {
            result.push(value);
        }
        result
    }
}
impl<'a> FromIterator<&'a str> for String {
    fn from_iter<I: IntoIterator<Item = &'a str>>(values: I) -> Self {
        let mut result = Self::new();
        for value in values {
            result.push_str(value);
        }
        result
    }
}
impl PartialEq<str> for String {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}
impl PartialEq<&str> for String {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

#[derive(Debug)]
pub struct FromUtf8Error {
    bytes: Vec<u8>,
    error: Utf8Error,
}
impl FromUtf8Error {
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
    pub fn utf8_error(&self) -> Utf8Error {
        self.error
    }
}
impl fmt::Display for FromUtf8Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}
impl std::error::Error for FromUtf8Error {}
impl Serialize for String {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for String {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = String;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("Nyxus UTF-8 text")
            }
            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<String, E> {
                Ok(String::from(value))
            }
            fn visit_string<E: serde::de::Error>(
                self,
                value: std::string::String,
            ) -> Result<String, E> {
                Ok(String::from(value))
            }
        }
        deserializer.deserialize_string(Read)
    }
}
