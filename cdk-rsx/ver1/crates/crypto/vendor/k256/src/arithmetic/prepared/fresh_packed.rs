// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Phase-overlapping caller-owned storage for fresh public-key tables.
//!
//! Preparation and normalization use the same established odd multiples,
//! coordinate-field Montgomery inversion and endomorphism as fresh_tables.
//! A row's projectives are dead once its native affine table is complete, so
//! the two representations share one safe enum slot. No unsafe union, raw
//! imported coordinates, key cache or signature/result reuse is introduced.
use super::super::projective::ENDOMORPHISM_BETA;
use super::{odd_multiples, AffinePoint, FieldElement, NativeVerificationTable, ProjectivePoint};

enum TableRow {
    Empty,
    Building {
        q: AffinePoint,
        projective: [ProjectivePoint; 7],
    },
    Ready(NativeVerificationTable),
}

/// Bounded fresh-key table factory with phase-overlapping row storage. Every
/// key is validated by the caller's PublicKey constructor and appended anew.
/// Only public verification inputs may use its variable-time operations.
/// This native process-local layout is neither a wire nor a persisted format.
pub struct PackedNativeVerificationBatchWorkspace<const N: usize> {
    rows: [TableRow; N],
    prefixes: [[FieldElement; 7]; N],
    product: FieldElement,
    len: usize,
    ready: bool,
}

#[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
const _: () = {
    assert!(core::mem::size_of::<TableRow>() == 1348);
    assert!(core::mem::size_of::<PackedNativeVerificationBatchWorkspace<100>>() == 162856);
};

impl<const N: usize> Default for PackedNativeVerificationBatchWorkspace<N> {
    fn default() -> Self {
        Self {
            rows: core::array::from_fn(|_| TableRow::Empty),
            prefixes: [[FieldElement::ONE; 7]; N],
            product: FieldElement::ONE,
            len: 0,
            ready: false,
        }
    }
}

impl<const N: usize> PackedNativeVerificationBatchWorkspace<N> {
    /// Target-dependent row/prefix scratch bytes, including finished tables.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }

    /// Invalidate all prior tables without clearing unused public payload.
    /// Each subsequent admitted row is rebuilt from a freshly validated key.
    pub fn begin(&mut self) {
        self.len = 0;
        self.ready = false;
        self.product = FieldElement::ONE;
    }

    /// Append one already validated nonidentity public key. Full or finished
    /// factories reject the append without changing the live run.
    pub fn push_public_key(&mut self, key: &crate::PublicKey) -> bool {
        if self.len == N || self.ready {
            return false;
        }
        let index = self.len;
        let q = *key.as_affine();
        let odd = odd_multiples(&ProjectivePoint::from(q));
        for (i, point) in odd[1..].iter().enumerate() {
            self.prefixes[index][i] = self.product;
            self.product = self.product * point.z;
        }
        self.rows[index] = TableRow::Building {
            q,
            projective: core::array::from_fn(|i| odd[i + 1]),
        };
        self.len += 1;
        true
    }

    /// Normalize all seven nontrivial odd multiples per admitted key using one
    /// public coordinate-field inverse. The original affine Q needs none.
    /// A row becomes native storage only after its projectives have been read;
    /// a local native row may incur a copy, which must be measured on wasm64.
    pub fn finish(&mut self) {
        if self.ready {
            return;
        }
        if self.len != 0 {
            let mut inverse = self.product.invert().unwrap();
            for index in (0..self.len).rev() {
                let table = {
                    let TableRow::Building { q, projective } = &self.rows[index] else {
                        unreachable!("every admitted row was rebuilt in this run");
                    };
                    let mut points = [AffinePoint::IDENTITY; 16];
                    points[0] = *q;
                    points[8] = AffinePoint::new(q.x * ENDOMORPHISM_BETA, q.y);
                    for odd in (0..7).rev() {
                        let point = projective[odd];
                        let z_inverse = inverse * self.prefixes[index][odd];
                        inverse = inverse * point.z;
                        let affine = point.to_affine_internal(z_inverse);
                        points[odd + 1] = affine;
                        points[odd + 9] = AffinePoint::new(affine.x * ENDOMORPHISM_BETA, affine.y);
                    }
                    NativeVerificationTable { points }
                };
                self.rows[index] = TableRow::Ready(table);
            }
        }
        self.ready = true;
    }

    /// Borrow only a complete table built in the current run.
    pub fn table(&self, index: usize) -> Option<&NativeVerificationTable> {
        if !self.ready || index >= self.len {
            return None;
        }
        match &self.rows[index] {
            TableRow::Ready(table) => Some(table),
            _ => None,
        }
    }
}
