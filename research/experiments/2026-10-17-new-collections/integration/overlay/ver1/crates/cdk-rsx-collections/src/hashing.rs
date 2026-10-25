//! Stable key hashing for persistent hash tables and probabilistic filters.
//!
//! Rust's `Hash` byte stream and `DefaultHasher` are not persistent formats.
//! These contracts identify both the algorithm and the key's hash projection.
use cdk_rsx_store::codec::{
    BoundedBytes, BoundedInt, BoundedNat, BoundedString, EncodedBytes, combine_schema,
};
use cdk_rsx_store::{Codec, Result};

/// XXH64 seed zero with the frozen built-in projections and canonical-codec
/// default, format revision one.
pub const CANONICAL_HASH_SCHEMA: u64 = 0x5858_4836_3443_0001;

/// A deterministic persistent hash projection.
///
/// Equal keys must hash equally. The result must remain identical across
/// restarts, native/Wasm execution and executable upgrades. The hash is not
/// required to be unique: hash tables compare complete keys after collisions.
///
/// The default hashes canonical [`Codec`] bytes with XXH64, seed zero. Opt in
/// with `impl StableHash for MyKey {}` when equality compares the complete
/// encoded value. There is deliberately no blanket implementation for every
/// codec: custom equality may ignore encoded fields.
///
/// Override both `stable_hash` and `HASH_SCHEMA` for another projection or
/// algorithm. Changing either mapping requires rebuilding its stored tables
/// and filters. The schema is part of their recursive memory contract. This
/// is a trusted codec-like contract, not a runtime test of every equal pair.
///
/// XXH64 is not cryptographic or resistant to deliberate collision attacks.
/// Supply an appropriate explicit key hash contract when that is required.
pub trait StableHash: Codec {
    const HASH_SCHEMA: u64 = combine_schema(CANONICAL_HASH_SCHEMA, Self::SCHEMA);

    fn stable_hash(&self) -> Result<u64> {
        canonical_hash(self)
    }
}

/// Hash the key's canonical codec bytes. Small fixed encodings stay inline.
pub fn canonical_hash<T: Codec>(value: &T) -> Result<u64> {
    Ok(hash_bytes(EncodedBytes::from_value(value)?.as_slice()))
}

/// XXH64 of the supplied bytes with seed zero.
///
/// This fixed algorithm is useful for custom key projections. It has no
/// implicit Rust type tags, native-layout bytes, process seed or random state.
/// Frame multiple variable fields explicitly, or hash their canonical codec.
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    const P1: u64 = 0x9e37_79b1_85eb_ca87;
    const P2: u64 = 0xc2b2_ae3d_27d4_eb4f;
    const P3: u64 = 0x1656_67b1_9e37_79f9;
    const P4: u64 = 0x85eb_ca77_c2b2_ae63;
    const P5: u64 = 0x27d4_eb2f_1656_67c5;
    #[inline]
    fn lane(bytes: &[u8]) -> u64 {
        u64::from_le_bytes(bytes[..8].try_into().unwrap())
    }
    #[inline]
    fn round(acc: u64, input: u64) -> u64 {
        acc.wrapping_add(input.wrapping_mul(P2))
            .rotate_left(31)
            .wrapping_mul(P1)
    }
    #[inline]
    fn merge(acc: u64, value: u64) -> u64 {
        (acc ^ round(0, value)).wrapping_mul(P1).wrapping_add(P4)
    }

    let mut rest = bytes;
    let mut acc = if rest.len() >= 32 {
        let mut v1 = P1.wrapping_add(P2);
        let mut v2 = P2;
        let mut v3 = 0;
        let mut v4 = 0u64.wrapping_sub(P1);
        while rest.len() >= 32 {
            v1 = round(v1, lane(rest));
            v2 = round(v2, lane(&rest[8..]));
            v3 = round(v3, lane(&rest[16..]));
            v4 = round(v4, lane(&rest[24..]));
            rest = &rest[32..];
        }
        let mut acc = v1
            .rotate_left(1)
            .wrapping_add(v2.rotate_left(7))
            .wrapping_add(v3.rotate_left(12))
            .wrapping_add(v4.rotate_left(18));
        acc = merge(acc, v1);
        acc = merge(acc, v2);
        acc = merge(acc, v3);
        merge(acc, v4)
    } else {
        P5
    };
    acc = acc.wrapping_add(bytes.len() as u64);
    while rest.len() >= 8 {
        acc ^= round(0, lane(rest));
        acc = acc.rotate_left(27).wrapping_mul(P1).wrapping_add(P4);
        rest = &rest[8..];
    }
    if rest.len() >= 4 {
        acc ^= u64::from(u32::from_le_bytes(rest[..4].try_into().unwrap())).wrapping_mul(P1);
        acc = acc.rotate_left(23).wrapping_mul(P2).wrapping_add(P3);
        rest = &rest[4..];
    }
    for byte in rest {
        acc ^= u64::from(*byte).wrapping_mul(P5);
        acc = acc.rotate_left(11).wrapping_mul(P1);
    }
    acc ^= acc >> 33;
    acc = acc.wrapping_mul(P2);
    acc ^= acc >> 29;
    acc = acc.wrapping_mul(P3);
    acc ^ (acc >> 32)
}

macro_rules! integer_hash {
    ($($ty:ty),* $(,)?) => {$(
        impl StableHash for $ty {
            fn stable_hash(&self) -> Result<u64> {
                Ok(hash_bytes(&self.to_le_bytes()))
            }
        }
    )*};
}
integer_hash!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);
impl StableHash for bool {
    fn stable_hash(&self) -> Result<u64> {
        Ok(hash_bytes(&[u8::from(*self)]))
    }
}
impl StableHash for () {
    fn stable_hash(&self) -> Result<u64> {
        Ok(hash_bytes(&[]))
    }
}
impl<const N: usize> StableHash for [u8; N] {
    fn stable_hash(&self) -> Result<u64> {
        Ok(hash_bytes(self))
    }
}
impl<const N: usize> StableHash for BoundedBytes<N> {
    fn stable_hash(&self) -> Result<u64> {
        Ok(hash_bytes(self.as_slice()))
    }
}
impl<const N: usize> StableHash for BoundedString<N> {
    fn stable_hash(&self) -> Result<u64> {
        Ok(hash_bytes(self.as_str().as_bytes()))
    }
}
impl<const N: usize> StableHash for BoundedNat<N> {}
impl<const N: usize> StableHash for BoundedInt<N> {}
impl StableHash for cdk_rsx_store::ResourceId {}
#[cfg(feature = "principal")]
impl StableHash for cdk_rsx_store::codec::Principal {}

// Composite projections hash their children's hashes, not their complete
// encodings: a child may intentionally ignore encoded fields in its equality.
impl<T: StableHash> StableHash for Option<T> {
    const HASH_SCHEMA: u64 = combine_schema(0x484f_5054_494f_0001, T::HASH_SCHEMA);
    fn stable_hash(&self) -> Result<u64> {
        let mut bytes = [0; 9];
        if let Some(value) = self {
            bytes[0] = 1;
            bytes[1..].copy_from_slice(&value.stable_hash()?.to_le_bytes());
        }
        Ok(hash_bytes(&bytes))
    }
}
macro_rules! tuple_hash {
    ($size:literal; $($ty:ident:$index:tt),+) => {
        impl<$($ty: StableHash),+> StableHash for ($($ty,)+) {
            const HASH_SCHEMA: u64 = {
                let mut schema = combine_schema(0x4854_5550_4c45_0001, $size);
                $(schema = combine_schema(schema, $ty::HASH_SCHEMA);)+
                schema
            };
            fn stable_hash(&self) -> Result<u64> {
                let mut bytes = [0; $size * 8];
                $(bytes[$index * 8..($index + 1) * 8]
                    .copy_from_slice(&self.$index.stable_hash()?.to_le_bytes());)+
                Ok(hash_bytes(&bytes))
            }
        }
    };
}
tuple_hash!(2; A:0, B:1);
tuple_hash!(3; A:0, B:1, C:2);
tuple_hash!(4; A:0, B:1, C:2, D:3);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_xxh64_vectors() {
        for (input, expected) in [
            (b"".as_slice(), 0xef46_db37_51d8_e999),
            (b"a".as_slice(), 0xd24e_c4f1_a98c_6e5b),
            (b"abc".as_slice(), 0x44bc_2cf5_ad77_0999),
            (b"message digest".as_slice(), 0x066e_d728_fcee_b3be),
            (
                b"abcdefghijklmnopqrstuvwxyz".as_slice(),
                0xcfe1_f278_fa89_835c,
            ),
        ] {
            assert_eq!(hash_bytes(input), expected);
        }
        // Byte i is (i*37 + length*11) modulo 256. Reference: XXH64 v0.8.3,
        // independently executed C implementation, seed zero.
        for (length, expected) in [
            (31, 0x92dc_e7f3_0470_f96a),
            (32, 0xfd41_88a0_0606_6755),
            (33, 0x724a_dba4_483a_02ba),
            (63, 0xbc90_3313_5ff7_fc80),
            (64, 0x6379_424a_7174_a62a),
            (65, 0x3191_94c8_fe30_b46f),
            (129, 0xbb75_f214_7438_8e6a),
            (1024, 0xa9f4_58f1_f231_e16c),
        ] {
            let bytes: Vec<_> = (0..length).map(|i| (i * 37 + length * 11) as u8).collect();
            assert_eq!(hash_bytes(&bytes), expected);
        }
    }

    #[test]
    fn builtin_projections_match_canonical_bytes() -> Result<()> {
        for value in [0u64, 1, 255, u64::MAX] {
            assert_eq!(value.stable_hash()?, canonical_hash(&value)?);
        }
        for value in [i64::MIN, -1, 0, i64::MAX] {
            assert_eq!(value.stable_hash()?, canonical_hash(&value)?);
        }
        let string = BoundedString::<128>::new("letters/\u{1f980}/text")?;
        assert_eq!(string.stable_hash()?, canonical_hash(&string)?);
        let bytes = BoundedBytes::<128>::new([0, 1, 2, 255])?;
        assert_eq!(bytes.stable_hash()?, canonical_hash(&bytes)?);
        assert_ne!(None::<u64>.stable_hash()?, Some(0u64).stable_hash()?);
        assert_ne!((1u64, 2u64).stable_hash()?, (2u64, 1u64).stable_hash()?);
        Ok(())
    }

    #[test]
    fn composite_hash_preserves_custom_key_equivalence() -> Result<()> {
        struct Key {
            identity: u64,
            ignored: u64,
        }
        impl Codec for Key {
            const SCHEMA: u64 = 0x484b_4559_5445_5354;
            const MAX_SIZE: usize = 16;
            fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
                self.identity.encode(out)?;
                self.ignored.encode(out)
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
                if bytes.len() != 16 {
                    return Err(cdk_rsx_store::Error::Codec("key length"));
                }
                Ok(Self {
                    identity: u64::decode(&bytes[..8])?,
                    ignored: u64::decode(&bytes[8..])?,
                })
            }
        }
        impl PartialEq for Key {
            fn eq(&self, other: &Self) -> bool {
                self.identity == other.identity
            }
        }
        impl Eq for Key {}
        impl StableHash for Key {
            const HASH_SCHEMA: u64 = 0x484b_4559_4841_5348;
            fn stable_hash(&self) -> Result<u64> {
                self.identity.stable_hash()
            }
        }
        let a = Key {
            identity: 7,
            ignored: 10,
        };
        let b = Key {
            identity: 7,
            ignored: 20,
        };
        assert!(a == b);
        assert_ne!(canonical_hash(&a)?, canonical_hash(&b)?);
        assert_eq!(a.stable_hash()?, b.stable_hash()?);
        assert_eq!(
            (Some(a), 9u64).stable_hash()?,
            (Some(b), 9u64).stable_hash()?
        );
        Ok(())
    }
}
