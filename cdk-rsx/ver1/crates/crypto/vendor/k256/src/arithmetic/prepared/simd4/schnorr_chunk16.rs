// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Bounded dense scheduling of sixteen independent public Schnorr equations.
use super::{
    generator_wide, AffinePoint, Digits, PackedNativeVerificationBatchWorkspace,
    PublicSchnorrSimdEquation, PublicSimdAffine,
};
use elliptic_curve::group::prime::PrimeCurveAffine;

#[path = "schnorr_chunk16/transposed.rs"]
mod transposed;
use transposed::{LanePlan, Rows};

// Canonical X plus Y parity uniquely identifies a finite typed secp256k1
// point, including arbitrary odd/lazily negated public points. Wasm reads the
// already normalized radix26 X directly; the native model uses canonical bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
struct PublicKeyId {
    #[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
    x: [u32; 10],
    #[cfg(not(all(target_arch = "wasm64", not(debug_assertions))))]
    x: [u8; 32],
    odd: bool,
}

impl PublicKeyId {
    const ZERO: Self = Self {
        #[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
        x: [0; 10],
        #[cfg(not(all(target_arch = "wasm64", not(debug_assertions))))]
        x: [0; 32],
        odd: false,
    };

    fn new(point: &AffinePoint) -> Self {
        Self {
            #[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
            x: point.x.public_verification_limbs26(),
            #[cfg(not(all(target_arch = "wasm64", not(debug_assertions))))]
            x: point.x.to_bytes().into(),
            odd: bool::from(point.y.is_odd()),
        }
    }

    // The fingerprint only chooses a probe slot; the complete ID decides
    // equality, so even deliberate collisions cannot merge distinct keys.
    fn slot(&self) -> usize {
        #[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
        let (first, last) = (self.x[0], self.x[9]);
        #[cfg(not(all(target_arch = "wasm64", not(debug_assertions))))]
        let (first, last) = (
            u32::from_le_bytes(self.x[..4].try_into().unwrap()),
            u32::from_le_bytes(self.x[28..].try_into().unwrap()),
        );
        (first ^ last.rotate_left(11) ^ self.odd as u32) as usize & 31
    }
}

// Only fresh factory or immutable G-table entries enter here. Public P is
// normalized once below; every other Q coordinate comes from a field product
// and existing factory normalization. Thus all coordinates have magnitude one,
// even when an endomorphism X retains a noncanonical representative. The SIMD
// field accepts that representation directly. Generic affine imports and final
// R comparison keep the established fully normalizing converter.
#[inline(always)]
fn unit_table_affine(point: &AffinePoint) -> PublicSimdAffine {
    #[cfg(all(target_arch = "wasm64", not(debug_assertions)))]
    {
        use super::super::F1;
        PublicSimdAffine {
            x: F1(point.x.public_verification_limbs26()),
            y: F1(point.y.public_verification_limbs26()),
            infinity: false,
        }
    }
    #[cfg(not(all(target_arch = "wasm64", not(debug_assertions))))]
    {
        PublicSimdAffine::from_affine(point)
    }
}

/// Caller-owned scratch for up to sixteen independent equations. Every chunk
/// rebuilds one Q table per distinct admitted public point, plus every row's
/// digits and accumulator. No table, key, point or successful result from a
/// previous chunk/call is reused.
pub struct PublicSchnorrChunkWorkspace {
    tables: PackedNativeVerificationBatchWorkspace<16>,
    digits: [Digits; 16],
    rows: Rows,
}

impl Default for PublicSchnorrChunkWorkspace {
    fn default() -> Self {
        Self {
            tables: Default::default(),
            digits: [Digits::ZERO; 16],
            rows: Rows::identity(),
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
        self.verify_fresh_tables::<true>(equations, output)
    }

    /// Scientific control rebuilding a separate Q table for every equation.
    /// Validation, independent digits, scheduling and final comparisons match
    /// `verify_fresh_g12`; no table or successful verdict is retained.
    pub fn verify_fresh_g12_reference(
        &mut self,
        equations: &[PublicSchnorrSimdEquation],
        output: &mut [bool],
    ) -> bool {
        self.verify_fresh_tables::<false>(equations, output)
    }

    fn verify_fresh_tables<const INTERN: bool>(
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
        self.rows = Rows::identity();
        let mut table_indices = [0u8; 16];
        let mut keys = [PublicKeyId::ZERO; 16];
        let mut slots = [0u8; 32];
        let mut unique = 0;
        for (index, equation) in equations.iter().enumerate() {
            let public = if bool::from(equation.public.is_identity()) {
                AffinePoint::GENERATOR
            } else {
                equation.public
            };
            // Preserve arbitrary typed affine inputs, including lazy negation;
            // only this once-per-record boundary feeds the private unit table.
            let public = AffinePoint::new(public.x.normalize(), public.y.normalize());
            let append = if INTERN {
                let key = PublicKeyId::new(&public);
                let mut slot = key.slot();
                loop {
                    if slots[slot] == 0 {
                        keys[unique] = key;
                        slots[slot] = (unique + 1) as u8;
                        table_indices[index] = unique as u8;
                        unique += 1;
                        break true;
                    }
                    let existing = usize::from(slots[slot] - 1);
                    if keys[existing] == key {
                        table_indices[index] = existing as u8;
                        break false;
                    }
                    slot = (slot + 1) & 31;
                }
            } else {
                true
            };
            if append {
                let key = crate::PublicKey::from_affine(public).unwrap();
                assert!(
                    self.tables.push_public_key(&key),
                    "prechecked bounded chunk"
                );
            }
            self.digits[index] = Digits::new(equation);
        }
        self.tables.finish();
        for bit in (0..129).rev() {
            // Complete every row's doubling before queueing this bit's adds.
            self.rows.double(len);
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
                        let table = if INTERN {
                            usize::from(table_indices[index])
                        } else {
                            index
                        };
                        &self.tables.table(table).unwrap().points[8 * (term - 2) + odd]
                    };
                    indices[count] = index;
                    points[count] = unit_table_affine(point);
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
            let nonces = core::array::from_fn(|lane| {
                if lane < count {
                    PublicSimdAffine::from_affine(&equations[start + lane].nonce)
                } else {
                    PublicSimdAffine::IDENTITY
                }
            });
            let matched = self.rows.block(start / 4).matches_nonces(&nonces);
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
        let plan = LanePlan::new(indices, count);
        let refs = core::array::from_fn(|lane| {
            if lane < count {
                &points[lane]
            } else {
                &PublicSimdAffine::IDENTITY
            }
        });
        let result = self.rows.gather(&plan).add_affine_refs(refs, negative);
        self.rows.scatter(&plan, &result);
    }
}

#[cfg(test)]
#[path = "schnorr_chunk16/intern_tests.rs"]
mod intern_tests;
