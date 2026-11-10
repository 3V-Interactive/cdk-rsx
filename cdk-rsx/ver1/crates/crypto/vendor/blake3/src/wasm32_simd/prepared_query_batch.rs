// Local opt-in independent-query scheduling for BLAKE3 1.8.7, upstream commit
// f3149ec5bb5449af877ba20377a11008ff499fa2. The distribution's CC0/Apache-2.0/
// Apache-2.0 WITH LLVM-exception licenses apply. The existing vector4 round,
// seven-round schedule and transpose helpers preserve the compression function.

use super::{CVWords, DEGREE, IV, round, set1, set4, storeu, transpose_vecs, v128, xor};

// One batch-local owner holds every explicit secret SIMD working buffer. It is
// allocated once for the entire borrowed output and wiped once on return.
// v128 fields have identical alignment and contain no uninitialized padding.
#[repr(C)]
struct Scratch {
    cv: [v128; 8],
    message: [v128; 16],
    state: [v128; 16],
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let bytes = unsafe {
            core::slice::from_raw_parts_mut(
                (self as *mut Self).cast::<u8>(),
                core::mem::size_of::<Self>(),
            )
        };
        zeroize::Zeroize::zeroize(bytes);
    }
}

impl zeroize::ZeroizeOnDrop for Scratch {}

#[target_feature(enable = "simd128")]
pub(crate) fn fill_query_secrets(
    cv: &CVWords,
    first_query: u64,
    purpose: u8,
    out: &mut [[u8; 32]],
) {
    // The hazmat boundary has checked the entire nonempty query range before
    // any store. Prefix CV is after block zero. This is its final nine-byte
    // block, under root XOF counter zero: CHUNK_START must remain absent.
    let mut scratch = Scratch {
        cv: core::array::from_fn(|i| set1(cv[i])),
        message: [set1(0); 16],
        state: [set1(0); 16],
    };
    scratch.message[2] = set1(purpose as u32);
    for (group_index, group) in out.chunks_mut(DEGREE).enumerate() {
        let query = first_query + (group_index * DEGREE) as u64;
        // Inactive lanes duplicate the last valid query. No wrapped or
        // out-of-domain query is constructed, including a final u64::MAX.
        let q1 = query + core::cmp::min(1, group.len() - 1) as u64;
        let q2 = query + core::cmp::min(2, group.len() - 1) as u64;
        let q3 = query + core::cmp::min(3, group.len() - 1) as u64;
        scratch.message[0] = set4(query as u32, q1 as u32, q2 as u32, q3 as u32);
        scratch.message[1] = set4(
            (query >> 32) as u32,
            (q1 >> 32) as u32,
            (q2 >> 32) as u32,
            (q3 >> 32) as u32,
        );
        scratch.state[..8].copy_from_slice(&scratch.cv);
        scratch.state[8] = set1(IV[0]);
        scratch.state[9] = set1(IV[1]);
        scratch.state[10] = set1(IV[2]);
        scratch.state[11] = set1(IV[3]);
        scratch.state[12] = set1(0);
        scratch.state[13] = set1(0);
        scratch.state[14] = set1(9);
        scratch.state[15] =
            set1((crate::DERIVE_KEY_MATERIAL | crate::CHUNK_END | crate::ROOT) as u32);
        round(&mut scratch.state, &scratch.message, 0);
        round(&mut scratch.state, &scratch.message, 1);
        round(&mut scratch.state, &scratch.message, 2);
        round(&mut scratch.state, &scratch.message, 3);
        round(&mut scratch.state, &scratch.message, 4);
        round(&mut scratch.state, &scratch.message, 5);
        round(&mut scratch.state, &scratch.message, 6);
        // Root XOF's first eight feed-forward words are the complete 32-byte
        // output. Transpose in place after all eight XORs to avoid a second
        // secret output buffer or constructing the unused high XOF half.
        for i in 0..8 {
            scratch.state[i] = xor(scratch.state[i], scratch.state[i + 8]);
        }
        transpose_vecs((&mut scratch.state[..DEGREE]).try_into().unwrap());
        transpose_vecs((&mut scratch.state[DEGREE..2 * DEGREE]).try_into().unwrap());
        for (lane, output) in group.iter_mut().enumerate() {
            // Both stores lie inside this lane's borrowed 32-byte array.
            // storeu accepts byte alignment; no output temporary is required.
            unsafe {
                storeu(scratch.state[lane], output.as_mut_ptr());
                storeu(scratch.state[DEGREE + lane], output.as_mut_ptr().add(16));
            }
        }
    }
}
