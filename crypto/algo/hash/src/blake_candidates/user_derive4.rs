//! Standard BLAKE3 derive_key("rsx.user-key.v1", secret32 || user_id32),
//! independently for four users. No concatenated material buffer or context
//! aggregate is constructed. Uses the existing unchanged BLAKE3 rounds/lanes.
//!
//! Public context words are checked against upstream context hashing in tests.
//! They carry no secret state across calls. Caller inputs/outputs remain owned
//! by the caller; all owned secret lane buffers erase before return.

use super::{
    B3_SCHEDULE, CHUNK_END, CHUNK_START, DERIVE_KEY_MATERIAL, Four, IV, ROOT, Word, lanes, round,
};

const CONTEXT_WORDS: [u32; 8] = [
    0xc795_9168,
    0x221f_e3a6,
    0x1033_2626,
    0xbbc5_e6d8,
    0x6c5c_5ef8,
    0x6794_4c20,
    0x2bcd_5b25,
    0x50ef_6834,
];
const FLAGS: u32 = DERIVE_KEY_MATERIAL | CHUNK_START | CHUNK_END | ROOT;

/// Compile-time selection of the existing four-lane implementation. Native
/// targets and feature-disabled builds use its scalar lane model.
pub const fn uses_wasm_simd() -> bool {
    cfg!(all(
        any(target_arch = "wasm32", target_arch = "wasm64"),
        feature = "wasm-simd"
    ))
}

struct Scratch<const N: usize>([Four; N]);
impl<const N: usize> Drop for Scratch<N> {
    fn drop(&mut self) {
        for word in &mut self.0 {
            // SAFETY: every exclusively borrowed word is initialized. An
            // all-zero Four is a valid value for both selected lane backends.
            unsafe { core::ptr::write_volatile(word, Four::splat(0)) };
        }
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
}

/// Four exact standard derive-key outputs. Each lane may have a completely
/// different secret and user identifier. Widths/order/domain are fixed; no
/// secret-dependent branch, index, backend selection or allocation occurs.
/// The sole64-byte block has counter0, length64 and standard flags75.
#[inline(never)]
pub fn derive4(secrets: [&[u8; 32]; 4], user_ids: [&[u8; 32]; 4], outputs: &mut [[u8; 32]; 4]) {
    derive_parts4_with_words(CONTEXT_WORDS, secrets, user_ids, outputs);
}

// The parent obtains these words only from its checked public derive-context
// hash. Keep one source for state construction and the seven rounds; inlining
// preserves constant folding for the fixed-domain entry point above.
#[inline(always)]
pub(super) fn derive_parts4_with_words(
    context_words: [u32; 8],
    secrets: [&[u8; 32]; 4],
    user_ids: [&[u8; 32]; 4],
    outputs: &mut [[u8; 32]; 4],
) {
    let mut message = Scratch([Four::splat(0); 16]);
    let (secret_words, id_words) = message.0.split_at_mut(8);
    lanes::load32_into(
        secrets,
        secret_words.try_into().expect("eight secret words"),
    );
    lanes::load32_into(user_ids, id_words.try_into().expect("eight ID words"));

    // Literal constant indices expose public context/IV/flags as SIMD
    // immediates. No byte context object or four-copied context carrier exists.
    let mut state = Scratch([
        Four::splat(context_words[0]),
        Four::splat(context_words[1]),
        Four::splat(context_words[2]),
        Four::splat(context_words[3]),
        Four::splat(context_words[4]),
        Four::splat(context_words[5]),
        Four::splat(context_words[6]),
        Four::splat(context_words[7]),
        Four::splat(IV[0]),
        Four::splat(IV[1]),
        Four::splat(IV[2]),
        Four::splat(IV[3]),
        Four::splat(0),
        Four::splat(0),
        Four::splat(64),
        Four::splat(FLAGS),
    ]);
    round(&mut state.0, &message.0, &B3_SCHEDULE[0]);
    round(&mut state.0, &message.0, &B3_SCHEDULE[1]);
    round(&mut state.0, &message.0, &B3_SCHEDULE[2]);
    round(&mut state.0, &message.0, &B3_SCHEDULE[3]);
    round(&mut state.0, &message.0, &B3_SCHEDULE[4]);
    round(&mut state.0, &message.0, &B3_SCHEDULE[5]);
    round(&mut state.0, &message.0, &B3_SCHEDULE[6]);

    for i in 0..8 {
        state.0[i] = state.0[i].xor(state.0[i + 8]);
    }
    // Borrow the finalized lower half instead of creating a separate secret
    // output array. Its existing state guard still erases every owned lane.
    lanes::store(
        (&state.0[..8]).try_into().expect("eight output words"),
        outputs,
    );
    // Both owned lane buffers erase on scope exit. Returned bytes remain
    // caller-owned; no promise is made about every compiler/register temporary.
}

#[cfg(test)]
mod tests;
