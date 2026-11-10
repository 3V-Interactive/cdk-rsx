//! Fresh independent DHKEM/HPKE establishments with selected SIMD128 X25519.
//!
//! All keys arrive as raw bytes or per-record RFC DeriveKeyPair IKM. Public-key
//! derivations, DH, exact-byte KEM transcripts and key schedules execute in this
//! call. There is no retained recipient/ephemeral key or earlier-call cache.
//! Caller-owned storage keeps allocation and scratch lifetime explicit.

use super::*;
use cdk_rsx_crypto_curves::x25519::{self as x, simd128 as dh};

pub use x::BatchScratch as PublicScratch;
pub use x::simd128::Scratch as AgreementScratch;

/// Selected global-inversion workspace needs one row per four records.
pub const fn agreement_scratch_len(records: usize) -> usize {
    dh::scratch_len(records, dh::Inversion::Global)
}

/// Borrowed workspace for exactly N independent records. Public derivation
/// needs N `PublicScratch` rows and selected global DH needs ceil(N/4)
/// `AgreementScratch` rows. This object allocates nothing and retains no key.
/// Owned raw-DH bytes are erased after each call and when this borrow drops;
/// curve operations clear their secret-derived workspace before returning.
pub struct Workspace<'a> {
    public: &'a mut [[u8; 32]],
    shared: &'a mut [[u8; 32]],
    valid: &'a mut [bool],
    public_scratch: &'a mut [PublicScratch],
    agreement_scratch: &'a mut [AgreementScratch],
}

impl<'a> Workspace<'a> {
    /// All public/shared/valid/public-scratch lengths must match; agreement
    /// scratch must have `agreement_scratch_len(N)` rows. A bounds
    /// error leaves every supplied buffer untouched.
    pub fn new(
        public: &'a mut [[u8; 32]],
        shared: &'a mut [[u8; 32]],
        valid: &'a mut [bool],
        public_scratch: &'a mut [PublicScratch],
        agreement_scratch: &'a mut [AgreementScratch],
    ) -> Result<Self, Error> {
        let n = public.len();
        check(n, &[shared.len(), valid.len(), public_scratch.len()])?;
        if agreement_scratch.len() != agreement_scratch_len(n) {
            return Err(Error::Bounds);
        }
        Ok(Self {
            public,
            shared,
            valid,
            public_scratch,
            agreement_scratch,
        })
    }

    fn agree(&mut self, private: &[[u8; 32]], peers: &[[u8; 32]]) -> Result<(), Error> {
        dh::agree_independent(
            private,
            peers,
            self.shared,
            self.valid,
            self.agreement_scratch,
            dh::Inversion::Global,
        )
        .map_err(|_| Error::Bounds)
    }

    fn derive_public(&mut self, private: &[[u8; 32]]) -> Result<(), Error> {
        x::public_keys_from_bytes_batch_experimental(private, self.public, self.public_scratch)
            .map_err(|_| Error::Bounds)
    }
}

impl Drop for Workspace<'_> {
    fn drop(&mut self) {
        erase(self.shared);
    }
}

fn erase(bytes: &mut [[u8; 32]]) {
    for entry in bytes {
        entry.zeroize();
    }
}

fn check(n: usize, lengths: &[usize]) -> Result<(), Error> {
    if lengths.iter().any(|&len| len != n) {
        Err(Error::Bounds)
    } else {
        Ok(())
    }
}

struct Ephemeral<'a>(&'a mut [[u8; 32]]);
impl Drop for Ephemeral<'_> {
    fn drop(&mut self) {
        erase(self.0);
    }
}

fn encap(
    recipients: &[[u8; 32]],
    ikms: &[[u8; 32]],
    encapsulated: &mut [[u8; 32]],
    ephemeral: &mut [[u8; 32]],
    workspace: &mut Workspace<'_>,
    mut consume: impl FnMut(usize, Result<SharedSecret, Error>),
) -> Result<(), Error> {
    check(
        recipients.len(),
        &[
            ikms.len(),
            encapsulated.len(),
            ephemeral.len(),
            workspace.public.len(),
        ],
    )?;
    let ephemeral = Ephemeral(ephemeral);
    let result = (|| {
        for (ikm, private) in ikms.iter().zip(ephemeral.0.iter_mut()) {
            private.copy_from_slice(derive_secret_bytes(ikm)?.as_ref());
        }
        workspace.derive_public(ephemeral.0)?;
        workspace.agree(ephemeral.0, recipients)?;
        encapsulated.copy_from_slice(workspace.public);
        for i in 0..recipients.len() {
            let shared = if workspace.valid[i] {
                extract_dh(&workspace.shared[i], &encapsulated[i], &recipients[i])
            } else {
                Err(Error::NonContributory)
            };
            consume(i, shared);
        }
        Ok(())
    })();
    erase(workspace.shared);
    result
}

fn decap(
    private: &[[u8; 32]],
    encapsulated: &[[u8; 32]],
    workspace: &mut Workspace<'_>,
    mut consume: impl FnMut(usize, Result<SharedSecret, Error>),
) -> Result<(), Error> {
    check(private.len(), &[encapsulated.len(), workspace.public.len()])?;
    let result = (|| {
        // Matching local public bytes are derived here, never trusted input.
        workspace.derive_public(private)?;
        workspace.agree(private, encapsulated)?;
        for i in 0..private.len() {
            let shared = if workspace.valid[i] {
                extract_dh(&workspace.shared[i], &encapsulated[i], &workspace.public[i])
            } else {
                Err(Error::NonContributory)
            };
            consume(i, shared);
        }
        Ok(())
    })();
    erase(workspace.shared);
    result
}

/// Complete independent RFC DHKEM encap. Each IKM must be fresh uniform secret
/// entropy. Reusing an IKM repeats that record's ephemeral key. Ephemeral
/// scratch is erased on return; bounds errors leave caller buffers untouched.
/// Item errors do not stop neighbors, and still return the derived enc bytes.
pub fn encap_with_ikm_batch(
    recipients: &[[u8; 32]],
    ikms: &[[u8; 32]],
    encapsulated: &mut [[u8; 32]],
    output: &mut [Result<SharedSecret, Error>],
    ephemeral: &mut [[u8; 32]],
    workspace: &mut Workspace<'_>,
) -> Result<(), Error> {
    check(recipients.len(), &[output.len()])?;
    encap(
        recipients,
        ikms,
        encapsulated,
        ephemeral,
        workspace,
        |i, result| output[i] = result,
    )
}

/// Fresh independent DHKEM decap. Every matched recipient public derivation is
/// included. Original encapsulation encodings enter each exact KEM transcript.
pub fn decap_batch(
    private: &[[u8; 32]],
    encapsulated: &[[u8; 32]],
    output: &mut [Result<SharedSecret, Error>],
    workspace: &mut Workspace<'_>,
) -> Result<(), Error> {
    check(private.len(), &[output.len()])?;
    decap(private, encapsulated, workspace, |i, result| {
        output[i] = result
    })
}

/// Fresh independent Base sender contexts. Public info preparation is performed
/// once inside this call; every context owns its own sequence starting at zero.
pub fn setup_senders_with_ikm_batch(
    recipients: &[[u8; 32]],
    ikms: &[[u8; 32]],
    info: &[u8],
    encapsulated: &mut [[u8; 32]],
    output: &mut [Result<Sender, Error>],
    ephemeral: &mut [[u8; 32]],
    workspace: &mut Workspace<'_>,
) -> Result<(), Error> {
    check(
        recipients.len(),
        &[
            ikms.len(),
            encapsulated.len(),
            output.len(),
            ephemeral.len(),
            workspace.public.len(),
        ],
    )?;
    let info = PreparedBaseInfo::new(info)?;
    encap(
        recipients,
        ikms,
        encapsulated,
        ephemeral,
        workspace,
        |i, result| {
            output[i] = result.and_then(|shared| Context::from_shared(shared, &info).map(Sender));
        },
    )
}

/// Fresh independent Base receiver contexts. Raw local secrets are imported in
/// this call and their matched public keys are derived here. Info preparation
/// is included. Noncontributory records do not skip or invalidate neighbors.
pub fn setup_receivers_batch(
    private: &[[u8; 32]],
    encapsulated: &[[u8; 32]],
    info: &[u8],
    output: &mut [Result<Receiver, Error>],
    workspace: &mut Workspace<'_>,
) -> Result<(), Error> {
    check(
        private.len(),
        &[encapsulated.len(), output.len(), workspace.public.len()],
    )?;
    let info = PreparedBaseInfo::new(info)?;
    decap(private, encapsulated, workspace, |i, result| {
        output[i] = result.and_then(|shared| Context::from_shared(shared, &info).map(Receiver));
    })
}

#[cfg(test)]
mod tests;
