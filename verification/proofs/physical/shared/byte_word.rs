// Ordinary little-endian value oracle shared across native and deductive checks.
pub fn decode_le(bytes: [u8; 8]) -> u64 {
    (bytes[0] as u64)
        | ((bytes[1] as u64) << 8)
        | ((bytes[2] as u64) << 16)
        | ((bytes[3] as u64) << 24)
        | ((bytes[4] as u64) << 32)
        | ((bytes[5] as u64) << 40)
        | ((bytes[6] as u64) << 48)
        | ((bytes[7] as u64) << 56)
}
pub fn encode_le(word: u64) -> [u8; 8] {
    [word as u8, (word >> 8) as u8, (word >> 16) as u8, (word >> 24) as u8,
     (word >> 32) as u8, (word >> 40) as u8, (word >> 48) as u8, (word >> 56) as u8]
}
