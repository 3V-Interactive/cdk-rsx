//! Variable-time public-input MSM controls. Never use these APIs with secret
//! scalars or secret points. No signed-key operation belongs to this prototype.
/// Public arithmetic types used in caller-owned term and bucket storage.
pub use k256::{ProjectivePoint, Scalar};

pub const MAX_TERMS: usize = 1001;

#[derive(Clone, Copy)]
pub struct Term {
    pub point: ProjectivePoint,
    pub scalar: Scalar,
}
impl Term {
    pub const ZERO: Self = Self {
        point: ProjectivePoint::IDENTITY,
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
    BinaryStraus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Capacity,
    Window,
}

/// All temporary storage is supplied by the caller. Contents are public data.
pub struct Workspace<'a> {
    pub encodings: &'a mut [[u8; 32]],
    pub buckets: &'a mut [ProjectivePoint],
}

impl Workspace<'_> {
    pub fn supports(&self, terms: usize, algorithm: Algorithm) -> bool {
        terms <= MAX_TERMS
            && self.encodings.len() >= terms
            && match algorithm {
                Algorithm::Pippenger(w) => self.buckets.len() >= w.buckets(),
                Algorithm::BinaryStraus => true,
            }
    }
}

fn digit(bytes: &[u8; 32], offset: usize, width: usize) -> usize {
    let mut result = 0;
    for bit in 0..width {
        let position = offset + bit;
        if position < 256 {
            result |= (((bytes[31 - position / 8] >> (position % 8)) & 1) as usize) << bit;
        }
    }
    result
}

/// Computes sum(s_i * P_i). Branches and bucket addresses reveal public digits.
/// Inputs, encodings and buckets must never hold confidential scalar material.
pub fn weighted_msm_vartime(
    terms: &[Term],
    scratch: &mut Workspace<'_>,
    algorithm: Algorithm,
) -> Result<ProjectivePoint, Error> {
    if !scratch.supports(terms.len(), algorithm) {
        return Err(Error::Capacity);
    }
    for (term, bytes) in terms.iter().zip(scratch.encodings.iter_mut()) {
        *bytes = term.scalar.to_bytes().into();
    }
    let encodings = &scratch.encodings[..terms.len()];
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
        Algorithm::Pippenger(window) => {
            let width = window.bits() as usize;
            let buckets = &mut scratch.buckets[..window.buckets()];
            for group in (0..256usize.div_ceil(width)).rev() {
                // Starting from identity makes these first public doublings
                // harmless and keeps every group's recurrence identical.
                for _ in 0..width {
                    result = result.double();
                }
                buckets.fill(ProjectivePoint::IDENTITY);
                for (term, bytes) in terms.iter().zip(encodings) {
                    let value = digit(bytes, group * width, width);
                    if value != 0 {
                        buckets[value - 1] += term.point;
                    }
                }
                let mut running = ProjectivePoint::IDENTITY;
                for bucket in buckets.iter().rev() {
                    running += bucket;
                    result += running;
                }
            }
        }
    }
    Ok(result)
}
