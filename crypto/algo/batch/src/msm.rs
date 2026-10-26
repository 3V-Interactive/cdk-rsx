//! Variable-time public-input MSM controls. Never use these APIs with secret
//! scalars or secret points. No signed-key operation belongs to this prototype.
use k256::elliptic_curve::group::Group;
/// Public arithmetic types used in caller-owned term and bucket storage.
pub use k256::{AffinePoint, ProjectivePoint, PublicMsmPoint, Scalar};

pub const MAX_TERMS: usize = 1001;
/// One extra byte preserves the carry from recentering a full-width scalar.
pub const ENCODING_BYTES: usize = 33;
pub type EncodedScalar = [u8; ENCODING_BYTES];

#[derive(Clone, Copy)]
pub struct Term {
    pub point: AffinePoint,
    pub scalar: Scalar,
}
impl Term {
    pub const ZERO: Self = Self {
        point: AffinePoint::IDENTITY,
        scalar: Scalar::ZERO,
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Window(u8);
impl Window {
    pub fn new(bits: u8) -> Result<Self, Error> {
        if (2..=8).contains(&bits) {
            Ok(Self(bits))
        } else {
            Err(Error::Window)
        }
    }
    pub const fn bits(self) -> u8 {
        self.0
    }
    pub const fn buckets(self) -> usize {
        (1usize << self.0) - 1
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Algorithm {
    Pippenger(Window),
    SignedPippenger(Window),
    GlvPippenger(Window),
    JacobianPippenger(Window),
    JacobianGlvPippenger(Window),
    BinaryStraus,
}

impl Algorithm {
    pub const fn buckets(self) -> usize {
        match self {
            Self::Pippenger(w) => w.buckets(),
            Self::SignedPippenger(w)
            | Self::GlvPippenger(w)
            | Self::JacobianPippenger(w)
            | Self::JacobianGlvPippenger(w) => 1usize << (w.bits() - 1),
            Self::BinaryStraus => 0,
        }
    }

    pub const fn encodings(self, terms: usize) -> usize {
        match self {
            Self::GlvPippenger(_) | Self::JacobianGlvPippenger(_) => terms.saturating_mul(2),
            _ => terms,
        }
    }

    pub const fn uses_jacobian(self) -> bool {
        matches!(
            self,
            Self::JacobianPippenger(_) | Self::JacobianGlvPippenger(_)
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Capacity,
    Window,
    /// A bounded public scalar width must be at most 256 bits.
    ScalarBits,
    /// A scalar exceeds the caller's declared positive-integer bound.
    ScalarRange,
}

/// All temporary storage is supplied by the caller. Contents are public data.
pub struct Workspace<'a> {
    pub encodings: &'a mut [EncodedScalar],
    pub buckets: &'a mut [ProjectivePoint],
    pub jacobian_buckets: &'a mut [PublicMsmPoint],
}

impl Workspace<'_> {
    pub fn supports(&self, terms: usize, algorithm: Algorithm) -> bool {
        terms <= MAX_TERMS
            && self.encodings.len() >= algorithm.encodings(terms)
            && if algorithm.uses_jacobian() {
                self.jacobian_buckets.len() >= algorithm.buckets()
            } else {
                self.buckets.len() >= algorithm.buckets()
            }
    }
}

pub(super) fn digit(bytes: &EncodedScalar, offset: usize, width: usize) -> usize {
    let byte = offset / 8;
    let mut value = usize::from(bytes[32 - byte]);
    if byte < 32 {
        value |= usize::from(bytes[31 - byte]) << 8;
    }
    (value >> (offset % 8)) & ((1 << width) - 1)
}

pub(super) fn recenter(bytes: &mut EncodedScalar, width: usize, bits: usize) {
    let mask = (1usize << width) - 1;
    let mut carry = 0;
    for group in 0..bits.div_ceil(width) {
        let offset = group * width;
        let value = digit(bytes, offset, width) + carry;
        carry = usize::from(value >= 1 << (width - 1));
        // Store each signed digit in width-bit two's complement. Unwritten
        // higher bits still contain the original scalar, so in-place recoding
        // cannot feed an earlier carry into a later raw window twice.
        let byte = offset / 8;
        let shift = offset % 8;
        let bits = (value & mask) << shift;
        let write_mask = mask << shift;
        bytes[32 - byte] = (usize::from(bytes[32 - byte]) & !write_mask | bits) as u8;
        if byte < 32 {
            bytes[31 - byte] =
                (usize::from(bytes[31 - byte]) & !(write_mask >> 8) | (bits >> 8)) as u8;
        }
    }
    debug_assert_eq!(carry, 0);
}

/// Computes sum(s_i * P_i). Branches and bucket addresses reveal public digits.
/// Inputs, encodings and buckets must never hold confidential scalar material.
pub fn weighted_msm_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    algorithm: Algorithm,
) -> Result<ProjectivePoint, Error> {
    Ok(match weighted_msm(terms, scratch, algorithm)? {
        Point::Complete(point) => point,
        Point::Jacobian(point) => point.to_projective(),
    })
}

/// Check the public MSM identity without converting a Jacobian result. Input
/// validation and exact arithmetic are identical to `weighted_msm_vartime`.
pub fn weighted_msm_is_identity_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    algorithm: Algorithm,
) -> Result<bool, Error> {
    Ok(match weighted_msm(terms, scratch, algorithm)? {
        Point::Complete(point) => bool::from(point.is_identity()),
        Point::Jacobian(point) => point.is_identity(),
    })
}

enum Point {
    Complete(ProjectivePoint),
    Jacobian(PublicMsmPoint),
}

fn weighted_msm(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    algorithm: Algorithm,
) -> Result<Point, Error> {
    if !scratch.supports(terms.len(), algorithm) {
        return Err(Error::Capacity);
    }
    for (i, term) in terms.iter().enumerate() {
        if let Algorithm::GlvPippenger(window) | Algorithm::JacobianGlvPippenger(window) = algorithm
        {
            for (j, (magnitude, negative)) in k256::public_msm_split_scalar(&term.scalar)
                .into_iter()
                .enumerate()
            {
                let bytes = &mut scratch.encodings[2 * i + j];
                bytes[0] = 0;
                bytes[1..].copy_from_slice(&magnitude.to_bytes());
                recenter(bytes, usize::from(window.bits()), 129);
                // These flags sit above the 129 public scalar bits read by this
                // backend, independent of its final centered carry.
                bytes[0] = u8::from(negative);
            }
        } else {
            let bytes = &mut scratch.encodings[i];
            bytes[0] = 0;
            bytes[1..].copy_from_slice(&term.scalar.to_bytes());
            if let Algorithm::SignedPippenger(window) | Algorithm::JacobianPippenger(window) =
                algorithm
            {
                recenter(bytes, usize::from(window.bits()), 257);
            }
        }
    }
    let encodings = &scratch.encodings[..algorithm.encodings(terms.len())];
    if let Algorithm::JacobianPippenger(window) | Algorithm::JacobianGlvPippenger(window) =
        algorithm
    {
        let glv = matches!(algorithm, Algorithm::JacobianGlvPippenger(_));
        return Ok(Point::Jacobian(jacobian_msm(
            terms,
            encodings,
            &mut scratch.jacobian_buckets[..algorithm.buckets()],
            window,
            glv,
        )));
    }
    let mut result = ProjectivePoint::IDENTITY;
    match algorithm {
        Algorithm::BinaryStraus => {
            for bit in (0..256).rev() {
                result = result.double();
                for (term, bytes) in terms.iter().zip(encodings) {
                    if digit(bytes, bit, 1) != 0 {
                        result += term.point;
                    }
                }
            }
        }
        Algorithm::Pippenger(window)
        | Algorithm::SignedPippenger(window)
        | Algorithm::GlvPippenger(window) => {
            let width = window.bits() as usize;
            let glv = matches!(algorithm, Algorithm::GlvPippenger(_));
            let signed = !matches!(algorithm, Algorithm::Pippenger(_));
            let scalar_bits = if glv {
                129usize
            } else if signed {
                257usize
            } else {
                256usize
            };
            let buckets = &mut scratch.buckets[..algorithm.buckets()];
            for group in (0..scalar_bits.div_ceil(width)).rev() {
                // Starting from identity makes these first public doublings
                // harmless and keeps every group's recurrence identical.
                for _ in 0..width {
                    result = result.double();
                }
                // Public occupancy avoids the full addition formula for each
                // bucket's first affine input and for empty bucket sums.
                let mut occupied = [0u64; 4];
                let mut highest = 0;
                for (i, bytes) in encodings.iter().enumerate() {
                    let term = &terms[if glv { i / 2 } else { i }];
                    let encoded = digit(bytes, group * width, width);
                    let digit_negative = signed && encoded & (1 << (width - 1)) != 0;
                    let value = if digit_negative {
                        (1 << width) - encoded
                    } else {
                        encoded
                    };
                    if value != 0 {
                        let point = if glv && i % 2 != 0 {
                            k256::public_msm_endomorphism(&term.point)
                        } else {
                            term.point
                        };
                        let point = if digit_negative ^ (glv && bytes[0] != 0) {
                            -point
                        } else {
                            point
                        };
                        let index = value - 1;
                        let bit = 1u64 << (index % 64);
                        if occupied[index / 64] & bit == 0 {
                            buckets[index] = point.into();
                            occupied[index / 64] |= bit;
                            highest = highest.max(value);
                        } else {
                            buckets[index] += point;
                        }
                    }
                }
                let mut running = ProjectivePoint::IDENTITY;
                for index in (0..highest).rev() {
                    if occupied[index / 64] & (1u64 << (index % 64)) != 0 {
                        running += buckets[index];
                    }
                    result += running;
                }
            }
        }
        Algorithm::JacobianPippenger(_) | Algorithm::JacobianGlvPippenger(_) => unreachable!(),
    }
    Ok(Point::Complete(result))
}

fn jacobian_msm(
    terms: &[Term],
    encodings: &[EncodedScalar],
    buckets: &mut [PublicMsmPoint],
    window: Window,
    glv: bool,
) -> PublicMsmPoint {
    let width = usize::from(window.bits());
    let bits = if glv { 129usize } else { 257usize };
    let mut result = PublicMsmPoint::IDENTITY;
    for group in (0..bits.div_ceil(width)).rev() {
        for _ in 0..width {
            result = result.double();
        }
        let mut occupied = [0u64; 2];
        let mut highest = 0;
        for (i, bytes) in encodings.iter().enumerate() {
            let encoded = digit(bytes, group * width, width);
            let digit_negative = encoded & (1 << (width - 1)) != 0;
            let value = if digit_negative {
                (1 << width) - encoded
            } else {
                encoded
            };
            if value == 0 {
                continue;
            }
            let term = &terms[if glv { i / 2 } else { i }];
            let point = if glv && i % 2 != 0 {
                k256::public_msm_endomorphism(&term.point)
            } else {
                term.point
            };
            let negative = digit_negative ^ (glv && bytes[0] != 0);
            let index = value - 1;
            let bit = 1u64 << (index % 64);
            let bucket = if occupied[index / 64] & bit == 0 {
                occupied[index / 64] |= bit;
                highest = highest.max(value);
                PublicMsmPoint::IDENTITY
            } else {
                buckets[index]
            };
            buckets[index] = bucket.add_affine(&point, negative);
        }
        let mut running = PublicMsmPoint::IDENTITY;
        for index in (0..highest).rev() {
            if occupied[index / 64] & (1u64 << (index % 64)) != 0 {
                running = running.add(&buckets[index]);
            }
            result = result.add(&running);
        }
    }
    result
}
