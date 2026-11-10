//! The dcid format: `[object Nat][minimal canister bytes][3-bit byte-count-minus-one]`.
//! Only ten-byte numbered IC canisters ending in `01 01` are accepted.
//! Object IDs have no numeric size limit. Wire decoding bounds their byte size.

pub use cdk_rsx_wire::Nat;
pub use ic_principal::Principal;
use num_bigint::BigUint;
use std::fmt;

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, cdk_rsx_wire::WireType, serde::Serialize, serde::Deserialize,
)]
pub enum Error {
    #[serde(rename = "invalidPrincipal")]
    InvalidPrincipal,
    #[serde(rename = "overflow")]
    Overflow,
    #[serde(rename = "nonCanonical")]
    NonCanonical,
}

impl Error {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidPrincipal => "invalidPrincipal",
            Self::Overflow => "overflow",
            Self::NonCanonical => "nonCanonical",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
impl std::error::Error for Error {}

fn canister_number(principal: &Principal) -> Result<u64, Error> {
    let bytes = principal.as_slice();
    if bytes.len() != 10 || bytes[8..] != [1, 1] {
        return Err(Error::InvalidPrincipal);
    }
    let mut number = [0; 8];
    number.copy_from_slice(&bytes[..8]);
    Ok(u64::from_be_bytes(number))
}

fn principal_from_number(number: u64) -> Principal {
    let mut bytes = [1; 10];
    bytes[..8].copy_from_slice(&number.to_be_bytes());
    Principal::from_slice(&bytes)
}

/// Checks the numbered-canister representation, not network existence.
pub fn is_canister(principal: &Principal) -> bool {
    canister_number(principal).is_ok()
}

/// Encode the complete canister number, below 2^64.
pub fn encode(principal: &Principal) -> Result<Nat, Error> {
    canister_number(principal).map(Nat::from)
}

/// Restore a numbered canister, rejecting values at or above 2^64.
pub fn decode(number: &Nat) -> Result<Principal, Error> {
    Ok(principal_from_number(
        number.try_to_u64().ok_or(Error::Overflow)?,
    ))
}

/// Encode a principal and an arbitrary-size object Nat in the canonical dcid format.
pub fn encode_with_id(principal: &Principal, object_id: &Nat) -> Result<Nat, Error> {
    let number = canister_number(principal)?;
    let width = ((64 - number.leading_zeros()).div_ceil(8)).max(1) as usize;
    let payload = (magnitude(object_id) << (width * 8)) + BigUint::from(number);
    Ok(nat((payload << 3usize) + BigUint::from(width - 1)))
}

/// Restore both values, rejecting redundant leading canister bytes.
pub fn decode_with_id(key: &Nat) -> Result<(Principal, Nat), Error> {
    let code = (key.as_le_bytes().first().copied().unwrap_or(0) & 7) as usize;
    let width = code + 1;
    let payload = magnitude(key) >> 3usize;
    let low = payload.iter_u64_digits().next().unwrap_or(0);
    let number = low & (u64::MAX >> ((8 - width) * 8));
    if code > 0 && number < (1u64 << (code * 8)) {
        return Err(Error::NonCanonical);
    }
    Ok((principal_from_number(number), nat(payload >> (width * 8))))
}

fn magnitude(value: &Nat) -> BigUint {
    BigUint::from_bytes_le(value.as_le_bytes())
}

fn nat(value: BigUint) -> Nat {
    let mut bytes = value.to_bytes_le();
    while bytes.last() == Some(&0) {
        bytes.pop();
    }
    Nat::from_le_bytes(bytes).expect("normalized unsigned magnitude")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseNatError;
impl fmt::Display for ParseNatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected an unsigned decimal or 0x-prefixed hexadecimal integer")
    }
}
impl std::error::Error for ParseNatError {}

/// Parse lossless JSON decimal strings or hexadecimal strings. No floats or signs.
pub fn parse_nat(text: &str) -> Result<Nat, ParseNatError> {
    let text = text.trim();
    let (digits, radix) = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(digits) => (digits, 16),
        None => (text, 10),
    };
    if digits.is_empty()
        || !digits.bytes().all(|b| match radix {
            16 => b.is_ascii_hexdigit(),
            _ => b.is_ascii_digit(),
        })
    {
        return Err(ParseNatError);
    }
    BigUint::parse_bytes(digits.as_bytes(), radix)
        .map(nat)
        .ok_or(ParseNatError)
}

pub fn to_decimal(value: &Nat) -> String {
    magnitude(value).to_str_radix(10)
}

pub fn to_hex(value: &Nat) -> String {
    format!("0x{}", magnitude(value).to_str_radix(16))
}
