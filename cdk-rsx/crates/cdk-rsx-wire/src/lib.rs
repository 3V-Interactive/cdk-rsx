//! Evolving IC Wire payloads and method frames shared by controlled Rust peers.
//!
//! Consumers own protocol identities, deterministic field order, admission limits,
//! authentication and exact retained retry bytes. No Candid reader is provided.

include!(concat!(env!("OUT_DIR"), "/source_policy.rs"));

#[doc(hidden)]
pub use ic_wire as upstream;
use ic_wire::{
    Direction, Encoding,
    evolution::{
        Projected, decode_projected, encode_projected_into, encode_projected_to_slice,
        projected_len,
    },
};
pub use ic_wire::{Error, LimitKind, Limits};
/// Serialize byte buffers as bytes rather than a sequence of individual integers.
pub use serde_bytes as bytes;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

pub mod evolve;

pub fn encode<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<Vec<u8>, Error> {
    encode_value(value, Encoding::Payload, limits)
}

pub fn encode_into<T: Serialize + ?Sized>(
    value: &T,
    limits: Limits,
    storage: &mut Vec<u8>,
) -> Result<(), Error> {
    write_to_vec(value, Encoding::Payload, limits, storage)
}

pub fn encode_to_slice<'out, T: Serialize + ?Sized>(
    value: &T,
    limits: Limits,
    storage: &'out mut [u8],
) -> Result<&'out mut [u8], Error> {
    write_to_slice(value, Encoding::Payload, limits, storage)
}

pub fn encoded_len<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<usize, Error> {
    projected_len(&Projected::empty(value), Encoding::Payload, limits)
}

pub fn decode<'de, T: Deserialize<'de>>(input: &'de [u8], limits: Limits) -> Result<T, Error> {
    decode_value(input, Encoding::Payload, limits)
}

/// Lend the completed payload to a synchronous consumer, using caller scratch when it fits.
///
/// Larger payloads repeat admission when encoding into owned storage. The consumer runs
/// only after successful encoding and after the input value is dropped.
pub fn with_encoded<T: Serialize, R>(
    value: T,
    limits: Limits,
    scratch: &mut [u8],
    consume: impl FnOnce(&[u8]) -> R,
) -> Result<R, Error> {
    let len = encoded_len(&value, limits)?;
    if let Some(output) = scratch.get_mut(..len) {
        write_sized_slice(&value, Encoding::Payload, limits, output)?;
        drop(value);
        Ok(consume(output))
    } else {
        let bytes = encode(&value, limits)?;
        drop(value);
        Ok(consume(&bytes))
    }
}

pub fn encode_request<T: Serialize + ?Sized>(
    method: u64,
    value: &T,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    encode_value(value, request(method), limits)
}

pub fn encode_request_into<T: Serialize + ?Sized>(
    method: u64,
    value: &T,
    limits: Limits,
    storage: &mut Vec<u8>,
) -> Result<(), Error> {
    write_to_vec(value, request(method), limits, storage)
}

pub fn encode_request_to_slice<'out, T: Serialize + ?Sized>(
    method: u64,
    value: &T,
    limits: Limits,
    storage: &'out mut [u8],
) -> Result<&'out mut [u8], Error> {
    write_to_slice(value, request(method), limits, storage)
}

pub fn decode_request<'de, T: Deserialize<'de>>(
    method: u64,
    input: &'de [u8],
    limits: Limits,
) -> Result<T, Error> {
    decode_value(input, request(method), limits)
}

pub fn encode_response<T: Serialize + ?Sized>(
    method: u64,
    value: &T,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    encode_value(value, response(method), limits)
}

pub fn encode_response_into<T: Serialize + ?Sized>(
    method: u64,
    value: &T,
    limits: Limits,
    storage: &mut Vec<u8>,
) -> Result<(), Error> {
    write_to_vec(value, response(method), limits, storage)
}

pub fn encode_response_to_slice<'out, T: Serialize + ?Sized>(
    method: u64,
    value: &T,
    limits: Limits,
    storage: &'out mut [u8],
) -> Result<&'out mut [u8], Error> {
    write_to_slice(value, response(method), limits, storage)
}

pub fn decode_response<'de, T: Deserialize<'de>>(
    method: u64,
    input: &'de [u8],
    limits: Limits,
) -> Result<T, Error> {
    decode_value(input, response(method), limits)
}

pub fn encoded_frame_len<T: Serialize + ?Sized>(value: &T, limits: Limits) -> Result<usize, Error> {
    projected_len(&Projected::empty(value), request(0), limits)
}

fn request(method: u64) -> Encoding {
    Encoding::Frame {
        method,
        direction: Direction::Request,
    }
}

fn response(method: u64) -> Encoding {
    Encoding::Frame {
        method,
        direction: Direction::Response,
    }
}

fn write_to_slice<'out, T: Serialize + ?Sized>(
    value: &T,
    encoding: Encoding,
    limits: Limits,
    storage: &'out mut [u8],
) -> Result<&'out mut [u8], Error> {
    let len = projected_len(&Projected::empty(value), encoding, limits)?;
    let output = storage
        .get_mut(..len)
        .ok_or(Error::Limit(LimitKind::Output))?;
    write_sized_slice(value, encoding, limits, output)?;
    Ok(output)
}

fn write_sized_slice<T: Serialize + ?Sized>(
    value: &T,
    encoding: Encoding,
    limits: Limits,
    output: &mut [u8],
) -> Result<(), Error> {
    let expected = output.len();
    let written =
        encode_projected_to_slice(output, encoding, limits, |_| Ok(Projected::empty(value)))?;
    if written.len() != expected {
        return Err(Error::Malformed);
    }
    Ok(())
}

fn encode_value<T: Serialize + ?Sized>(
    value: &T,
    encoding: Encoding,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    let mut output = Vec::new();
    write_to_vec(value, encoding, limits, &mut output)?;
    Ok(output)
}

fn write_to_vec<T: Serialize + ?Sized>(
    value: &T,
    encoding: Encoding,
    limits: Limits,
    output: &mut Vec<u8>,
) -> Result<(), Error> {
    encode_projected_into(output, encoding, limits, |_| Ok(Projected::empty(value))).map(|_| ())
}

fn decode_value<'de, T: Deserialize<'de>>(
    input: &'de [u8],
    encoding: Encoding,
    limits: Limits,
) -> Result<T, Error> {
    decode_projected(
        input,
        encoding,
        limits,
        |message: Projected<'de, T>, context| {
            message.extensions.visit(context, |_, _| Ok(()))?;
            Ok(message.core)
        },
    )
}

/// Arbitrary unsigned integer: minimal little-endian magnitude; zero is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Nat(Vec<u8>);
impl Nat {
    pub fn from_le_bytes(bytes: Vec<u8>) -> Result<Self, Error> {
        if bytes.last() == Some(&0) {
            return Err(Error::Malformed);
        }
        Ok(Self(bytes))
    }
    pub fn as_le_bytes(&self) -> &[u8] {
        &self.0
    }
    pub fn into_le_bytes(self) -> Vec<u8> {
        self.0
    }
    pub fn try_to_u64(&self) -> Option<u64> {
        let mut bytes = [0; 8];
        bytes.get_mut(..self.0.len())?.copy_from_slice(&self.0);
        Some(u64::from_le_bytes(bytes))
    }
    pub fn try_to_u128(&self) -> Option<u128> {
        let mut bytes = [0; 16];
        bytes.get_mut(..self.0.len())?.copy_from_slice(&self.0);
        Some(u128::from_le_bytes(bytes))
    }
}
impl From<u64> for Nat {
    fn from(value: u64) -> Self {
        let mut bytes = value.to_le_bytes().to_vec();
        while bytes.last() == Some(&0) {
            bytes.pop();
        }
        Self(bytes)
    }
}
impl From<u32> for Nat {
    fn from(value: u32) -> Self {
        Self::from(u64::from(value))
    }
}
impl From<u128> for Nat {
    fn from(value: u128) -> Self {
        let mut bytes = value.to_le_bytes().to_vec();
        while bytes.last() == Some(&0) {
            bytes.pop();
        }
        Self(bytes)
    }
}
impl Serialize for Nat {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(&self.0)
    }
}
impl<'de> Deserialize<'de> for Nat {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes = serde_bytes::ByteBuf::deserialize(deserializer)?.into_vec();
        Self::from_le_bytes(bytes).map_err(D::Error::custom)
    }
}

/// Arbitrary signed integer: sign followed by an unsigned magnitude.
/// A negative zero is invalid.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Int {
    negative: bool,
    magnitude: Nat,
}
impl Int {
    pub fn new(negative: bool, magnitude: Nat) -> Result<Self, Error> {
        if negative && magnitude.as_le_bytes().is_empty() {
            return Err(Error::Malformed);
        }
        Ok(Self {
            negative,
            magnitude,
        })
    }
    pub fn is_negative(&self) -> bool {
        self.negative
    }
    pub fn magnitude(&self) -> &Nat {
        &self.magnitude
    }
    pub fn into_parts(self) -> (bool, Nat) {
        (self.negative, self.magnitude)
    }
    pub fn try_to_i64(&self) -> Option<i64> {
        let magnitude = self.magnitude.try_to_u64()?;
        if self.negative {
            if magnitude == 1 << 63 {
                Some(i64::MIN)
            } else {
                i64::try_from(magnitude).ok()?.checked_neg()
            }
        } else {
            i64::try_from(magnitude).ok()
        }
    }
    pub fn try_to_u64(&self) -> Option<u64> {
        if self.negative {
            None
        } else {
            self.magnitude.try_to_u64()
        }
    }
}
impl From<u64> for Int {
    fn from(value: u64) -> Self {
        Self {
            negative: false,
            magnitude: value.into(),
        }
    }
}
impl From<i64> for Int {
    fn from(value: i64) -> Self {
        Self {
            negative: value < 0,
            magnitude: value.unsigned_abs().into(),
        }
    }
}
impl Serialize for Int {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (&self.negative, &self.magnitude).serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for Int {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (negative, magnitude) = <(bool, Nat)>::deserialize(deserializer)?;
        Self::new(negative, magnitude).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LIMITS: Limits = Limits {
        bytes: 1024,
        allocation: 32768,
        nodes: 256,
        depth: 16,
    };

    #[test]
    fn method_identity_direction_and_complete_consumption_are_preserved() {
        let data = (17u64, "owned".to_owned(), vec![1u32, 2, 3]);
        let bytes = encode_request(7, &data, LIMITS).unwrap();
        assert_eq!(
            decode_request::<(u64, String, Vec<u32>)>(7, &bytes, LIMITS).unwrap(),
            data
        );
        assert_eq!(
            decode_request::<(u64, String, Vec<u32>)>(8, &bytes, LIMITS),
            Err(Error::Identity)
        );
        assert_eq!(
            decode_response::<(u64, String, Vec<u32>)>(7, &bytes, LIMITS),
            Err(Error::Identity)
        );
        let mut trailing = bytes;
        trailing.push(0);
        assert_eq!(
            decode_request::<(u64, String, Vec<u32>)>(7, &trailing, LIMITS),
            Err(Error::Trailing)
        );
    }

    #[test]
    fn arbitrary_integer_range_and_minimal_magnitude_are_preserved() {
        let huge = Nat::from_le_bytes(vec![255; 80]).unwrap();
        let bytes = encode(&huge, LIMITS).unwrap();
        assert_eq!(decode::<Nat>(&bytes, LIMITS).unwrap(), huge);
        assert_eq!(huge.try_to_u128(), None);
        assert_eq!(Nat::from(u128::MAX).try_to_u128(), Some(u128::MAX));
        assert_eq!(Nat::from_le_bytes(vec![0]), Err(Error::Malformed));
        assert_eq!(Int::new(true, Nat::default()), Err(Error::Malformed));
        for value in [i64::MIN, -1, 0, 1, i64::MAX] {
            let int = Int::from(value);
            assert_eq!(
                decode::<Int>(&encode(&int, LIMITS).unwrap(), LIMITS).unwrap(),
                int
            );
            assert_eq!(int.try_to_i64(), Some(value));
        }
    }
}

/// Maximum encoded frame for ordinary requests and replies, including Wire
/// metadata. Ingress and cross-subnet calls also need transport headroom.
///
/// Allow a full frame of one-byte integers. On a 64-bit producer, sizing and
/// writing together can charge eight visits and 256 accounting bytes per
/// element. Leave room for the frame reservation and tuple bookkeeping.
/// These are finite Serde work allowances. No buffer of this size is reserved.
pub const DEFAULT_LIMITS: Limits = Limits {
    bytes: 2 * 1024 * 1024,
    allocation: 520 * 1024 * 1024,
    nodes: 17 * 1024 * 1024,
    depth: 64,
};

/// The historical 2 MiB opt-in now matches the default frame budget.
pub const LARGE_PAYLOAD_LIMITS: Limits = DEFAULT_LIMITS;
pub use cdk_rsx_macros::WireTypeStandalone as WireType;
#[cfg(not(target_family = "wasm"))]
mod schema;
#[cfg(not(target_family = "wasm"))]
pub mod typescript;
#[cfg(not(target_family = "wasm"))]
pub use schema::{Registry, Schema, WireBytesType, WireType, bytes_schema};
#[cfg(not(target_family = "wasm"))]
#[doc(hidden)]
pub use serde_json;

impl PartialOrd for Nat {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Nat {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}
macro_rules! nat_from { ($($t:ty),*) => {$(impl From<$t> for Nat { fn from(value:$t)->Self {Self::from(value as u128)} })*}; }
nat_from!(u8, u16, usize);
macro_rules! int_from_signed { ($($t:ty),*) => {$(impl From<$t> for Int { fn from(value:$t)->Self { let v=value as i128; Self {negative:v<0,magnitude:Nat::from(v.unsigned_abs())} } })*}; }
macro_rules! int_from_unsigned { ($($t:ty),*) => {$(impl From<$t> for Int { fn from(value:$t)->Self { Self {negative:false,magnitude:Nat::from(value as u128)} } })*}; }
int_from_signed!(i8, i16, i32, i128, isize);
int_from_unsigned!(u8, u16, u32, u128, usize);

impl PartialOrd for Int {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Int {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        match (self.negative, other.negative) {
            (true, false) => core::cmp::Ordering::Less,
            (false, true) => core::cmp::Ordering::Greater,
            (true, true) => other.magnitude.cmp(&self.magnitude),
            (false, false) => self.magnitude.cmp(&other.magnitude),
        }
    }
}

/// Validate a compiled endpoint budget before the canister can be built.
pub const fn assert_limits(limits: Limits) -> Limits {
    assert!(limits.bytes > 0, "Wire byte limit must be positive");
    assert!(
        limits.allocation >= limits.bytes,
        "Wire allocation allowance must cover its byte allowance"
    );
    assert!(
        limits.nodes > 0 && limits.depth > 0,
        "Wire traversal limits must be positive"
    );
    limits
}
