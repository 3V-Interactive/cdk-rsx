// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Public G-only window experiment. Q remains the factory's native width-five
//! table and all point formulas are the existing public Jacobian formulas.
use super::super::public_jacobian::PublicJacobian;
use super::pipeline::signed_wnaf_into;
use super::{decompose_scalar, AffinePoint, FieldElement, NativeVerificationTable, Scalar};
use elliptic_curve::scalar::IsHigh;

#[path = "generator_wide_recode.rs"]
mod recode;
#[cfg(not(feature = "generator-window14"))]
#[path = "generator_wide_table.rs"]
mod table;
#[cfg(feature = "generator-window14")]
#[path = "generator_wide_table14.rs"]
mod table;

impl NativeVerificationTable {
    /// Independently checked public ECDSA equation, with a wider static G-only
    /// table and the existing Q table. Never pass secret multiplication inputs.
    pub fn lincomb_generator_x_matches_jacobian_generator_wide_vartime<const W: usize>(
        &self,
        k: &Scalar,
        l: &Scalar,
        r: &Scalar,
    ) -> bool {
        const {
            assert!(matches!(W, 8 | 10 | 12 | 14));
            assert!(
                W <= 12 || cfg!(feature = "generator-window14"),
                "G14 requires generator-window14"
            );
        }
        let mut g = [[0i16; 129]; 2];
        let (a, b) = decompose_scalar(k);
        for (row, component) in [a, b].into_iter().enumerate() {
            let negative = bool::from(component.is_high());
            let small = if negative { -component } else { component };
            let bytes = small.to_bytes();
            debug_assert!(bytes[..16].iter().all(|&byte| byte == 0));
            let lo = u64::from_be_bytes(bytes[24..].try_into().unwrap());
            let hi = u64::from_be_bytes(bytes[16..24].try_into().unwrap());
            recode::recode::<W>(lo, hi, negative, &mut g[row]);
        }
        let mut q = [[0i8; 129]; 2];
        let (a, b) = decompose_scalar(l);
        signed_wnaf_into(a, &mut q[0]);
        signed_wnaf_into(b, &mut q[1]);
        let mut acc = PublicJacobian::IDENTITY;
        for bit in (0..129).rev() {
            acc = acc.double();
            for term in 0..2 {
                let digit = g[term][bit];
                if digit != 0 {
                    let odd = (digit.unsigned_abs() as usize - 1) / 2;
                    // Prefixes serve every width. G/beta entries are adjacent
                    // so smaller windows touch one compact shared prefix.
                    acc = acc.add_affine(&table::GENERATOR.0[2 * odd + term], digit < 0);
                }
            }
            for term in 0..2 {
                let digit = q[term][bit];
                if digit != 0 {
                    let odd = (digit.unsigned_abs() as usize - 1) / 2;
                    acc = acc.add_affine(&self.points[8 * term + odd], digit < 0);
                }
            }
        }
        acc.x_matches_scalar(r)
    }

    /// Full shared table object's target-dependent bytes, including alignment
    /// padding. A smaller window accesses only its interleaved prefix.
    pub const fn generator_wide_storage_bytes() -> usize {
        core::mem::size_of::<table::AlignedTable>()
    }
}

// Module-private read-only view; every entry is the existing frozen public G12 prefix.
pub(super) fn public_generator_point(index: usize) -> &'static AffinePoint {
    &table::GENERATOR.0[index]
}
