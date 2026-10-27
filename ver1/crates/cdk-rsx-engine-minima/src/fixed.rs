use crate::{Error, Result};
use cdk_rsx_engine_nyxus::NyxusData;

/// Positional interpretation identity. Compute this at build time and declare
/// custom codecs/comparators as dependencies of the owning memory version.
pub const fn contract(version: &str, inputs: &[&str], dependencies: &[[u8; 32]]) -> [u8; 32] {
    let mut hash = cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-minima-contract-v1\0")
        .update(&(version.len() as u64).to_le_bytes())
        .update(version.as_bytes())
        .update(&(inputs.len() as u64).to_le_bytes());
    let mut index = 0;
    while index < inputs.len() {
        hash = hash
            .update(&(inputs[index].len() as u64).to_le_bytes())
            .update(inputs[index].as_bytes());
        index += 1;
    }
    hash = hash.update(&(dependencies.len() as u64).to_le_bytes());
    index = 0;
    while index < dependencies.len() {
        hash = hash.update(&dependencies[index]);
        index += 1;
    }
    hash.finalize()
}

pub const fn width_contract(name: &str, width: usize, dependencies: &[[u8; 32]]) -> [u8; 32] {
    cdk_rsx_const_sha256::Sha256::new()
        .update(b"cdk-rsx-minima-width-v1\0")
        .update(&contract(name, &[], dependencies))
        .update(&(width as u64).to_le_bytes())
        .finalize()
}

/// A fixed encoded width, independent of the Rust layout. `encode` receives
/// exactly WIDTH bytes and must fill all of them. `decode` validates its width
/// and any invalid bit patterns. Neither method owns stable allocations.
/// There are no field tags, per-entry lengths, pointers, implicit padding or
/// native-layout copies. Known offsets and strides are compile-time constants.
pub trait Fixed: Clone + 'static {
    const WIDTH: usize;
    const CONTRACT: [u8; 32];
    fn encode(&self, out: &mut [u8]);
    fn decode(bytes: &[u8]) -> Result<Self>;
}

/// Canonical fixed identity bytes for a collection key.
///
/// # Safety
/// Encoding is deterministic and injective over Eq: two keys have equal bytes
/// exactly when they are equal. Ord must be a total order agreeing with Eq;
/// the owning contract pins its comparison semantics. Encoded bytes need not
/// have the same lexicographic order as Ord (integers use little endian).
pub unsafe trait FixedKey: Fixed + Ord {}

macro_rules! integer {
    ($($ty:ty),+ $(,)?) => { $(
        impl Fixed for $ty {
            const WIDTH: usize = core::mem::size_of::<Self>();
            const CONTRACT: [u8;32] = width_contract(concat!(stringify!($ty),"-le-v1"), Self::WIDTH, &[]);
            fn encode(&self, out: &mut [u8]) { out.copy_from_slice(&self.to_le_bytes()); }
            fn decode(bytes:&[u8])->Result<Self> { Ok(Self::from_le_bytes(bytes.try_into().map_err(|_|Error::Bounds)?)) }
        }
        // SAFETY: exact-width LE encodes every integer uniquely; native Ord is numeric.
        unsafe impl FixedKey for $ty {}
    )+ };
}
integer!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);

impl Fixed for () {
    const WIDTH: usize = 0;
    const CONTRACT: [u8; 32] = width_contract("unit-v1", 0, &[]);
    fn encode(&self, out: &mut [u8]) {
        assert!(out.is_empty());
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() {
            Ok(())
        } else {
            Err(Error::Bounds)
        }
    }
}
// SAFETY: the unit domain has one identity.
unsafe impl FixedKey for () {}
impl Fixed for bool {
    const WIDTH: usize = 1;
    const CONTRACT: [u8; 32] = width_contract("bool-01-v1", 1, &[]);
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&[u8::from(*self)]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        match bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            [_] => Err(Error::Corrupt("fixed bool")),
            _ => Err(Error::Bounds),
        }
    }
}
// SAFETY: bool has exactly its two canonical encodings.
unsafe impl FixedKey for bool {}

macro_rules! float {
    ($($ty:ty),+ $(,)?) => {$(
        impl Fixed for $ty {
            const WIDTH:usize=core::mem::size_of::<Self>();
            const CONTRACT:[u8;32]=width_contract(concat!(stringify!($ty),"-ieee-bits-le-v1"),Self::WIDTH,&[]);
            fn encode(&self,out:&mut[u8]) {out.copy_from_slice(&self.to_le_bytes());}
            fn decode(bytes:&[u8])->Result<Self> {Ok(Self::from_le_bytes(bytes.try_into().map_err(|_|Error::Bounds)?))}
        }
    )+};
}
float!(f32, f64);

/// Declare a concrete fixed record. Fields concatenate in declaration order;
/// offsets are sums of their encoded widths, never Rust native field offsets.
/// Include the declaration and any custom codec/comparator sources in its owner
/// memory contract. Prefix with `key` to also require canonical FixedKey fields.
///
/// ```
/// use cdk_rsx_engine_minima::{fixed_record, Fixed, FixedBytes};
/// fixed_record! {
///     key
///     #[derive(Clone, Debug)]
///     pub struct Record { pub id: u64, pub tag: FixedBytes<10> }
/// }
/// assert_eq!(Record::WIDTH, 18);
/// let row = Record { id: 7, tag: FixedBytes(*b"0123456789") };
/// let mut bytes = [0; Record::WIDTH];
/// row.encode(&mut bytes);
/// assert_eq!(&bytes[8..], b"0123456789");
/// assert_eq!(Record::decode(&bytes).unwrap(), row);
/// ```
#[macro_export]
macro_rules! fixed_record {
    (key $(#[$attribute:meta])* $visibility:vis struct $name:ident { $($field_visibility:vis $field:ident : $ty:ty),* $(,)? }) => {
        $crate::fixed_record! {#[derive(PartialEq, Eq, PartialOrd, Ord)] $(#[$attribute])* $visibility struct $name {$($field_visibility $field:$ty),*}}
        const _: () = { fn require<T:$crate::FixedKey>() {} $(let _ = require::<$ty> as fn();)* };
        // SAFETY: every complete field has canonical identity and the record's
        // derived/declared Ord must agree with Eq as required by FixedKey.
        unsafe impl $crate::FixedKey for $name {}
    };
    ($(#[$attribute:meta])* $visibility:vis struct $name:ident { $($field_visibility:vis $field:ident : $ty:ty),* $(,)? }) => {
        $(#[$attribute])* $visibility struct $name {$($field_visibility $field:$ty),*}
        impl $crate::Fixed for $name {
            const WIDTH:usize=0 $(+ <$ty as $crate::Fixed>::WIDTH)*;
            const CONTRACT:[u8;32]=$crate::contract(concat!(module_path!(),"::",stringify!($name),"-fixed-record-v1"),&[$(stringify!($field)),*],&[$(<$ty as $crate::Fixed>::CONTRACT),*]);
            fn encode(&self,out:&mut[u8]) {
                assert_eq!(out.len(),Self::WIDTH);
                let mut at=0;
                $(<$ty as $crate::Fixed>::encode(&self.$field,&mut out[at..at+<$ty as $crate::Fixed>::WIDTH]);at+=<$ty as $crate::Fixed>::WIDTH;)*
                let _=at;
            }
            fn decode(bytes:&[u8])->$crate::Result<Self> {
                if bytes.len()!=Self::WIDTH {return Err($crate::Error::Bounds);}
                let mut at=0;
                let value=Self {$($field:{let value=<$ty as $crate::Fixed>::decode(&bytes[at..at+<$ty as $crate::Fixed>::WIDTH])?;at+=<$ty as $crate::Fixed>::WIDTH;value}),*};
                let _=at;
                Ok(value)
            }
        }
    };
}

/// Exactly N uninterpreted bytes; comparison is lexicographic byte order.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixedBytes<const N: usize>(pub [u8; N]);
impl<const N: usize> Fixed for FixedBytes<N> {
    const WIDTH: usize = N;
    const CONTRACT: [u8; 32] = width_contract("fixed-bytes-v1", N, &[]);
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&self.0);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(bytes.try_into().map_err(|_| Error::Bounds)?))
    }
}
// SAFETY: an exact byte array is its own canonical identity.
unsafe impl<const N: usize> FixedKey for FixedBytes<N> {}
// SAFETY: inline bytes own no backing storage.
unsafe impl<const N: usize> NyxusData for FixedBytes<N> {
    const __NYXUS_POLICY: [u8; 32] = <Self as Fixed>::CONTRACT;
}

/// Exactly N UTF-8 bytes, not N characters. No truncation, padding or length
/// prefix. UTF-8 validity and exact width are checked at external construction.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixedText<const N: usize>([u8; N]);
impl<const N: usize> FixedText<N> {
    pub fn new(text: &str) -> Result<Self> {
        Ok(Self(text.as_bytes().try_into().map_err(|_| {
            Error::InvalidInput("exact UTF-8 byte width")
        })?))
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0).expect("validated FixedText")
    }
    pub const fn as_bytes(&self) -> &[u8; N] {
        &self.0
    }
}
impl<const N: usize> TryFrom<&str> for FixedText<N> {
    type Error = Error;
    fn try_from(text: &str) -> Result<Self> {
        Self::new(text)
    }
}
impl<const N: usize> Fixed for FixedText<N> {
    const WIDTH: usize = N;
    const CONTRACT: [u8; 32] = width_contract("exact-utf8-byte-lexicographic-v1", N, &[]);
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&self.0);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let value = Self(bytes.try_into().map_err(|_| Error::Bounds)?);
        core::str::from_utf8(&value.0).map_err(|_| Error::Corrupt("fixed UTF-8"))?;
        Ok(value)
    }
}
// SAFETY: valid UTF-8 has unique bytes; byte order agrees with Rust str ordering.
unsafe impl<const N: usize> FixedKey for FixedText<N> {}
// SAFETY: inline validated bytes own no backing storage.
unsafe impl<const N: usize> NyxusData for FixedText<N> {
    const __NYXUS_POLICY: [u8; 32] = <Self as Fixed>::CONTRACT;
}

impl<T: Fixed, const N: usize> Fixed for [T; N] {
    const WIDTH: usize = match T::WIDTH.checked_mul(N) {
        Some(width) => width,
        None => panic!("fixed array width overflow"),
    };
    const CONTRACT: [u8; 32] = width_contract("fixed-array-v1", N, &[T::CONTRACT]);
    fn encode(&self, out: &mut [u8]) {
        assert_eq!(out.len(), Self::WIDTH);
        for (index, value) in self.iter().enumerate() {
            let at = index * T::WIDTH;
            value.encode(&mut out[at..at + T::WIDTH]);
        }
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::WIDTH {
            return Err(Error::Bounds);
        }
        core::array::try_from_fn(|index| {
            let at = index * T::WIDTH;
            T::decode(&bytes[at..at + T::WIDTH])
        })
    }
}
// SAFETY: fixed offsets compose canonical identities; array Ord is lexicographic.
unsafe impl<T: FixedKey, const N: usize> FixedKey for [T; N] {}

macro_rules! tuple {
    ($($ty:ident:$index:tt),+ $(,)?) => {
        impl<$($ty:Fixed),+> Fixed for ($($ty,)+) {
            const WIDTH:usize=0 $(+ $ty::WIDTH)+;
            const CONTRACT:[u8;32]=width_contract("fixed-tuple-v1",Self::WIDTH,&[$($ty::CONTRACT),+]);
            fn encode(&self,out:&mut[u8]) {
                assert_eq!(out.len(),Self::WIDTH);
                let mut at=0;
                $(self.$index.encode(&mut out[at..at+$ty::WIDTH]); at += $ty::WIDTH;)+
                let _=at;
            }
            fn decode(bytes:&[u8])->Result<Self> {
                if bytes.len()!=Self::WIDTH {return Err(Error::Bounds);}
                let mut at=0;
                let result=($( {let value=$ty::decode(&bytes[at..at+$ty::WIDTH])?;at += $ty::WIDTH;value}, )+);
                let _=at;
                Ok(result)
            }
        }
        // SAFETY: canonical fixed field encodings and tuple lexicographic Ord compose.
        unsafe impl<$($ty:FixedKey),+> FixedKey for ($($ty,)+) {}
    };
}
tuple!(A:0);
tuple!(A:0,B:1);
tuple!(A:0,B:1,C:2);
tuple!(A:0,B:1,C:2,D:3);
tuple!(A:0,B:1,C:2,D:3,E:4);
tuple!(A:0,B:1,C:2,D:3,E:4,F:5);
