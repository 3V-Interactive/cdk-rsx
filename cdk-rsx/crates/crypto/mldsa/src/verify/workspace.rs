//! Checked views over caller-initialized bytes for public verification only.
use super::{ENTRY_PREFIX, PreparedPublicKey, PublicKey, VerificationScratch, paired_expansion};
use core::mem::{align_of, needs_drop, size_of};

#[repr(C)]
struct Storage {
    key: PreparedPublicKey,
    scratch: VerificationScratch,
}

/// Size of one prepared public key and one verification scratch in bytes.
pub const WORKSPACE_BYTES: usize = size_of::<Storage>();
/// Required alignment of the first byte supplied to [with_workspace].
pub const WORKSPACE_ALIGN: usize = align_of::<Storage>();

// Keep the cast below padding-free in both directions. All fields are fixed
// arrays of u8, u32 or u64, with no validity restrictions or destruction.
const _: () = {
    assert!(!needs_drop::<Storage>());
    assert!(size_of::<PreparedPublicKey>() == 20_544);
    assert!(size_of::<VerificationScratch>() == 8_192);
    assert!(WORKSPACE_BYTES == 20_544 + 8_192);
};

/// A synchronous, reusable public verification workspace. Each new borrow
/// starts without an active key, regardless of the initial bytes.
pub struct Workspace<'a> {
    storage: &'a mut Storage,
    prepared: bool,
}

/// Borrow the first [WORKSPACE_BYTES] initialized bytes for a batch. Returns
/// `None` without invoking `f` or writing if short or misaligned. The caller
/// owns cleanup. No key, signature or verdict is retained by the crate.
///
/// ```compile_fail
/// use cdk_rsx_crypto_mldsa::{WORKSPACE_BYTES, with_workspace};
/// let mut bytes = [0; WORKSPACE_BYTES];
/// let escaped = with_workspace(&mut bytes, |work| work);
/// ```
pub fn with_workspace<R>(bytes: &mut [u8], f: impl FnOnce(&mut Workspace<'_>) -> R) -> Option<R> {
    let bytes = bytes.first_chunk_mut::<WORKSPACE_BYTES>()?;
    let ptr = bytes.as_mut_ptr().cast::<Storage>();
    if !ptr.is_aligned() {
        return None;
    }
    // SAFETY: this exclusive, initialized prefix has exactly Storage's size
    // and alignment. The repr(C) structs contain only integer arrays with
    // no padding. Every bit pattern is valid and all writes preserve the
    // initialization of every byte. The borrow cannot escape the callback.
    #[allow(unsafe_code)]
    let storage = unsafe { &mut *ptr };
    Some(f(&mut Workspace {
        storage,
        prepared: false,
    }))
}

impl Workspace<'_> {
    /// Replace the previous key in place. Both SHAKE streams reuse space in
    /// verification scratch while the products are dead.
    pub fn prepare_paired(&mut self, public: &PublicKey) {
        self.prepare_paired_bytes(public.as_bytes());
    }

    /// Prepare a length-checked public key directly from its encoding,
    /// avoiding a copy into an owned [PublicKey]. Every encoding is valid.
    pub fn prepare_paired_bytes(&mut self, public: &[u8; crate::PUBLIC_KEY_BYTES]) {
        self.prepared = false;
        let Storage { key, scratch } = &mut *self.storage;
        type Streams = [[u8; ENTRY_PREFIX]; 2];
        const { assert!(size_of::<Streams>() <= size_of::<[u64; super::N]>()) };
        // SAFETY: products is an exclusively borrowed initialized array of
        // u64. The shorter byte array has alignment one. It has no padding,
        // and any bytes written by the XOF are valid u64 representations.
        #[allow(unsafe_code)]
        let streams = unsafe { &mut *scratch.products.as_mut_ptr().cast::<Streams>() };
        cdk_rsx_crypto_hash::keccak::shake256_fixed(public, &mut key.tr);
        key.expand_rows(public, paired_expansion(public, streams));
        self.prepared = true;
    }

    /// Check one complete signature. Returns false until a preparation
    /// completes in this scope. Reuse is safe after either verdict.
    #[must_use]
    pub fn verify(&mut self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        self.prepared
            && super::verify(
                super::Material::Workspace(&self.storage.key),
                message,
                context,
                signature,
                &mut self.storage.scratch,
            )
    }

    /// Verify two independent signatures with fresh public keys, in input order.
    /// This consumes the current preparation. Call a preparation method again
    /// before using [Self::verify], even if one of these signatures was invalid.
    #[must_use]
    pub fn verify_pair_bytes(
        &mut self,
        keys: [&[u8; crate::PUBLIC_KEY_BYTES]; 2],
        messages: [&[u8]; 2],
        contexts: [&[u8]; 2],
        signatures: [&[u8]; 2],
    ) -> [bool; 2] {
        self.prepared = false;
        core::cfg_select! {
            all(
                feature = "simd128-ntt",
                target_family = "wasm",
                target_feature = "simd128"
            ) => {
                use super::pair::Pair;
                const {
                    assert!(align_of::<Pair>() <= WORKSPACE_ALIGN);
                    assert!(size_of::<Pair>() <= WORKSPACE_BYTES);
                    assert!(!needs_drop::<Pair>());
                }
                // SAFETY: Pair exclusively reuses initialized Storage. Both layouts
                // contain only integer arrays with no padding or invalid bit patterns.
                #[allow(unsafe_code)]
                let pair = unsafe { &mut *core::ptr::from_mut(self.storage).cast::<Pair>() };
                let rejected = match pair.verify(keys, messages, contexts, signatures) {
                    Ok(results) => return results,
                    Err(malformed) => Some(malformed),
                };
            }
            _ => {
                let rejected = None;
            }
        };
        // Scalar controls check both lanes. A malformed response in the
        // paired decoder leaves the other lane to check independently.
        let results = core::array::from_fn(|lane| {
            if rejected == Some(lane) {
                return false;
            }
            self.prepare_paired_bytes(keys[lane]);
            self.verify(messages[lane], contexts[lane], signatures[lane])
        });
        self.prepared = false;
        results
    }
}

#[test]
fn initialized_storage_matches_the_prepared_key() {
    #[repr(align(8))]
    struct Aligned([u8; WORKSPACE_BYTES]);

    let public = PublicKey::from_bytes(&[0x5c; crate::PUBLIC_KEY_BYTES]).unwrap();
    let expected = public.prepare();
    let mut buffer = Aligned([0xff; WORKSPACE_BYTES]);
    with_workspace(&mut buffer.0, |w| {
        w.prepare_paired(&public);
        assert_eq!(w.storage.key.tr, expected.tr);
        assert_eq!(w.storage.key.t1, expected.t1);
        assert_eq!(w.storage.key.matrix, expected.matrix);
        assert!(!w.verify(b"", b"", b""));
    })
    .unwrap();
    // Reading every byte also checks for uninitialized padding under Miri.
    let bytes = &buffer.0;
    core::hint::black_box(bytes.iter().fold(0_u8, |acc, byte| acc ^ byte));
    assert_eq!(
        &bytes[size_of::<PreparedPublicKey>() - 64..size_of::<PreparedPublicKey>()],
        &expected.tr
    );
}
