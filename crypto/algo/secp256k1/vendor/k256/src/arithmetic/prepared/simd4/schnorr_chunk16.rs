// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Bounded dense scheduling of sixteen independent public Schnorr equations.
use super::super::PublicSimdPoint;
use super::{
    AffinePoint, Digits, PackedNativeVerificationBatchWorkspace, PublicSchnorrSimdEquation,
    PublicSimdAffine, PublicSimdPoint4, generator_wide,
};
use elliptic_curve::group::prime::PrimeCurveAffine;

/// Caller-owned scratch for up to sixteen independent equations. Every chunk
/// rebuilds all admitted Q tables, digits and accumulator rows. No table, key,
/// point or successful result from a previous chunk/call is reused.
pub struct PublicSchnorrChunkWorkspace {
    tables: PackedNativeVerificationBatchWorkspace<16>,
    digits: [Digits; 16],
    rows: [PublicSimdPoint; 16],
}

impl Default for PublicSchnorrChunkWorkspace {
    fn default() -> Self {
        Self {
            tables: Default::default(),
            digits: [Digits::ZERO; 16],
            rows: [PublicSimdPoint::IDENTITY; 16],
        }
    }
}

impl PublicSchnorrChunkWorkspace {
    /// Exact target-dependent owned scratch, excluding borrowed equations and
    /// results and transient SIMD frames. Count construction/drop in fresh calls.
    pub const fn storage_bytes(&self) -> usize {
        core::mem::size_of::<Self>()
    }

    /// Verify each equation independently, sharing one fresh Q normalization
    /// inverse within the bounded chunk. Full XY-R matches decide each result;
    /// no aggregate coefficients or probabilistic acceptance are constructed.
    /// Capacity/output failures leave outputs untouched; output suffixes remain
    /// untouched. Only already admitted public verification data may enter.
    pub fn verify_fresh_g12(
        &mut self,
        equations: &[PublicSchnorrSimdEquation],
        output: &mut [bool],
    ) -> bool {
        let len = equations.len();
        if len > 16 || output.len() < len {
            return false;
        }
        if len == 0 {
            return true;
        }
        self.tables.begin();
        for (index, equation) in equations.iter().enumerate() {
            let public = if bool::from(equation.public.is_identity()) {
                AffinePoint::GENERATOR
            } else {
                equation.public
            };
            let key = crate::PublicKey::from_affine(public).unwrap();
            assert!(
                self.tables.push_public_key(&key),
                "prechecked bounded chunk"
            );
            self.digits[index] = Digits::new(equation);
            self.rows[index] = PublicSimdPoint::IDENTITY;
        }
        self.tables.finish();
        for bit in (0..129).rev() {
            // Complete every row's doubling before queueing this bit's adds.
            for start in (0..len).step_by(4) {
                let count = (len - start).min(4);
                let indices = core::array::from_fn(|lane| start + lane);
                let mask = ((1u16 << count) - 1) as u8;
                let doubled = PublicSimdPoint4::gather_masked(&self.rows, &indices, mask).double();
                doubled.scatter_masked(&mut self.rows, &indices, mask);
            }
            let mut indices = [0; 4];
            let mut points = [PublicSimdAffine::IDENTITY; 4];
            let mut negative = 0;
            let mut count = 0;
            let mut pending = 0u16;
            for term in 0..4 {
                for index in 0..len {
                    let digit = self.digits[index].get(term, bit);
                    if digit == 0 {
                        continue;
                    }
                    let marker = 1u16 << index;
                    // A record's earlier term must commit before its next
                    // term can gather that accumulator. Every vector therefore
                    // contains distinct destination IDs, even across G/Q kinds.
                    if pending & marker != 0 {
                        self.flush(&indices, &points, negative, count);
                        count = 0;
                        pending = 0;
                        negative = 0;
                    }
                    let odd = (usize::from(digit.unsigned_abs()) - 1) / 2;
                    let point = if term < 2 {
                        generator_wide::public_generator_point(2 * odd + term)
                    } else {
                        &self.tables.table(index).unwrap().points[8 * (term - 2) + odd]
                    };
                    indices[count] = index;
                    points[count] = PublicSimdAffine::from_affine(point);
                    negative |= u8::from(digit < 0) << count;
                    pending |= marker;
                    count += 1;
                    if count == 4 {
                        self.flush(&indices, &points, negative, count);
                        count = 0;
                        pending = 0;
                        negative = 0;
                    }
                }
            }
            // No pending update crosses the next bit's doubling barrier.
            if count != 0 {
                self.flush(&indices, &points, negative, count);
            }
        }
        for start in (0..len).step_by(4) {
            let count = (len - start).min(4);
            let indices = core::array::from_fn(|lane| start + lane);
            let mask = ((1u16 << count) - 1) as u8;
            let nonces = core::array::from_fn(|lane| {
                if lane < count {
                    PublicSimdAffine::from_affine(&equations[start + lane].nonce)
                } else {
                    PublicSimdAffine::IDENTITY
                }
            });
            let matched =
                PublicSimdPoint4::gather_masked(&self.rows, &indices, mask).matches_nonces(&nonces);
            for lane in 0..count {
                output[start + lane] = matched & (1 << lane) != 0
                    && !bool::from(equations[start + lane].public.is_identity());
            }
        }
        true
    }

    #[inline(always)]
    fn flush(
        &mut self,
        indices: &[usize; 4],
        points: &[PublicSimdAffine; 4],
        negative: u8,
        count: usize,
    ) {
        let mask = ((1u16 << count) - 1) as u8;
        let refs = core::array::from_fn(|lane| {
            if lane < count {
                &points[lane]
            } else {
                &PublicSimdAffine::IDENTITY
            }
        });
        let result = PublicSimdPoint4::gather_masked(&self.rows, indices, mask)
            .add_affine_refs(refs, negative);
        result.scatter_masked(&mut self.rows, indices, mask);
    }
}
