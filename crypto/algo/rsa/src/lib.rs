//! RSA-3072/e65537/PSS-SHA256/MGF1-SHA256/salt32 public verification.
//!
//! Both kernels implement the same policy. The unrolled kernel is an experimental
//! optimization until this workspace's compiled IC artifacts are qualified.
//! No signing, private-key import, ASN.1 policy conversion, or allocation API.
#![no_std]

pub const MODULUS_BYTES: usize = 384;
pub const SIGNATURE_BYTES: usize = 384;
pub const PREPARED_BYTES: usize = 824;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backend {
    Baseline,
    Outer4,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidPublicKey,
    Preparation,
}

unsafe extern "C" {
    fn rsx_rsa_baseline_validate(key: *const u8, len: usize) -> i64;
    fn rsx_rsa_baseline_prepare(key: *const u8, len: usize, out: *mut u8) -> i64;
    fn rsx_rsa_baseline_verify(
        key: *const u8,
        len: usize,
        message: *const u8,
        message_len: usize,
        signature: *const u8,
        signature_len: usize,
        prehash: u32,
    ) -> i64;
    fn rsx_rsa_outer4_verify(
        key: *const u8,
        len: usize,
        message: *const u8,
        message_len: usize,
        signature: *const u8,
        signature_len: usize,
        prehash: u32,
    ) -> i64;
    fn rsx_rsa_baseline_verify_prepared(
        key: *const u8,
        len: usize,
        message: *const u8,
        message_len: usize,
        signature: *const u8,
        signature_len: usize,
        prehash: u32,
    ) -> i64;
    fn rsx_rsa_outer4_verify_prepared(
        key: *const u8,
        len: usize,
        message: *const u8,
        message_len: usize,
        signature: *const u8,
        signature_len: usize,
        prehash: u32,
    ) -> i64;
}

/// Exact unsigned big-endian modulus. Exponent 65537 is implicit.
#[derive(Clone)]
pub struct PublicKey {
    modulus: [u8; MODULUS_BYTES],
}

impl PublicKey {
    /// Checks width, high bit and oddness; it does not prove RSA key strength.
    pub fn from_modulus(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != MODULUS_BYTES {
            return Err(Error::InvalidPublicKey);
        }
        // SAFETY: exact live input region; C neither writes nor retains it.
        if unsafe { rsx_rsa_baseline_validate(bytes.as_ptr(), bytes.len()) } != 1 {
            return Err(Error::InvalidPublicKey);
        }
        let mut modulus = [0; MODULUS_BYTES];
        modulus.copy_from_slice(bytes);
        Ok(Self { modulus })
    }

    pub fn modulus(&self) -> &[u8; MODULUS_BYTES] {
        &self.modulus
    }

    pub fn verify(&self, message: &[u8], signature: &[u8], backend: Backend) -> bool {
        self.verify_inner(message, signature, false, backend)
    }

    /// Hash the exact authorized message locally. A caller-supplied digest does
    /// not authorize a separately decoded command unless their binding is checked.
    pub fn verify_digest(&self, digest: &[u8; 32], signature: &[u8], backend: Backend) -> bool {
        self.verify_inner(digest, signature, true, backend)
    }

    fn verify_inner(
        &self,
        message: &[u8],
        signature: &[u8],
        prehash: bool,
        backend: Backend,
    ) -> bool {
        if signature.len() != SIGNATURE_BYTES {
            return false;
        }
        // SAFETY: validated key and live borrowed regions; bounded C stack
        // scratch owns every write. No native pointers survive the call.
        unsafe {
            (match backend {
                Backend::Baseline => rsx_rsa_baseline_verify(
                    self.modulus.as_ptr(),
                    MODULUS_BYTES,
                    message.as_ptr(),
                    message.len(),
                    signature.as_ptr(),
                    signature.len(),
                    prehash as u32,
                ),
                Backend::Outer4 => rsx_rsa_outer4_verify(
                    self.modulus.as_ptr(),
                    MODULUS_BYTES,
                    message.as_ptr(),
                    message.len(),
                    signature.as_ptr(),
                    signature.len(),
                    prehash as u32,
                ),
            }) == 1
        }
    }
}

/// Immutable decoded modulus and Montgomery R²/inverse. This is an opaque
/// transient native representation, with no pointers and no serialization API.
#[repr(C, align(8))]
pub struct PreparedPublicKey {
    words: [u32; PREPARED_BYTES / 4],
}

impl PreparedPublicKey {
    pub fn new(key: &PublicKey) -> Result<Self, Error> {
        let mut out = Self {
            words: [0; PREPARED_BYTES / 4],
        };
        // SAFETY: the owned aligned output has the C-asserted exact layout.
        if unsafe {
            rsx_rsa_baseline_prepare(
                key.modulus.as_ptr(),
                MODULUS_BYTES,
                out.words.as_mut_ptr().cast(),
            )
        } == PREPARED_BYTES as i64
        {
            Ok(out)
        } else {
            Err(Error::Preparation)
        }
    }

    pub fn verify(&self, message: &[u8], signature: &[u8], backend: Backend) -> bool {
        self.verify_inner(message, signature, false, backend)
    }

    pub fn verify_digest(&self, digest: &[u8; 32], signature: &[u8], backend: Backend) -> bool {
        self.verify_inner(digest, signature, true, backend)
    }

    fn verify_inner(
        &self,
        message: &[u8],
        signature: &[u8],
        prehash: bool,
        backend: Backend,
    ) -> bool {
        if signature.len() != SIGNATURE_BYTES {
            return false;
        }
        // SAFETY: factory-created immutable context and valid borrowed inputs.
        unsafe {
            (match backend {
                Backend::Baseline => rsx_rsa_baseline_verify_prepared(
                    self.words.as_ptr().cast(),
                    PREPARED_BYTES,
                    message.as_ptr(),
                    message.len(),
                    signature.as_ptr(),
                    signature.len(),
                    prehash as u32,
                ),
                Backend::Outer4 => rsx_rsa_outer4_verify_prepared(
                    self.words.as_ptr().cast(),
                    PREPARED_BYTES,
                    message.as_ptr(),
                    message.len(),
                    signature.as_ptr(),
                    signature.len(),
                    prehash as u32,
                ),
            }) == 1
        }
    }
}

const _: () = assert!(core::mem::size_of::<PreparedPublicKey>() == PREPARED_BYTES);
