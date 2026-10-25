//! Explicit, bounded and deterministic persistent encodings.
//!
//! A codec defines an encoding/decoding contract: changing that representation
//! requires a new `SCHEMA`. A change in application meaning with unchanged
//! representation instead requires a memory revision and explicit conversion.
//! Native Rust layouts, pointers and allocator objects are never an encoding.
//! `encode` may append before reporting an error; callers stage bytes with
//! [`to_bytes`] before making persistent writes.
//!
//! Native allocator objects and architecture-dependent integers have no codec:
//! ```compile_fail,E0277
//! fn require_codec<T: cdk_rsx_store::Codec>() {}
//! require_codec::<String>();
//! ```
//! ```compile_fail,E0277
//! fn require_codec<T: cdk_rsx_store::Codec>() {}
//! require_codec::<usize>();
//! ```
//! ```compile_fail,E0277
//! fn require_codec<T: cdk_rsx_store::Codec>() {}
//! require_codec::<&'static str>();
//! ```
#![cfg_attr(
    feature = "derive",
    doc = r#"
Field IDs are derived from their names at build time. Colliding names in one
record are rejected, rather than silently binding to the same field:
```compile_fail
use cdk_rsx_store::Persistent;
#[derive(Persistent)]
struct Root {
    f98yy9go29: u64,
    f645ptvfom: u64,
}
```
"#
)]
use crate::{Error, ResourceId, Result, StoreId};

mod contract;
pub use contract::{ContractHash, ContractId};
mod bounded;
pub mod object;
pub use bounded::{BoundedInt, BoundedNat, BoundedVec};
mod encoded;
pub use encoded::EncodedBytes;
#[cfg(feature = "principal")]
mod principal;
#[cfg(feature = "principal")]
pub use ic_principal::Principal;

/// A trusted persistent representation contract.
///
/// Implementors must append deterministic canonical bytes without altering an
/// existing output prefix, reject malformed/trailing input, report a truthful
/// maximum size, and visit every durable resource reference occurrence. The
/// default visitor is correct only for values containing no durable references.
/// `MAX_SIZE` is checked after encoding; it is not a runtime allocation budget.
pub trait Codec: Sized {
    const SCHEMA: u64;
    const MAX_SIZE: usize;
    /// Exact encoded width, when every value has the same length. This trusted
    /// capability enables direct indexed access; None selects bounded framing.
    const FIXED_SIZE: Option<usize> = None;
    /// Exact width of the compiled in-memory object representation. `None`
    /// selects a bounded variable representation. This is an explicit
    /// persistent ABI, never Rust's native structure layout.
    const OBJECT_SIZE: Option<usize> = Self::FIXED_SIZE;
    /// Compile-time directly addressable prefix. Derived mixed records place
    /// fixed fields here and keep variable fields in bounded packed tails.
    const OBJECT_PREFIX_SIZE: usize = match Self::OBJECT_SIZE {
        Some(size) => size,
        None => 0,
    };
    /// Maximum stored object width, independent of the canonical wire bound.
    const OBJECT_MAX_SIZE: usize = match Self::OBJECT_SIZE {
        Some(size) => size,
        None => Self::MAX_SIZE,
    };
    /// Alignment required by the explicit object representation (at most eight).
    const OBJECT_ALIGN: usize = 1;
    /// Recursive identity of the object representation and its referenced data.
    /// Collection implementations must also identify their private layout.
    const OBJECT_CONTRACT: ContractId =
        object::hash("codec-object", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .u64(Self::OBJECT_PREFIX_SIZE as u64)
            .u64(Self::OBJECT_MAX_SIZE as u64)
            .child(Self::CONTRACT)
            .finish();
    /// Compile-time recursive identity. Custom leaf encoders must declare a truthful schema.
    const CONTRACT: ContractId = ContractHash::codec(
        "opaque",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .finish();
    /// A conservative static upper bound on retained resource-edge depth.
    ///
    /// `Some(0)` means this value never visits a resource. Handle codecs add one
    /// to their contents' depth. `None` means an opaque/custom shape whose
    /// retaining edges require the store's dynamic graph checks. Trusted codec
    /// implementations must never understate this bound.
    const REFERENCE_DEPTH: Option<u32> = None;
    /// Build-time validation of this codec and its nested contracts.
    ///
    /// Generic consumers must evaluate this constant in their constructors and
    /// byte access paths. Overriding implementations must also validate their
    /// complete encoded bound. Runtime decoding still validates actual bytes.
    const VALIDATE: () = validate_codec_bound(Self::MAX_SIZE);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()>;
    fn decode(bytes: &[u8]) -> Result<Self>;
    /// Compare stored bytes without constructing an owned key when possible.
    fn compare_encoded(bytes: &[u8], key: &Self) -> Result<core::cmp::Ordering>
    where
        Self: Ord,
    {
        Ok(Self::decode(bytes)?.cmp(key))
    }
    /// Encode an exact-width value into caller-owned storage.
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        let bytes = to_bytes(self)?;
        if bytes.len() != out.len() {
            return Err(Error::Codec("wrong fixed encoding length"));
        }
        out.copy_from_slice(&bytes);
        Ok(())
    }
    /// Encode the exact object representation into already sized storage.
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.encode_fixed(out)
    }
    /// Append a bounded variable object representation. A mixed record's
    /// generated implementation writes its prefix and canonical packed tails.
    fn encode_object_variable(&self, out: &mut Vec<u8>) -> Result<()> {
        self.encode(out)
    }
    /// Decode an exact object representation, including dynamic value checks.
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
    fn visit_references(&self, _visitor: &mut dyn FnMut(ResourceId)) {}
}

/// Validate a complete encoded bound against the persistent framing domain.
#[doc(hidden)]
pub const fn validate_codec_bound(maximum: usize) {
    assert!(
        maximum <= u32::MAX as usize,
        "codec maximum exceeds u32 framing"
    );
}

/// Evaluate a nested codec's compile-time contract.
#[doc(hidden)]
pub const fn validate_codec<T: Codec>() {
    let () = T::VALIDATE;
    object::validate::<T>();
}

/// Conservative join for statically known retaining-reference depths.
#[doc(hidden)]
pub const fn reference_depth_max(left: Option<u32>, right: Option<u32>) -> Option<u32> {
    match (left, right) {
        (Some(left), Some(right)) => Some(if left > right { left } else { right }),
        _ => None,
    }
}

/// Add one owning resource layer; impossible static depth fails during build.
#[doc(hidden)]
pub const fn reference_depth_next(depth: Option<u32>) -> Option<u32> {
    match depth {
        Some(depth) => Some(match depth.checked_add(1) {
            Some(depth) => depth,
            None => panic!("persistent reference depth exceeds u32"),
        }),
        None => None,
    }
}

/// Every valid value has exactly `SIZE` encoded bytes.
pub trait FixedCodec: Codec {
    const SIZE: usize;
}

/// Structural schema reflection for a persistent record or variant.
///
/// This does not assign a storage location or a semantic memory revision. Two
/// types with the same field/variant names and contained codecs share a schema,
/// regardless of their Rust names, paths, or enclosing memory version.
pub trait Record: Codec {
    fn schema() -> Schema;
}

/// A complete versioned memory boundary, including semantic-only revisions.
///
/// Derive `Persistent` and `MemoryContract` on the complete concrete memory
/// record in each `memory/vN.rs`. Ordinary nested records need only `Persistent`.
/// The revision is separate from structural encoding: incrementing it does not
/// by itself make unchanged inline children incompatible.
///
/// ```
/// # #[cfg(feature = "derive")] {
/// mod v1 {
///     #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
///     pub struct Memory { pub count: u64 }
/// }
/// use cdk_rsx_store::MemoryContract;
/// assert_eq!(v1::Memory::VERSION, 1);
/// # }
/// ```
///
/// The derive infers the positive revision from the final module component,
/// with no leading zeroes, and forces contract and codec validation at build
/// time. Source paths do not identify instances. Generic persistent records
/// may be fields of a concrete memory boundary. Handwritten contracts for
/// low-level hosts and synthetic tests may implement this trait directly.
///
/// An unused invalid boundary still fails compilation:
/// ```compile_fail
/// mod memory {
///     #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
///     pub struct Memory { pub count: u64 }
/// }
/// ```
/// ```compile_fail
/// mod v0 {
///     #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
///     pub struct Memory { pub count: u64 }
/// }
/// ```
pub trait MemoryContract: Record {
    const VERSION: u32;
    /// Generated field count for bounded, owner-local projection caches.
    #[doc(hidden)]
    const FIELD_COUNT: usize = 0;
}

/// Read the terminal module component for the `MemoryContract` derive.
#[doc(hidden)]
pub const fn memory_version_from_module_path(path: &str) -> u32 {
    let bytes = path.as_bytes();
    let mut start = bytes.len();
    while start > 0 && bytes[start - 1] != b':' {
        start -= 1;
    }
    assert!(
        start + 1 < bytes.len() && bytes[start] == b'v',
        "MemoryContract must be derived directly in a vN module"
    );
    let mut index = start + 1;
    assert!(
        bytes[index] >= b'1' && bytes[index] <= b'9',
        "memory module version must be positive with no leading zeroes"
    );
    let mut version = 0u32;
    while index < bytes.len() {
        assert!(
            bytes[index] >= b'0' && bytes[index] <= b'9',
            "memory module must be named v followed by a positive integer"
        );
        let digit = (bytes[index] - b'0') as u32;
        assert!(
            version <= (u32::MAX - digit) / 10,
            "memory module version exceeds u32"
        );
        version = version * 10 + digit;
        index += 1;
    }
    version
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSchema {
    /// Logical field ID: the build-time hash of its normalized Rust name.
    pub tag: u32,
    pub name: &'static str,
    pub codec: u64,
    pub max_size: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantSchema {
    /// Logical variant ID; the wire discriminant is its dense sorted ordinal.
    pub tag: u32,
    pub name: &'static str,
    pub codec: Option<u64>,
    pub max_size: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schema {
    pub fingerprint: u64,
    /// Canonical ascending logical ID order. Names contribute to schema identity.
    pub fields: Vec<FieldSchema>,
    /// Canonical ascending logical ID order; empty for structs. Variant payloads
    /// refer to their own complete codec.
    pub variants: Vec<VariantSchema>,
}

/// Stable FNV-1a identifier. Not a cryptographic hash or collision proof.
pub const fn hash_schema_name(name: &str) -> u64 {
    let bytes = name.as_bytes();
    let mut hash = 0xcbf29ce484222325u64;
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u64;
        hash = hash.wrapping_mul(0x100000001b3);
        index += 1;
    }
    hash
}

/// Mix one numeric component into a schema fingerprint in little-endian order.
pub const fn combine_schema(mut schema: u64, component: u64) -> u64 {
    let mut index = 0;
    while index < 8 {
        schema ^= (component >> (index * 8)) & 0xff;
        schema = schema.wrapping_mul(0x100000001b3);
        index += 1;
    }
    schema
}

pub fn to_bytes<T: Codec>(value: &T) -> Result<Vec<u8>> {
    let () = T::VALIDATE;
    let mut bytes = Vec::new();
    value.encode(&mut bytes)?;
    if bytes.len() > T::MAX_SIZE {
        return Err(Error::Codec("codec exceeded its maximum size"));
    }
    Ok(bytes)
}

/// Use a canonical encoding without allocating for small exact-width values.
/// The callback cannot retain the encoded slice. Other bounded codecs use the
/// ordinary owned encoding; no native layout or borrowed value is persisted.
pub fn with_encoded<T: Codec, R>(
    value: &T,
    use_bytes: impl FnOnce(&[u8]) -> Result<R>,
) -> Result<R> {
    let () = T::VALIDATE;
    let () = const {
        if let Some(size) = T::FIXED_SIZE {
            assert!(size <= T::MAX_SIZE, "fixed encoding exceeds maximum size");
        }
    };
    const STACK_BYTES: usize = 128;
    if let Some(size) = T::FIXED_SIZE {
        if size <= STACK_BYTES {
            let mut bytes = [0; STACK_BYTES];
            value.encode_fixed(&mut bytes[..size])?;
            return use_bytes(&bytes[..size]);
        }
    }
    use_bytes(&to_bytes(value)?)
}

macro_rules! integer {
    ($($ty:ty),* $(,)?) => {$ (
        impl Codec for $ty {
            const SCHEMA: u64 = hash_schema_name(concat!("icrustmem.v1.", stringify!($ty), ".le"));
            const MAX_SIZE: usize = core::mem::size_of::<Self>();
            const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
            const OBJECT_ALIGN: usize = if Self::MAX_SIZE > 8 { 8 } else { Self::MAX_SIZE };
            fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
                if out.len() != Self::MAX_SIZE { return Err(Error::Codec("wrong integer length")); }
                out.copy_from_slice(&self.to_le_bytes());
                Ok(())
            }
            const REFERENCE_DEPTH: Option<u32> = Some(0);
            fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
                out.extend_from_slice(&self.to_le_bytes());
                Ok(())
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
                Ok(Self::from_le_bytes(bytes.try_into().map_err(|_| Error::Codec("wrong integer length"))?))
            }
        }
        impl FixedCodec for $ty { const SIZE: usize = Self::MAX_SIZE; }
    )* };
}
integer!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);

impl Codec for bool {
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        let [byte] = out else {
            return Err(Error::Codec("wrong boolean length"));
        };
        *byte = u8::from(*self);
        Ok(())
    }
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const SCHEMA: u64 = hash_schema_name("icrustmem.v1.bool");
    const MAX_SIZE: usize = 1;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        out.push(u8::from(*self));
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        match bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(Error::Codec("invalid boolean")),
        }
    }
}
impl FixedCodec for bool {
    const SIZE: usize = 1;
}

impl Codec for () {
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.is_empty() {
            Ok(())
        } else {
            Err(Error::Codec("nonempty unit"))
        }
    }
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const SCHEMA: u64 = hash_schema_name("icrustmem.v1.unit");
    const MAX_SIZE: usize = 0;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, _out: &mut Vec<u8>) -> Result<()> {
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.is_empty() {
            Ok(())
        } else {
            Err(Error::Codec("nonempty unit"))
        }
    }
}
impl FixedCodec for () {
    const SIZE: usize = 0;
}

impl<T: FixedCodec, const N: usize> Codec for [T; N] {
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_SIZE: Option<usize> = match T::OBJECT_SIZE {
        Some(size) => Some(object::align_up(size, T::OBJECT_ALIGN) * N),
        None => None,
    };
    const OBJECT_ALIGN: usize = T::OBJECT_ALIGN;
    const OBJECT_CONTRACT: ContractId =
        object::hash("array", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .u64(N as u64)
            .child(Self::CONTRACT)
            .child(T::OBJECT_CONTRACT)
            .finish();
    const CONTRACT: crate::codec::ContractId = crate::codec::ContractHash::codec(
        "array",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(N as u64)
    .u64(T::SIZE as u64)
    .child(T::CONTRACT)
    .finish();
    const SCHEMA: u64 = combine_schema(
        combine_schema(hash_schema_name("icrustmem.v1.array"), T::SCHEMA),
        N as u64,
    );
    const MAX_SIZE: usize = T::SIZE * N;
    const REFERENCE_DEPTH: Option<u32> = if N == 0 { Some(0) } else { T::REFERENCE_DEPTH };
    const VALIDATE: () = {
        validate_codec::<T>();
        assert!(
            T::SIZE <= T::MAX_SIZE,
            "fixed codec size exceeds declared maximum"
        );
        validate_codec_bound(Self::MAX_SIZE);
    };
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        let () = Self::VALIDATE;
        if out.len() != Self::MAX_SIZE {
            return Err(Error::Codec("wrong array length"));
        }
        for (index, value) in self.iter().enumerate() {
            value.encode_fixed(&mut out[index * T::SIZE..(index + 1) * T::SIZE])?;
        }
        Ok(())
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        out.fill(0);
        let size = T::OBJECT_SIZE.ok_or(Error::Codec("variable array object element"))?;
        let stride = const {
            match T::OBJECT_SIZE {
                Some(size) => object::align_up(size, T::OBJECT_ALIGN),
                None => 0,
            }
        };
        for (index, value) in self.iter().enumerate() {
            value.encode_object(&mut out[index * stride..index * stride + size])?;
        }
        Ok(())
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        object::check_size(bytes, Self::OBJECT_SIZE)?;
        let size = T::OBJECT_SIZE.ok_or(Error::Codec("variable array object element"))?;
        let stride = const {
            match T::OBJECT_SIZE {
                Some(size) => object::align_up(size, T::OBJECT_ALIGN),
                None => 0,
            }
        };
        let mut values = Vec::with_capacity(N);
        for index in 0..N {
            values.push(T::decode_object(
                &bytes[index * stride..index * stride + size],
            )?);
        }
        values
            .try_into()
            .map_err(|_| Error::Codec("wrong array element count"))
    }
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        for value in self {
            let before = out.len();
            value.encode(out)?;
            if out.len() - before != T::SIZE {
                return Err(Error::Codec("fixed codec changed size"));
            }
        }
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.len() != Self::MAX_SIZE {
            return Err(Error::Codec("wrong array length"));
        }
        let mut values = Vec::with_capacity(N);
        for index in 0..N {
            values.push(T::decode(&bytes[index * T::SIZE..(index + 1) * T::SIZE])?);
        }
        values
            .try_into()
            .map_err(|_| Error::Codec("wrong array element count"))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        for value in self {
            value.visit_references(visitor);
        }
    }
}
impl<T: FixedCodec, const N: usize> FixedCodec for [T; N] {
    const SIZE: usize = T::SIZE * N;
}

impl<T: Codec> Codec for Option<T> {
    const OBJECT_SIZE: Option<usize> =
        object::union_layout([(T::OBJECT_SIZE, T::OBJECT_ALIGN)]).size;
    const OBJECT_ALIGN: usize = object::union_layout([(T::OBJECT_SIZE, T::OBJECT_ALIGN)]).align;
    const OBJECT_CONTRACT: ContractId =
        object::hash("option", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .child(Self::CONTRACT)
            .child(T::OBJECT_CONTRACT)
            .finish();
    const CONTRACT: crate::codec::ContractId = crate::codec::ContractHash::codec(
        "option",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .child(T::CONTRACT)
    .finish();
    const SCHEMA: u64 = combine_schema(hash_schema_name("icrustmem.v1.option"), T::SCHEMA);
    const MAX_SIZE: usize = 1 + T::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = T::REFERENCE_DEPTH;
    const VALIDATE: () = {
        validate_codec::<T>();
        validate_codec_bound(Self::MAX_SIZE);
    };
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        out.fill(0);
        if let Some(value) = self {
            out[..4].copy_from_slice(&1u32.to_le_bytes());
            let offset =
                const { object::union_layout([(T::OBJECT_SIZE, T::OBJECT_ALIGN)]).offsets[0] };
            let size = T::OBJECT_SIZE.ok_or(Error::Codec("variable object representation"))?;
            value.encode_object(&mut out[offset..offset + size])?;
        }
        Ok(())
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        object::check_size(bytes, Self::OBJECT_SIZE)?;
        match u32::decode(&bytes[..4])? {
            0 => Ok(None),
            1 => {
                let offset =
                    const { object::union_layout([(T::OBJECT_SIZE, T::OBJECT_ALIGN)]).offsets[0] };
                let size = T::OBJECT_SIZE.ok_or(Error::Codec("variable object representation"))?;
                Ok(Some(T::decode_object(&bytes[offset..offset + size])?))
            }
            _ => Err(Error::Codec("invalid object option tag")),
        }
    }
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        match self {
            None => out.push(0),
            Some(value) => {
                out.push(1);
                value.encode(out)?;
            }
        }
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.len() > Self::MAX_SIZE {
            return Err(Error::Codec("option too large"));
        }
        match bytes.split_first() {
            Some((0, [])) => Ok(None),
            Some((1, rest)) => Ok(Some(T::decode(rest)?)),
            _ => Err(Error::Codec("invalid option")),
        }
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        if let Some(value) = self {
            value.visit_references(visitor);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoundedBytes<const N: usize>(Vec<u8>);
impl<const N: usize> BoundedBytes<N> {
    pub fn new(value: impl AsRef<[u8]>) -> Result<Self> {
        let value = value.as_ref();
        if value.len() > N {
            return Err(Error::Codec("bytes exceed declared bound"));
        }
        Ok(Self(value.to_vec()))
    }
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
    pub fn into_vec(self) -> Vec<u8> {
        self.0
    }
}
impl<const N: usize> TryFrom<Vec<u8>> for BoundedBytes<N> {
    type Error = Error;
    fn try_from(value: Vec<u8>) -> Result<Self> {
        if value.len() > N {
            Err(Error::Codec("bytes exceed declared bound"))
        } else {
            Ok(Self(value))
        }
    }
}
impl<const N: usize> TryFrom<&[u8]> for BoundedBytes<N> {
    type Error = Error;
    fn try_from(value: &[u8]) -> Result<Self> {
        Self::new(value)
    }
}
impl<const N: usize> AsRef<[u8]> for BoundedBytes<N> {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
impl<const N: usize> core::ops::Deref for BoundedBytes<N> {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}
impl<const N: usize> Codec for BoundedBytes<N> {
    const OBJECT_SIZE: Option<usize> = if N <= object::INLINE_BYTES_LIMIT {
        Some(4 + N)
    } else {
        None
    };
    const OBJECT_ALIGN: usize = 4;
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        out.fill(0);
        out[..4].copy_from_slice(&(self.0.len() as u32).to_le_bytes());
        out[4..4 + self.0.len()].copy_from_slice(&self.0);
        Ok(())
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        object::check_size(bytes, Self::OBJECT_SIZE)?;
        let len = u32::decode(&bytes[..4])? as usize;
        if len > N {
            return Err(Error::Codec("bytes exceed bound"));
        }
        Self::decode(&bytes[4..4 + len])
    }
    fn compare_encoded(bytes: &[u8], key: &Self) -> Result<core::cmp::Ordering> {
        if bytes.len() > N {
            return Err(Error::Codec("bytes exceed bound"));
        }
        Ok(bytes.cmp(key.as_slice()))
    }
    const SCHEMA: u64 = combine_schema(hash_schema_name("icrustmem.v1.bytes"), N as u64);
    const MAX_SIZE: usize = N;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        Self::new(bytes)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoundedString<const N: usize>(String);
impl<const N: usize> BoundedString<N> {
    /// The bound counts UTF-8 bytes, not Unicode characters.
    pub fn new(value: impl AsRef<str>) -> Result<Self> {
        let value = value.as_ref();
        if value.len() > N {
            return Err(Error::Codec("string exceeds declared UTF-8 bound"));
        }
        Ok(Self(value.to_owned()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn into_string(self) -> String {
        self.0
    }
}
impl<const N: usize> TryFrom<String> for BoundedString<N> {
    type Error = Error;
    fn try_from(value: String) -> Result<Self> {
        if value.len() > N {
            Err(Error::Codec("string exceeds declared UTF-8 bound"))
        } else {
            Ok(Self(value))
        }
    }
}
impl<const N: usize> core::str::FromStr for BoundedString<N> {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self> {
        Self::new(value)
    }
}
impl<const N: usize> TryFrom<&str> for BoundedString<N> {
    type Error = Error;
    fn try_from(value: &str) -> Result<Self> {
        value.parse()
    }
}
impl<const N: usize> AsRef<str> for BoundedString<N> {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
impl<const N: usize> core::ops::Deref for BoundedString<N> {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}
impl<const N: usize> core::fmt::Display for BoundedString<N> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(formatter)
    }
}
impl<const N: usize> Codec for BoundedString<N> {
    const OBJECT_SIZE: Option<usize> = if N <= object::INLINE_BYTES_LIMIT {
        Some(4 + N)
    } else {
        None
    };
    const OBJECT_ALIGN: usize = 4;
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        out.fill(0);
        out[..4].copy_from_slice(&(self.0.len() as u32).to_le_bytes());
        out[4..4 + self.0.len()].copy_from_slice(self.0.as_bytes());
        Ok(())
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        object::check_size(bytes, Self::OBJECT_SIZE)?;
        let len = u32::decode(&bytes[..4])? as usize;
        if len > N {
            return Err(Error::Codec("string exceeds declared UTF-8 bound"));
        }
        Self::decode(&bytes[4..4 + len])
    }
    fn compare_encoded(bytes: &[u8], key: &Self) -> Result<core::cmp::Ordering> {
        if bytes.len() > N {
            return Err(Error::Codec("string exceeds declared UTF-8 bound"));
        }
        let value = core::str::from_utf8(bytes).map_err(|_| Error::Codec("invalid UTF-8"))?;
        Ok(value.cmp(key.as_str()))
    }
    const SCHEMA: u64 = combine_schema(hash_schema_name("icrustmem.v1.utf8"), N as u64);
    const MAX_SIZE: usize = N;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        out.extend_from_slice(self.0.as_bytes());
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.len() > N {
            return Err(Error::Codec("string exceeds declared UTF-8 bound"));
        }
        Self::new(core::str::from_utf8(bytes).map_err(|_| Error::Codec("invalid UTF-8"))?)
    }
}

impl Codec for ResourceId {
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_ALIGN: usize = 8;
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != Self::MAX_SIZE {
            return Err(Error::Codec("wrong resource ID length"));
        }
        out[..16].copy_from_slice(&self.store_id().to_bytes());
        out[16..24].copy_from_slice(&self.slot().to_le_bytes());
        out[24..32].copy_from_slice(&self.serial().to_le_bytes());
        Ok(())
    }
    // Format identity, independent of the public Store API's spelling.
    const SCHEMA: u64 = hash_schema_name("icrustmem.v1.kernel-qualified-resource-id.128");
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        out.extend_from_slice(&self.store_id().to_bytes());
        self.slot().encode(out)?;
        self.serial().encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.len() != Self::MAX_SIZE {
            return Err(Error::Codec("wrong resource ID length"));
        }
        let store = StoreId::from_bytes(bytes[..16].try_into().unwrap());
        let slot = u64::decode(&bytes[16..24])?;
        let serial = u64::decode(&bytes[24..])?;
        if store.is_nil() && (slot != 0 || serial != 0) {
            return Err(Error::Codec("resource ID has no store"));
        }
        Ok(Self::new(store, slot, serial))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(*self);
    }
}
impl FixedCodec for ResourceId {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}

macro_rules! tuple {
    ($(($type:ident, $index:tt)),+ $(,)?) => {
        impl<$($type: Codec),+> Codec for ($($type,)+) {
            const OBJECT_SIZE: Option<usize> = object::record_layout([$(( $type::OBJECT_SIZE, $type::OBJECT_ALIGN )),+]).size;
            const OBJECT_ALIGN: usize = object::record_layout([$(( $type::OBJECT_SIZE, $type::OBJECT_ALIGN )),+]).align;
            const OBJECT_CONTRACT: ContractId = {
                let layout = object::record_layout([$(( $type::OBJECT_SIZE, $type::OBJECT_ALIGN )),+]);
                let mut hash = object::hash("tuple", Self::OBJECT_SIZE, Self::OBJECT_ALIGN).child(Self::CONTRACT);
                $(hash = hash.u64(layout.offsets[$index] as u64).child($type::OBJECT_CONTRACT);)+
                hash.finish()
            };
            const CONTRACT: ContractId = {
                let mut hash = ContractHash::codec("tuple", Self::SCHEMA, Self::MAX_SIZE, Self::REFERENCE_DEPTH).u64([$($index),+].len() as u64);
                $(hash = hash.child($type::CONTRACT);)+
                hash.finish()
            };
            const SCHEMA: u64 = {
                let mut schema = hash_schema_name("icrustmem.v1.tuple");
                $(schema = combine_schema(schema, $type::SCHEMA);)+
                schema
            };
            const MAX_SIZE: usize = 0 $(+ 4 + $type::MAX_SIZE)+;
            const REFERENCE_DEPTH: Option<u32> = {
                let mut depth = Some(0);
                $(depth = reference_depth_max(depth, $type::REFERENCE_DEPTH);)+
                depth
            };
            const VALIDATE: () = {
                $(validate_codec::<$type>();)+
                validate_codec_bound(Self::MAX_SIZE);
            };
            fn encode_object(&self, out: &mut [u8]) -> Result<()> {
                object::check_size(out, Self::OBJECT_SIZE)?;
                let layout = const { object::record_layout([$(( $type::OBJECT_SIZE, $type::OBJECT_ALIGN )),+]) };
                out.fill(0);
                $(
                    let offset = layout.offsets[$index];
                    let size = $type::OBJECT_SIZE.ok_or(Error::Codec("variable tuple object field"))?;
                    self.$index.encode_object(&mut out[offset..offset + size])?;
                )+
                Ok(())
            }
            fn decode_object(bytes: &[u8]) -> Result<Self> {
                object::check_size(bytes, Self::OBJECT_SIZE)?;
                let layout = const { object::record_layout([$(( $type::OBJECT_SIZE, $type::OBJECT_ALIGN )),+]) };
                Ok(($({
                    let offset = layout.offsets[$index];
                    let size = $type::OBJECT_SIZE.ok_or(Error::Codec("variable tuple object field"))?;
                    $type::decode_object(&bytes[offset..offset + size])?
                },)+))
            }
            fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
                $(encode_sized(&self.$index, out)?;)+
                Ok(())
            }
            fn decode(mut bytes: &[u8]) -> Result<Self> {
                let () = Self::VALIDATE;
                if bytes.len() > Self::MAX_SIZE { return Err(Error::Codec("tuple too large")); }
                let value = ($($type::decode(take_sized(&mut bytes, $type::MAX_SIZE)?)?,)+);
                if !bytes.is_empty() { return Err(Error::Codec("trailing tuple bytes")); }
                Ok(value)
            }
            fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
                $(self.$index.visit_references(visitor);)+
            }
        }
    };
}
tuple!((A, 0));
tuple!((A, 0), (B, 1));
tuple!((A, 0), (B, 1), (C, 2));
tuple!((A, 0), (B, 1), (C, 2), (D, 3));

#[doc(hidden)]
pub fn encode_sized<T: Codec>(value: &T, out: &mut Vec<u8>) -> Result<()> {
    let () = T::VALIDATE;
    let start = out.len();
    out.extend_from_slice(&[0; 4]);
    let result = (|| {
        value.encode(out)?;
        let length = out
            .len()
            .checked_sub(start + 4)
            .ok_or(Error::Codec("codec changed output prefix"))?;
        if length > T::MAX_SIZE {
            return Err(Error::Codec("codec exceeded its maximum size"));
        }
        let size = u32::try_from(length).map_err(|_| Error::Codec("field exceeds wire length"))?;
        out[start..start + 4].copy_from_slice(&size.to_le_bytes());
        Ok(())
    })();
    if result.is_err() {
        out.truncate(start);
    }
    result
}

#[doc(hidden)]
pub fn take_sized<'a>(bytes: &mut &'a [u8], maximum: usize) -> Result<&'a [u8]> {
    if bytes.len() < 4 {
        return Err(Error::Codec("truncated field length"));
    }
    let size = u32::decode(&bytes[..4])? as usize;
    *bytes = &bytes[4..];
    if size > maximum || size > bytes.len() {
        return Err(Error::Codec("invalid field length"));
    }
    let (value, rest) = bytes.split_at(size);
    *bytes = rest;
    Ok(value)
}

#[doc(hidden)]
pub fn encode_field<T: Codec>(tag: u32, value: &T, out: &mut Vec<u8>) -> Result<()> {
    out.extend_from_slice(&tag.to_le_bytes());
    encode_sized(value, out)
}

/// Strict canonical record framing. It validates all bounds before field decoding.
#[doc(hidden)]
pub fn decode_fields<const N: usize>(
    mut bytes: &[u8],
    schema: u64,
    tags: [u32; N],
    maxima: [usize; N],
) -> Result<[&[u8]; N]> {
    if bytes.len() < 12 {
        return Err(Error::Codec("truncated record header"));
    }
    if u64::decode(&bytes[..8])? != schema {
        return Err(Error::SchemaMismatch);
    }
    if u32::decode(&bytes[8..12])? as usize != N {
        return Err(Error::Codec("wrong record field count"));
    }
    bytes = &bytes[12..];
    let mut fields = [&[][..]; N];
    for index in 0..N {
        if bytes.len() < 4 {
            return Err(Error::Codec("truncated record tag"));
        }
        let tag = u32::decode(&bytes[..4])?;
        if tag != tags[index] {
            return Err(Error::Codec("unknown, duplicate or noncanonical field tag"));
        }
        bytes = &bytes[4..];
        fields[index] = take_sized(&mut bytes, maxima[index])?;
    }
    if !bytes.is_empty() {
        return Err(Error::Codec("trailing record bytes"));
    }
    Ok(fields)
}

#[cfg(test)]
mod memory_version_tests {
    use super::memory_version_from_module_path;

    #[test]
    fn memory_revisions_use_only_the_terminal_module_component() {
        const FIRST: u32 = memory_version_from_module_path("example::root::memory::v1");
        const MAXIMUM: u32 = memory_version_from_module_path("moved::v4294967295");
        assert_eq!(FIRST, 1);
        assert_eq!(MAXIMUM, u32::MAX);
        assert_eq!(memory_version_from_module_path("v37"), 37);
        assert_eq!(memory_version_from_module_path("v9::moved::v2"), 2);
    }

    #[test]
    fn malformed_and_overflowing_memory_revisions_are_rejected() {
        for path in [
            "",
            "memory",
            "root::memory",
            "root::v",
            "root::v0",
            "root::v01",
            "root::v1::child",
            "root::v1a",
            "root::v-1",
            "root::v4294967296",
            "root::v9999999999999999999999",
            "root::v１",
            "root::V1",
        ] {
            assert!(
                std::panic::catch_unwind(|| memory_version_from_module_path(path)).is_err(),
                "{path}"
            );
        }
    }
}
