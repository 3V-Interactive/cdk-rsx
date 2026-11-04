// Ordinary Rust oracle shared by the Kani producer and Creusot erasure target.
// In Creusot this body is an unverified target only; no proof may call it.
#[cfg_attr(creusot, creusot_std::prelude::trusted)]
pub fn bit_count(word: u64) -> u32 {
    let mut count = 0;
    for bit in 0..64 {
        count += ((word >> bit) & 1) as u32;
    }
    count
}

#[cfg_attr(creusot, creusot_std::prelude::trusted)]
pub fn ceil32_model(value: usize) -> usize {
    ((value as u128 + 31) / 32) as usize
}
