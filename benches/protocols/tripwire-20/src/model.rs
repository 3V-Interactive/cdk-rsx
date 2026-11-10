//! Shared logical values, selected-byte business work and producer recipes.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Transfer {
    pub from: u64,
    pub to: u64,
    pub amount: u64,
    pub nonce: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Hash {
    pub nonce: u64,
    pub digest: [u8; 32],
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct BlobReq {
    pub user_id: u64,
    pub nonce: u64,
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Triple {
    pub nonce: u64,
    #[serde(with = "serde_bytes")]
    pub first: Vec<u8>,
    #[serde(with = "serde_bytes")]
    pub middle: Vec<u8>,
    #[serde(with = "serde_bytes")]
    pub last: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Profile {
    pub user_id: u64,
    pub flags: u8,
    pub name: String,
    pub bio: String,
    #[serde(with = "serde_bytes")]
    pub avatar: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Rows {
    pub nonce: u64,
    pub count: u32,
    #[serde(with = "serde_bytes")]
    pub rows: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Ack {
    pub accepted: bool,
    pub id: u64,
    pub total: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Stats {
    pub len: u64,
    pub checksum: u64,
    pub extra: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct ProfileOut {
    pub user_id: u64,
    pub flags: u8,
    pub name: String,
    pub bio_len: u64,
    pub checksum: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "wire", derive(cdk_rsx::WireType))]
#[cfg_attr(feature = "candid", derive(::candid::CandidType))]
pub struct Blob {
    #[serde(with = "serde_bytes")]
    pub data: Vec<u8>,
}

pub fn increment(value: u64) -> u64 {
    value.wrapping_add(1)
}

pub fn transfer(from: u64, to: u64, amount: u64, nonce: u64) -> Ack {
    Ack {
        accepted: amount > 0 && from != to,
        id: nonce,
        total: from.wrapping_add(to).wrapping_add(amount),
    }
}

pub fn hash_digest(nonce: u64, mut digest: [u8; 32]) -> [u8; 32] {
    let nonce = nonce.to_le_bytes();
    for (index, byte) in digest.iter_mut().enumerate() {
        *byte ^= nonce[index % nonce.len()];
    }
    digest
}

pub fn admit_user(user_id: u64, nonce: u64) -> Ack {
    Ack {
        accepted: user_id != 0,
        id: nonce,
        total: 0,
    }
}

pub fn admit_profile(user_id: u64, flags: u8) -> Ack {
    Ack {
        accepted: flags & 128 == 0,
        id: user_id,
        total: 0,
    }
}

pub fn admit_rows(nonce: u64, count: u32) -> Ack {
    Ack {
        accepted: count <= 1024,
        id: nonce,
        total: 0,
    }
}

pub const fn fnv_start(nonce: u64) -> u64 {
    0xcbf2_9ce4_8422_2325 ^ nonce
}

pub fn fnv_update(mut checksum: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        checksum = (checksum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    checksum
}

pub fn stats(length: usize, checksum: u64, extra: u64) -> Stats {
    Stats {
        len: length as u64,
        checksum,
        extra,
    }
}

pub fn scan_bytes(nonce: u64, bytes: &[u8]) -> Stats {
    let mut checksum = fnv_start(nonce);
    for chunk in bytes.chunks(4096) {
        checksum = fnv_update(checksum, chunk);
    }
    stats(bytes.len(), checksum, 0)
}

pub fn profile_out(user_id: u64, flags: u8, name: &str, bio: &str) -> ProfileOut {
    let checksum = fnv_update(fnv_update(fnv_start(0), name.as_bytes()), bio.as_bytes());
    ProfileOut {
        user_id,
        flags,
        name: name.to_owned(),
        bio_len: bio.len() as u64,
        checksum,
    }
}

pub fn row_amount_sum(rows: &[u8]) -> u64 {
    assert_eq!(rows.len() % 32, 0, "complete packed rows");
    rows.chunks_exact(32).fold(0_u64, |sum, row| {
        let amount = u64::from_le_bytes(row[8..16].try_into().expect("fixed amount width"));
        sum.wrapping_add(amount)
    })
}

pub fn scan_rows(nonce: u64, count: u32, rows: &[u8]) -> Stats {
    assert_eq!(
        rows.len(),
        (count as usize).checked_mul(32).expect("packed row length")
    );
    let mut checksum = fnv_start(nonce);
    let mut total = 0_u64;
    for chunk in rows.chunks(4096) {
        checksum = fnv_update(checksum, chunk);
        total = total.wrapping_add(row_amount_sum(chunk));
    }
    stats(rows.len(), checksum, total)
}

fn pattern_byte(index: usize, seed: u8) -> u8 {
    index
        .wrapping_mul(17)
        .wrapping_add((index >> 8).wrapping_mul(29))
        .wrapping_add(3)
        .wrapping_add(usize::from(seed)) as u8
}

pub fn pattern_bytes(length: usize, seed: u8) -> Vec<u8> {
    (0..length).map(|index| pattern_byte(index, seed)).collect()
}

pub fn pattern_text(length: usize, seed: u8) -> String {
    let bytes = (0..length)
        .map(|index| 32 + pattern_byte(index, seed) % 95)
        .collect();
    String::from_utf8(bytes).expect("generated printable ASCII")
}

#[cfg(not(target_family = "wasm"))]
pub const BOUNDARIES: [u64; 9] = [
    0,
    1,
    127,
    128,
    255,
    256,
    u32::MAX as u64,
    1_u64 << 63,
    u64::MAX,
];

#[cfg(not(target_family = "wasm"))]
pub fn input_value(repetition: usize) -> u64 {
    BOUNDARIES[repetition]
}

#[cfg(not(target_family = "wasm"))]
pub fn input_seed(case: u8, repetition: usize) -> u8 {
    case.wrapping_add(repetition as u8)
}

#[cfg(not(target_family = "wasm"))]
pub fn input_transfer(repetition: usize) -> Transfer {
    Transfer {
        from: 7,
        to: 11,
        amount: input_value(repetition),
        nonce: input_value(repetition),
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn input_hash(repetition: usize) -> Hash {
    let digest = std::array::from_fn(|index| pattern_byte(index, input_seed(3, repetition)));
    Hash {
        nonce: input_value(repetition),
        digest,
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn input_short_text(repetition: usize) -> String {
    format!("hé🦀:{}", input_value(repetition))
}

#[cfg(not(target_family = "wasm"))]
fn utf8_text_8192(seed: u8) -> String {
    let mut text = String::from("hé🦀:");
    text.push_str(&pattern_text(8192 - text.len(), seed));
    text
}

#[cfg(not(target_family = "wasm"))]
pub fn input_long_text(repetition: usize) -> String {
    utf8_text_8192(input_seed(5, repetition))
}

#[cfg(not(target_family = "wasm"))]
pub fn input_blob(case: u8, repetition: usize) -> BlobReq {
    let length = match case {
        6 | 19 => 32768,
        7..=9 => 1048576,
        20 => 262144,
        _ => panic!("blob input case"),
    };
    BlobReq {
        user_id: if case == 8 { 0 } else { 42 },
        nonce: input_value(repetition),
        data: pattern_bytes(length, input_seed(case, repetition)),
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn input_triple(repetition: usize) -> Triple {
    Triple {
        nonce: input_value(repetition),
        first: pattern_bytes(262144, input_seed(10, repetition)),
        middle: pattern_bytes(262144, input_seed(11, repetition)),
        last: pattern_bytes(262144, input_seed(12, repetition)),
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn input_profile(repetition: usize, flags: u8) -> Profile {
    Profile {
        user_id: 42,
        flags,
        name: format!("user-{repetition}:é"),
        bio: utf8_text_8192(input_seed(11, repetition)),
        avatar: pattern_bytes(262144, input_seed(12, repetition)),
    }
}

#[cfg(not(target_family = "wasm"))]
pub fn input_rows(repetition: usize, count: u32) -> Rows {
    let mut rows = Vec::with_capacity(count as usize * 32);
    for row in 0..u64::from(count) {
        for word in [row, row * 7 + 11, row + 100, row % 4] {
            rows.extend_from_slice(&word.to_le_bytes());
        }
    }
    Rows {
        nonce: input_value(repetition),
        count,
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv_uses_nonce_only_at_initialization_and_is_chunk_invariant() {
        assert_eq!(fnv_update(fnv_start(0), b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv_update(fnv_start(0), b"foobar"), 0x8594_4171_f739_67e8);
        let nonce = 0x0123_4567_89ab_cdef;
        assert_eq!(
            scan_bytes(nonce, &[0]).checksum,
            fnv_start(nonce).wrapping_mul(0x0100_0000_01b3)
        );
        let bytes = pattern_bytes(8193, 255);
        let expected = fnv_update(fnv_start(nonce), &bytes);
        for width in [1, 7, 4096, 8192] {
            assert_eq!(
                bytes.chunks(width).fold(fnv_start(nonce), fnv_update),
                expected
            );
        }
    }

    #[test]
    fn scalar_rules_and_admission_conditions_include_rejected_paths() {
        assert_eq!(increment(u64::MAX), 0);
        assert_eq!(
            transfer(7, 11, u64::MAX, 9),
            Ack {
                accepted: true,
                id: 9,
                total: 17
            }
        );
        assert!(!transfer(7, 11, 0, 0).accepted);
        assert!(!transfer(7, 7, 1, 0).accepted);
        assert!(!admit_user(0, 7).accepted);
        assert!(admit_user(1, 7).accepted);
        assert!(admit_profile(42, 127).accepted);
        assert!(!admit_profile(42, 128).accepted);
        assert!(admit_rows(1, 1024).accepted);
        assert!(!admit_rows(1, 1025).accepted);
        let digest = hash_digest(0x0807_0605_0403_0201, [0; 32]);
        for chunk in digest.chunks(8) {
            assert_eq!(chunk, [1, 2, 3, 4, 5, 6, 7, 8]);
        }
    }

    #[test]
    fn producer_recipes_preserve_pattern_wrap_and_utf8_byte_lengths() {
        let bytes = pattern_bytes(258, 255);
        for index in [0, 1, 15, 16, 255, 256, 257] {
            assert_eq!(
                bytes[index],
                ((index as u64 * 17 + (index as u64 >> 8) * 29 + 3 + 255) % 256) as u8
            );
        }
        let text = pattern_text(258, 255);
        assert_eq!(
            text.as_bytes(),
            bytes.iter().map(|byte| 32 + byte % 95).collect::<Vec<_>>()
        );
        assert!(text.bytes().all(|byte| (32..=126).contains(&byte)));
        for repetition in 0..9 {
            assert!(input_short_text(repetition).len() <= 64);
            let long = input_long_text(repetition);
            assert_eq!(long.len(), 8192);
            assert!(long.starts_with("hé🦀:"));
        }
    }

    #[test]
    fn packed_rows_and_profile_results_match_the_logical_contract() {
        let input = input_rows(8, 512);
        assert_eq!(input.rows.len(), 16384);
        assert_eq!(row_amount_sum(&input.rows), 921344);
        let result = scan_rows(input.nonce, input.count, &input.rows);
        assert_eq!(result.extra, 921344);
        assert_eq!(
            result.checksum,
            fnv_update(fnv_start(input.nonce), &input.rows)
        );
        let result = profile_out(42, 1, "é", "🦀");
        assert_eq!(result.bio_len, 4);
        assert_eq!(result.name, "é");
        assert_eq!(result.checksum, fnv_update(fnv_start(0), "é🦀".as_bytes()));
    }
}
