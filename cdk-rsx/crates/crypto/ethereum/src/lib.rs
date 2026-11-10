//! Fixed-width Ethereum authorization primitives.
//!
//! Applications define their own EIP-712 schemas and enforce authorization,
//! expiry and nonce rules. This crate performs no IC calls or JSON parsing and
//! acquires no randomness. Signature verification uses an explicitly supplied
//! validated public key and derives its address before accepting authority.
#![no_std]
#![forbid(unsafe_code)]

use cdk_rsx_crypto_hash::{Keccak256, keccak256};
use cdk_rsx_crypto_secp256k1::{EcdsaPublicKey, LowSPolicy, Signature};

pub type Address = [u8; 20];
pub type Word = [u8; 32];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    PublicKey,
    SignatureLength,
    SignatureScalar,
    HighS,
    RecoveryParity,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::PublicKey => "invalid SEC1 Ethereum public key",
            Self::SignatureLength => "Ethereum signature has an incorrect length",
            Self::SignatureScalar => "invalid Ethereum signature scalar",
            Self::HighS => "Ethereum signature must have low S",
            Self::RecoveryParity => "Ethereum recovery parity must be 0/1 or 27/28",
        })
    }
}

impl core::error::Error for Error {}

/// Parse a wallet's ordinary 65-byte `r || s || v` message signature.
///
/// Only 0/1 and 27/28 encode recovery parity. EIP-155 transaction values and
/// compact EIP-2098 signatures are different formats and are rejected here.
/// Parsing checks scalar bounds and low S. It does not recover a key or check
/// the parity against a signature equation. The local wallet client may use
/// the returned parity to recover its public-key hint; backend verification
/// below instead authenticates the supplied key and expected address directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RsvSignature {
    compact: [u8; 64],
    recovery_parity: u8,
}

impl RsvSignature {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        let bytes: &[u8; 65] = bytes.try_into().map_err(|_| Error::SignatureLength)?;
        let recovery_parity = match bytes[64] {
            0 | 1 => bytes[64],
            27 | 28 => bytes[64] - 27,
            _ => return Err(Error::RecoveryParity),
        };
        parse_compact(&bytes[..64])?;
        Ok(Self {
            compact: bytes[..64].try_into().expect("checked compact signature"),
            recovery_parity,
        })
    }

    pub fn compact(&self) -> &[u8; 64] {
        &self.compact
    }

    pub fn recovery_parity(&self) -> u8 {
        self.recovery_parity
    }
}

fn parse_compact(bytes: &[u8]) -> Result<Signature, Error> {
    if bytes.len() != 64 {
        return Err(Error::SignatureLength);
    }
    let signature = Signature::from_bytes(bytes).map_err(|_| Error::SignatureScalar)?;
    if !signature.is_low_s() {
        return Err(Error::HighS);
    }
    Ok(signature)
}

/// Last twenty octets of Keccak-256 over the uncompressed affine X/Y bytes.
/// The SEC1 `0x04` prefix is excluded from the hash.
pub fn address_from_public_key(public: &[u8]) -> Result<Address, Error> {
    let public = EcdsaPublicKey::from_sec1(public).map_err(|_| Error::PublicKey)?;
    Ok(address_from_validated_public(&public))
}

fn address_from_validated_public(public: &EcdsaPublicKey) -> Address {
    let encoded = public.to_uncompressed();
    let hash = keccak256(&encoded[1..]);
    hash[12..].try_into().expect("twenty address octets")
}

/// Authenticate a canonical 64-byte compact signature using a public-key hint.
///
/// The hint has no authority by itself: its validated point must derive the
/// expected Ethereum address, and its standard ECDSA equation must verify the
/// supplied 32-byte digest. Digests must be reconstructed by the application
/// from its exact signed schema, not accepted from an untrusted client.
/// Malformed inputs are errors; well-formed mismatches return `false`.
/// A 65-byte RSV signature is deliberately not accepted by this function.
pub fn verify_prehash_with_public_key(
    expected_address: &Address,
    digest: &Word,
    public: &[u8],
    signature: &[u8],
) -> Result<bool, Error> {
    parse_compact(signature)?;
    let public = EcdsaPublicKey::from_sec1(public).map_err(|_| Error::PublicKey)?;
    if address_from_validated_public(&public) != *expected_address {
        return Ok(false);
    }
    public
        .verify_prehash(digest, signature, LowSPolicy::RequireLowS)
        .map_err(|_| Error::SignatureScalar)
}

/// ABI/EIP-712 word for a uint64, with big-endian encoding and left zero padding.
pub fn word_u64(value: u64) -> Word {
    let mut word = [0; 32];
    word[24..].copy_from_slice(&value.to_be_bytes());
    word
}

pub fn word_u128(value: u128) -> Word {
    let mut word = [0; 32];
    word[16..].copy_from_slice(&value.to_be_bytes());
    word
}

pub fn word_address(value: &Address) -> Word {
    let mut word = [0; 32];
    word[12..].copy_from_slice(value);
    word
}

pub fn word_bool(value: bool) -> Word {
    word_u64(u64::from(value))
}

/// Keccak-256 of exact consecutive words, without an intermediate allocation.
///
/// EIP-712 `hashStruct` passes the type hash followed by its encoded fields.
/// Dynamic string/bytes fields must first be Keccak hashed; nested structs
/// pass their own `hashStruct`. No schema inference or JSON decoder is present.
pub fn hash_words(words: &[Word]) -> Word {
    let mut hash = Keccak256::new();
    for word in words {
        hash.update(word);
    }
    hash.finalize()
}

/// Standard EIP-712 message digest: Keccak-256(`0x1901 || domain || struct`).
pub fn eip712_digest(domain_separator: &Word, struct_hash: &Word) -> Word {
    let mut hash = Keccak256::new();
    hash.update(&[0x19, 0x01]);
    hash.update(domain_separator);
    hash.update(struct_hash);
    hash.finalize()
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
