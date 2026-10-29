//! Fixed-layout request headers with lazy, bounded reads of selected data.
//!
//! Tripwire reads a compiled header rather than decoding the complete message.
//! Generated named accessors validate only the selected field; bytes remain in
//! the original source until copied into caller storage. Authentication, domain
//! validation, transport and reply policy belong to the endpoint.
#![no_std]
#![feature(allocator_ext)]
#![deny(unsafe_op_in_unsafe_fn)]
#![doc = include_str!("../SCOPE.md")]

extern crate alloc;

mod builder;
mod error;
mod request;
mod scalar;
mod source;
mod view;

pub use builder::{Builder, allocate};
pub use cdk_rsx_tripwire_derive::message;
#[doc(hidden)]
pub use cdk_rsx_tripwire_derive::message_sdk;
pub use error::Error;
pub use request::Request;
pub use scalar::{FixedScalar, Scalar};
pub use source::{SliceSource, Source, with_current, with_source};
pub use view::{BytesView, TextView};

/// Tripwire's explicit fixed-layout message discriminator.
pub const MAGIC: [u8; 4] = *b"TPW1";
/// Magic, little-endian header length and the compiled 128-bit schema identity.
pub const PREFIX_LEN: usize = 24;
/// Maximum compiled fixed header, including the prefix.
pub const MAX_HEADER_LEN: usize = 2048;

/// Owned encoded bytes returned by generated client builders.
pub type Encoded = alloc::vec::Vec<u8>;

/// Declaration marker for a byte field bounded by `MAX` bytes.
/// The message macro replaces it with a lazy [`BytesView`] accessor.
#[derive(Clone, Copy, Debug)]
pub struct Bytes<const MAX: usize>;

/// Declaration marker for UTF-8 text bounded by `MAX` bytes.
/// The message macro replaces it with a lazy [`TextView`] accessor.
#[derive(Clone, Copy, Debug)]
pub struct Text<const MAX: usize>;
