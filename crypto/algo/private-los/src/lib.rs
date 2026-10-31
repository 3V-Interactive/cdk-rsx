//! Reusable, allocation-staged honest-execution garbled circuits for private
//! line of sight over public, build-time compiled walls and square proximity
//! with a public build-time radius of 1, 2 or 4 on the 16-by-16 grid.
//!
//! Alice owns the offset, input pairs and output map. Bob receives only live
//! Alice labels, half-gate tables, an optional constant label and his labels
//! delivered by an external OT adapter. This crate implements no OT, peer
//! authentication, entropy acquisition, input binding or malicious security.
//! `fixture-label-selection` enables an explicitly local circuit test helper.
//!
//! Callers supply private seeds and unique session/query domains. A filled
//! [`RandomMaterial`] can be consumed only once; reusing a PRG domain still
//! repeats its bytes and remains the caller's responsibility. All private
//! owners lack Clone, Debug and serialization. Wiping is best effort and does
//! not erase caller copies, compiler spills or registers.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod maps;
pub mod program;
mod runtime;

mod compiled {
    include!(concat!(env!("OUT_DIR"), "/programs.rs"));
}

pub use compiled::{
    EQUALITY_8, MAP_0, MAP_4, MAP_16, MAP_64, PROXIMITY_1, PROXIMITY_2, PROXIMITY_4, SELECTOR_256,
};
pub use gc::{GateHasher, Label, PrgSession, QueryId, Seed, SessionId, frame};
pub use program::{Gate, Lit, Op, PackedBits, Program, Wall};
pub use runtime::{
    AliceQuery, AliceWorkspace, BobLabels, BobWorkspace, Error, GarbledRequest, OtSenderInputs,
    OutputLabel, RandomMaterial, RequestSource, RequestView, encode_output_frame_into,
    encode_output_into, encode_request_frame_into, encode_request_into, evaluate_into, garble_into,
    parse_output, parse_output_frame, parse_request_frame,
};

#[cfg(test)]
extern crate std;
