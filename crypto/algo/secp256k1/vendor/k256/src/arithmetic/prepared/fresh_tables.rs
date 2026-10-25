// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Caller-owned preparation scratch for fresh public keys in one verification call.
//! All points and field inversions here concern public verification data only.
use super::super::projective::ENDOMORPHISM_BETA;
use super::{AffinePoint, FieldElement, NativeVerificationTable, ProjectivePoint, odd_multiples};

/// Bounded fresh-key factory. It shares one coordinate-field inversion across
/// every odd-multiple table admitted since `begin`. No key lookup/deduplication
/// occurs, even if two supplied keys happen to have the same encoding.
///
/// Q is already affine after public-key validation, so Q and beta*Q need no
/// inversion. The remaining seven odd multiples per key share one Montgomery
/// inversion. Native tables become readable only after all have been finished.
pub struct NativeVerificationBatchWorkspace<const N: usize> {
    projective: [[ProjectivePoint; 7]; N],
    prefixes: [[FieldElement; 7]; N],
    tables: [NativeVerificationTable; N],
    product: FieldElement,
    len: usize,
    ready: bool,
}

impl<const N: usize> Default for NativeVerificationBatchWorkspace<N> {
    fn default() -> Self {
        Self {
            projective: [[ProjectivePoint::IDENTITY; 7]; N],
            prefixes: [[FieldElement::ONE; 7]; N],
            tables: [const {
                NativeVerificationTable {
                    points: [AffinePoint::IDENTITY; 16],
                }
            }; N],
            product: FieldElement::ONE,
            len: 0,
            ready: false,
        }
    }
}

impl<const N: usize> NativeVerificationBatchWorkspace<N> {
    /// Target-dependent caller-owned scratch, including the newly built tables.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }

    /// Invalidate every prior table. Every subsequent live input/slot is rebuilt;
    /// retained public bytes do not grant a cache hit or skip validation.
    pub fn begin(&mut self) {
        self.len = 0;
        self.ready = false;
        self.product = FieldElement::ONE;
    }

    /// Append one already validated nonidentity public key. Return false when
    /// full or finished; the caller must begin a new factory run before reuse.
    pub fn push_public_key(&mut self, key: &crate::PublicKey) -> bool {
        if self.len == N || self.ready {
            return false;
        }
        let index = self.len;
        let q = *key.as_affine();
        self.tables[index].points[0] = q;
        self.tables[index].points[8] = AffinePoint::new(q.x * ENDOMORPHISM_BETA, q.y);
        let points = odd_multiples(&ProjectivePoint::from(q));
        for odd in 0..7 {
            let point = points[odd + 1];
            self.projective[index][odd] = point;
            self.prefixes[index][odd] = self.product;
            self.product = self.product * point.z;
        }
        self.len += 1;
        true
    }

    /// Finish all admitted tables using exactly one field inverse for any
    /// nonempty cohort. Finite odd multiples <16 of a validated secp256k1 key
    /// cannot be identity because the curve has prime order and cofactor one.
    /// Empty input succeeds without an inversion. This is not scalar batching.
    pub fn finish(&mut self) {
        if self.len != 0 {
            let mut inverse = self.product.invert().unwrap();
            for index in (0..self.len).rev() {
                for odd in (0..7).rev() {
                    let point = self.projective[index][odd];
                    let z_inverse = inverse * self.prefixes[index][odd];
                    inverse = inverse * point.z;
                    let affine = point.to_affine_internal(z_inverse);
                    self.tables[index].points[odd + 1] = affine;
                    self.tables[index].points[odd + 9] =
                        AffinePoint::new(affine.x * ENDOMORPHISM_BETA, affine.y);
                }
            }
        }
        self.ready = true;
    }

    /// Borrow only a complete factory-created table from the current run.
    pub fn table(&self, index: usize) -> Option<&NativeVerificationTable> {
        if self.ready && index < self.len {
            Some(&self.tables[index])
        } else {
            None
        }
    }
}
