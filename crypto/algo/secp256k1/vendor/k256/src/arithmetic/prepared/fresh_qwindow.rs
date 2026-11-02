// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Fresh public Q-window candidates. G remains the existing frozen width eight.
//! All branches, recoding, table indices and inversions concern public data.
use super::super::projective::ENDOMORPHISM_BETA;
use super::super::public_jacobian::PublicJacobian;
use super::window8::{generator_point, recode_component};
use super::{decompose_scalar, AffinePoint, FieldElement, ProjectivePoint, Scalar};
use elliptic_curve::scalar::IsHigh;
#[path = "fresh_qwindow_recode.rs"]
mod recode;

/// Exact recoder schedule, not a field-operation or IC instruction estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QWindowOperationCounts {
    /// Loop columns, including identity fast paths before the first digit.
    pub scheduled_doublings: usize,
    /// Nonzero digits in the two fixed-width-eight generator streams.
    pub generator_additions: usize,
    /// Nonzero digits in the two selected-width public-key streams.
    pub public_key_additions: usize,
}

/// Opaque public table. Only the checked fresh factory constructs its points.
/// WIDTH=3/4/5/6 corresponds to ODD=2/4/8/16, plus equally many beta images.
pub struct FreshQWindowTable<const WIDTH: usize, const ODD: usize> {
    ordinary: [AffinePoint; ODD],
    beta: [AffinePoint; ODD],
}

// Write a signed wNAF directly into its final zeroed row. This is the existing
// public recoding algorithm generalized only by a compile-time window width.
pub(super) fn signed_recode<const W: usize>(component: Scalar, output: &mut [i8; 129]) {
    let negative = bool::from(component.is_high());
    let small = if negative { -component } else { component };
    let bytes = small.to_bytes();
    debug_assert!(bytes[..16].iter().all(|&byte| byte == 0));
    let lo = u64::from_be_bytes(bytes[24..32].try_into().unwrap());
    let hi = u64::from_be_bytes(bytes[16..24].try_into().unwrap());
    recode::recode::<W>(lo, hi, negative, output);
}

fn digits<const W: usize>(k: &Scalar, l: &Scalar) -> [[i8; 129]; 4] {
    let mut digits = [[0i8; 129]; 4];
    let (a, b) = decompose_scalar(k);
    for (row, component) in [a, b].into_iter().enumerate() {
        let negative = bool::from(component.is_high());
        let small = if negative { -component } else { component };
        let bytes = small.to_bytes();
        debug_assert!(bytes[..16].iter().all(|&byte| byte == 0));
        let lo = u64::from_be_bytes(bytes[24..32].try_into().unwrap());
        let hi = u64::from_be_bytes(bytes[16..24].try_into().unwrap());
        recode_component(lo, hi, negative, &mut digits[row]);
    }
    let (a, b) = decompose_scalar(l);
    signed_recode::<W>(a, &mut digits[2]);
    signed_recode::<W>(b, &mut digits[3]);
    digits
}

impl<const W: usize, const O: usize> FreshQWindowTable<W, O> {
    // Narrow read-only composition hook for a separately measured G-window lane.
    #[inline]
    pub(super) fn point(&self, endomorphism: bool, odd: usize) -> &AffinePoint {
        if endomorphism {
            &self.beta[odd]
        } else {
            &self.ordinary[odd]
        }
    }

    /// Existing public Jacobian formulas and fixed G8; only Q width varies.
    /// Never call this variable-time method with secret scalars.
    pub fn lincomb_generator_x_matches_vartime(&self, k: &Scalar, l: &Scalar, r: &Scalar) -> bool {
        let digits = digits::<W>(k, l);
        let mut acc = PublicJacobian::IDENTITY;
        for bit in (0..129).rev() {
            acc = acc.double();
            for term in 0..4 {
                let digit = digits[term][bit];
                if digit == 0 {
                    continue;
                }
                let odd = (digit.unsigned_abs() as usize - 1) / 2;
                let point = if term < 2 {
                    generator_point(term * 64 + odd)
                } else {
                    self.point(term == 3, odd)
                };
                acc = acc.add_affine(point, digit < 0);
            }
        }
        acc.x_matches_scalar(r)
    }

    /// Recode the same public equation for deterministic operation accounting.
    /// A scheduled doubling may be an identity fast path; these are digit/add
    /// counts, never timing or metering claims. Does not verify a signature.
    pub fn operation_counts(&self, k: &Scalar, l: &Scalar) -> QWindowOperationCounts {
        let digits = digits::<W>(k, l);
        QWindowOperationCounts {
            scheduled_doublings: 129,
            generator_additions: digits[..2].iter().flatten().filter(|&&d| d != 0).count(),
            public_key_additions: digits[2..].iter().flatten().filter(|&&d| d != 0).count(),
        }
    }
}

enum Row<const W: usize, const O: usize, const T: usize> {
    Empty,
    Building {
        q: AffinePoint,
        projective: [ProjectivePoint; T],
    },
    Ready(FreshQWindowTable<W, O>),
}

/// Fresh phase-overlapping Q tables with one field inverse for T*N nontrivial
/// points. The invariant O=2^(W-2), T=O-1 is checked at monomorphization.
/// No raw point importer or previous-call cache is exposed.
pub struct FreshQWindowBatchWorkspace<
    const N: usize,
    const W: usize,
    const O: usize,
    const T: usize,
> {
    rows: [Row<W, O, T>; N],
    prefixes: [[FieldElement; T]; N],
    product: FieldElement,
    len: usize,
    ready: bool,
}

impl<const N: usize, const W: usize, const O: usize, const T: usize>
    FreshQWindowBatchWorkspace<N, W, O, T>
{
    const VALID: () = assert!(W >= 3 && W <= 6 && O == 1 << (W - 2) && T + 1 == O);

    /// Exact target-dependent row and prefix storage, excluding raw requests.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }
    /// Ordinary odd points per key; beta images use the same count.
    pub const fn odd_points_per_key(&self) -> usize {
        O
    }
    /// Points requiring normalization; the validated input Q is already affine.
    pub const fn nontrivial_points_per_key(&self) -> usize {
        T
    }

    /// Invalidate prior tables. Every new live row is rebuilt from its key.
    pub fn begin(&mut self) {
        self.product = FieldElement::ONE;
        self.len = 0;
        self.ready = false;
    }

    /// Append a newly validated nonidentity key; false means full or finished.
    pub fn push_public_key(&mut self, key: &crate::PublicKey) -> bool {
        if self.ready || self.len == N {
            return false;
        }
        let q = *key.as_affine();
        let mut current = ProjectivePoint::from(q);
        let double = current.double();
        let mut projective = [ProjectivePoint::IDENTITY; T];
        for (odd, point) in projective.iter_mut().enumerate() {
            current += double;
            *point = current;
            self.prefixes[self.len][odd] = self.product;
            self.product = self.product * current.z;
        }
        self.rows[self.len] = Row::Building { q, projective };
        self.len += 1;
        true
    }

    /// Exactly one existing coordinate-field inverse for any nonempty cohort.
    /// All odd multiples <=31 of a valid nonidentity prime-order key are finite.
    pub fn finish(&mut self) {
        if self.ready {
            return;
        }
        if self.len != 0 {
            let mut inverse = self.product.invert().unwrap();
            for index in (0..self.len).rev() {
                let table = {
                    let Row::Building { q, projective } = &self.rows[index] else {
                        unreachable!("fresh row");
                    };
                    let mut ordinary = [AffinePoint::IDENTITY; O];
                    let mut beta = [AffinePoint::IDENTITY; O];
                    ordinary[0] = *q;
                    beta[0] = AffinePoint::new(q.x * ENDOMORPHISM_BETA, q.y);
                    for odd in (0..T).rev() {
                        let point = projective[odd];
                        let z_inverse = inverse * self.prefixes[index][odd];
                        inverse = inverse * point.z;
                        let affine = point.to_affine_internal(z_inverse);
                        ordinary[odd + 1] = affine;
                        beta[odd + 1] = AffinePoint::new(affine.x * ENDOMORPHISM_BETA, affine.y);
                    }
                    FreshQWindowTable { ordinary, beta }
                };
                self.rows[index] = Row::Ready(table);
            }
        }
        self.ready = true;
    }

    /// Borrow only a completed table from the current preparation run.
    pub fn table(&self, index: usize) -> Option<&FreshQWindowTable<W, O>> {
        if !self.ready || index >= self.len {
            return None;
        }
        match &self.rows[index] {
            Row::Ready(table) => Some(table),
            _ => None,
        }
    }
}

impl<const N: usize, const W: usize, const O: usize, const T: usize> Default
    for FreshQWindowBatchWorkspace<N, W, O, T>
{
    fn default() -> Self {
        let () = Self::VALID;
        Self {
            rows: core::array::from_fn(|_| Row::Empty),
            prefixes: [[FieldElement::ONE; T]; N],
            product: FieldElement::ONE,
            len: 0,
            ready: false,
        }
    }
}

#[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
const _: () = {
    assert!(core::mem::size_of::<FreshQWindowBatchWorkspace<100, 3, 2, 1>>() == 38056);
    assert!(core::mem::size_of::<FreshQWindowBatchWorkspace<100, 4, 4, 3>>() == 79656);
    assert!(core::mem::size_of::<FreshQWindowBatchWorkspace<100, 5, 8, 7>>() == 162856);
    assert!(core::mem::size_of::<FreshQWindowBatchWorkspace<100, 6, 16, 15>>() == 329256);
};
