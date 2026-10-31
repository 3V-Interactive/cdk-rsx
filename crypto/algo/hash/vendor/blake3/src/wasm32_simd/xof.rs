// Local, explicitly opt-in XOF scheduling for BLAKE3 1.8.7, upstream commit
// f3149ec5bb5449af877ba20377a11008ff499fa2. The distribution's CC0/Apache-2.0/
// Apache-2.0 WITH LLVM-exception licenses apply. This reuses the existing Wasm
// SIMD round and transpose helpers; the compression function and bytes do not change.

use super::{
    BLOCK_LEN, CVWords, DEGREE, IV, compress_xof, counter_high, counter_low, round, set1,
    set4, storeu, transpose_vecs, v128, xor,
};

const OUTPUT_GROUP_LEN: usize = DEGREE * BLOCK_LEN;

// Each input vector holds one word from four independent output blocks. After
// transposition, each vector holds four consecutive words from one output block.
// Store this quarter directly, without a 256-byte output temporary.
#[inline(always)]
unsafe fn store_quarter(a: v128, b: v128, c: v128, d: v128, out: *mut u8) {
    let mut words = [a, b, c, d];
    transpose_vecs(&mut words);
    // The caller supplies one quarter of four complete 64-byte output blocks.
    // storeu permits every alignment, including byte-aligned OutputReader slices.
    unsafe {
        storeu(words[0], out);
        storeu(words[1], out.add(BLOCK_LEN));
        storeu(words[2], out.add(2 * BLOCK_LEN));
        storeu(words[3], out.add(3 * BLOCK_LEN));
    }
}

#[inline(always)]
fn output4(
    cv: &CVWords,
    message: &[v128; 16],
    block_len: v128,
    counter: u64,
    flags: v128,
    out: &mut [u8; OUTPUT_GROUP_LEN],
) {
    // Add before splitting the counter into words, so carry into the high word
    // is retained for every lane. The private compression counter is a u64;
    // public OutputReader positions are bounded separately by their byte limit.
    let c1 = counter.wrapping_add(1);
    let c2 = counter.wrapping_add(2);
    let c3 = counter.wrapping_add(3);
    let mut state = [
        set1(cv[0]),
        set1(cv[1]),
        set1(cv[2]),
        set1(cv[3]),
        set1(cv[4]),
        set1(cv[5]),
        set1(cv[6]),
        set1(cv[7]),
        set1(IV[0]),
        set1(IV[1]),
        set1(IV[2]),
        set1(IV[3]),
        set4(counter_low(counter), counter_low(c1), counter_low(c2), counter_low(c3)),
        set4(counter_high(counter), counter_high(c1), counter_high(c2), counter_high(c3)),
        block_len,
        flags,
    ];
    round(&mut state, message, 0);
    round(&mut state, message, 1);
    round(&mut state, message, 2);
    round(&mut state, message, 3);
    round(&mut state, message, 4);
    round(&mut state, message, 5);
    round(&mut state, message, 6);

    // Root XOF emits all sixteen feed-forward words. The high half XORs the
    // original CV, while the low half XORs the corresponding high state words.
    // State remains unmodified so neither half can overwrite the other's input.
    unsafe {
        store_quarter(
            xor(state[0], state[8]),
            xor(state[1], state[9]),
            xor(state[2], state[10]),
            xor(state[3], state[11]),
            out.as_mut_ptr(),
        );
        store_quarter(
            xor(state[4], state[12]),
            xor(state[5], state[13]),
            xor(state[6], state[14]),
            xor(state[7], state[15]),
            out.as_mut_ptr().add(16),
        );
        store_quarter(
            xor(state[8], set1(cv[0])),
            xor(state[9], set1(cv[1])),
            xor(state[10], set1(cv[2])),
            xor(state[11], set1(cv[3])),
            out.as_mut_ptr().add(32),
        );
        store_quarter(
            xor(state[12], set1(cv[4])),
            xor(state[13], set1(cv[5])),
            xor(state[14], set1(cv[6])),
            xor(state[15], set1(cv[7])),
            out.as_mut_ptr().add(48),
        );
    }
}

#[target_feature(enable = "simd128")]
pub(crate) fn xof_many(
    cv: &CVWords,
    block: &[u8; BLOCK_LEN],
    block_len: u8,
    mut counter: u64,
    flags: u8,
    out: &mut [u8],
) {
    // Only whole blocks belong to this internal API. OutputReader handles its
    // partial byte blocks separately. Check the public length before any store.
    assert_eq!(out.len() % BLOCK_LEN, 0, "whole blocks only");
    let group_bytes = out.len() / OUTPUT_GROUP_LEN * OUTPUT_GROUP_LEN;
    let (groups, tail) = out.split_at_mut(group_bytes);
    if !groups.is_empty() {
        let words = crate::platform::words_from_le_bytes_64(block);
        let message = [
            set1(words[0]),
            set1(words[1]),
            set1(words[2]),
            set1(words[3]),
            set1(words[4]),
            set1(words[5]),
            set1(words[6]),
            set1(words[7]),
            set1(words[8]),
            set1(words[9]),
            set1(words[10]),
            set1(words[11]),
            set1(words[12]),
            set1(words[13]),
            set1(words[14]),
            set1(words[15]),
        ];
        let block_len_vec = set1(block_len as u32);
        let flags_vec = set1(flags as u32);
        for group in groups.chunks_exact_mut(OUTPUT_GROUP_LEN) {
            output4(
                cv,
                &message,
                block_len_vec,
                counter,
                flags_vec,
                group.try_into().unwrap(),
            );
            counter = counter.wrapping_add(DEGREE as u64);
        }
    }
    // Zero to three blocks retain the existing single-compression path.
    for output in tail.chunks_exact_mut(BLOCK_LEN) {
        output.copy_from_slice(&compress_xof(cv, block, block_len, counter, flags));
        counter = counter.wrapping_add(1);
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn check(block_len: u8, counter: u64, flags: u8, blocks: usize, offset: usize) {
        const CAPACITY: usize = 32 * BLOCK_LEN;
        let cv = [0x01234567, 0x89abcdef, 0, u32::MAX, 1, 0x80000000, 17, 42];
        let mut block = [0; BLOCK_LEN];
        for (i, byte) in block.iter_mut().enumerate() {
            *byte = (i as u8).wrapping_mul(37).wrapping_add(11);
        }
        let len = blocks * BLOCK_LEN;
        let mut expected = [0; CAPACITY];
        for (i, output) in expected[..len].chunks_exact_mut(BLOCK_LEN).enumerate() {
            output.copy_from_slice(&crate::portable::compress_xof(
                &cv,
                &block,
                block_len,
                counter.wrapping_add(i as u64),
                flags,
            ));
        }
        let mut actual = [0xa5; CAPACITY + 32];
        xof_many(&cv, &block, block_len, counter, flags, &mut actual[offset..offset + len]);
        assert_eq!(&actual[offset..offset + len], &expected[..len]);
        assert!(actual[..offset].iter().all(|&byte| byte == 0xa5));
        assert!(actual[offset + len..].iter().all(|&byte| byte == 0xa5));
    }

    #[test]
    fn all_output_words_and_tails_match_portable() {
        for block_len in [0, 1, 31, 63, 64] {
            for flags in [
                0,
                crate::ROOT,
                crate::CHUNK_START | crate::CHUNK_END | crate::ROOT,
                crate::PARENT | crate::ROOT,
                crate::KEYED_HASH | crate::ROOT,
                crate::DERIVE_KEY_CONTEXT | crate::ROOT,
                crate::DERIVE_KEY_MATERIAL | crate::ROOT,
            ] {
                for blocks in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 17, 31, 32] {
                    check(block_len, 0x01234567fffffffe, flags, blocks, 1);
                }
            }
        }
    }

    #[test]
    fn full_u64_counters_and_unaligned_output_match_portable() {
        for counter in [
            0,
            u32::MAX as u64 - 2,
            u32::MAX as u64,
            u32::MAX as u64 + 1,
            0x01234567fffffffe,
            0x7ffffffffffffffe,
            u64::MAX - 3,
            u64::MAX - 2,
            u64::MAX - 1,
            u64::MAX,
        ] {
            for blocks in [1, 2, 3, 4, 5, 7, 8, 9] {
                for offset in [0, 1, 7, 15, 16, 31] {
                    check(64, counter, crate::ROOT, blocks, offset);
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "whole blocks only")]
    fn partial_internal_output_rejects_before_store() {
        let mut output = [0xa5; BLOCK_LEN + 1];
        xof_many(&IV, &[0; BLOCK_LEN], 64, 0, crate::ROOT, &mut output);
    }
}
