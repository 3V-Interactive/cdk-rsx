//! Honest-execution garbled-circuit kernels and a fixed eight-bit equality
//! fixture. These primitives do not implement oblivious transfer, transport,
//! authentication, malicious-party checks, or an application protocol.
//!
//! The construction uses Free-XOR, NOT by label swapping, and the half-gates
//! construction of Zahur, Rosulek and Evans (EUROCRYPT 2015, Figure 2).
//! Its fixed-key correlation hash is
//! `AES_0(gf_double(label) XOR LE128(tweak)) XOR gf_double(label) XOR LE128(tweak)`.
//! Each garbling needs fresh private randomness and globally unique gate IDs
//! within that garbling. Never reuse a garbling for different private inputs.
//!
//! Callers supply entropy. The deterministic PRG is useful for reproducible
//! fixtures; a publicly known benchmark seed does not protect real inputs.
//! Secret owners are not cloneable, printable, or serializable. They wipe
//! their owned buffers on drop; this is no guarantee about compiler-generated
//! copies, registers, or caller-owned copies of byte-array inputs.
#![no_std]
#![forbid(unsafe_code)]

pub mod circuit;
pub mod frame;
pub mod hash;
pub mod label;
pub mod prg;
pub mod suite;

pub use circuit::{
    AliceQueryState, BobQueryState, Equality8Garbling, HalfGateTable, evaluate_and,
    evaluate_and_two, evaluate_equality8, evaluate_not, evaluate_xnor, evaluate_xor, free_not,
    free_xnor, free_xor, garble_and, garble_and_two, prepare_equality8,
    prepare_equality8_with_session,
};
#[cfg(feature = "instrumentation")]
pub use hash::StructuralCounts;
pub use hash::{GateHasher, gf_double};
pub use label::{Delta, WirePair, permutation_bit, xor_labels};
pub use prg::{PRG_CONTEXT, Prg, PrgSession, Purpose};

/// A 128-bit wire label. Bit zero of byte zero is the permutation bit.
pub type Label = [u8; 16];
/// Caller-supplied private seed. Supplying the same domains repeats the stream.
pub type Seed = [u8; 32];
/// Public session domain. Its uniqueness does not replace private entropy.
pub type SessionId = [u8; 32];
/// Gate number within one garbling. Hash tweaks are computed in `u128`.
pub type GateId = u64;
/// Query domain within one session.
pub type QueryId = u64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// Delta must have its permutation bit set, making the two labels distinct.
    InvalidDelta,
    /// Neither valid output label (or an ambiguous pair) matched the response.
    InvalidOutput,
    /// The requested PRG output would pass its `u64` byte-position limit.
    PrgExhausted,
}

#[cfg(test)]
extern crate std;
