// Shared ordinary Rust oracle; both verifiers compile this exact body.
pub(crate) const LEVEL_STARTS: [usize; 8] = [0, 256, 384, 448, 480, 496, 504, 508];
pub(crate) fn free_count(words: [u64; 8], cell: usize) -> usize {
    let mut result = 0;
    for level in 0..8 {
        let bit = LEVEL_STARTS[level] + (cell >> level);
        result += (words[bit / 64] & (1 << (bit % 64)) != 0) as usize;
    }
    result
}
