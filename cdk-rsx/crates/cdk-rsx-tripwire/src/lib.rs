//! Compact fixed-layout requests with lazy, bounded reads of selected data.
//!
//! Tripwire reads a compiled fixed area rather than decoding the complete message.
//! Generated opening validates the payload directory; named accessors validate
//! selected values. Bytes remain in the original source until explicitly read. Authentication, domain
//! validation, transport and reply policy belong to the endpoint. Producers and
//! consumers must use the same compiled positional contract; no schema identity
//! or framing bytes are transmitted.
#![no_std]
#![feature(allocator_ext)]
#![deny(unsafe_op_in_unsafe_fn)]
#![doc = include_str!("../SCOPE.md")]

extern crate alloc;

mod builder;
mod error;
mod list;
mod message;
#[cfg(not(target_family = "wasm"))]
#[doc(hidden)]
pub mod metadata;
mod request;
mod scalar;
mod source;
mod view;
mod window;

pub use builder::{Builder, StackEncoded, allocate};
pub use cdk_rsx_tripwire_derive::message;
#[doc(hidden)]
pub use cdk_rsx_tripwire_derive::message_sdk;
pub use error::Error;
pub use list::{List, ListIter, ListView};
pub use message::{Message, fixed_encoded_len, max_encoded_len};
pub use request::Request;
pub use scalar::{FixedScalar, Scalar};
pub use source::{SliceSource, Source, with_current, with_source};
pub use view::{BytesView, TextView};
pub use window::SourceWindow;

/// Maximum compiled fixed area of scalars, inline arrays and payload boundaries.
pub const MAX_FIXED_LEN: usize = 2048;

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

/// Declaration marker for a typed child message in a parent payload span.
/// The message macro replaces it with the child's source-backed view.
/// An explicit `MAX` narrows the child's compiled byte cap when used in a field;
/// an omitted bound uses the child's maximum.
#[derive(Clone, Copy, Debug)]
pub struct Nested<M: Message, const MAX: usize = { u32::MAX as usize }>(
    core::marker::PhantomData<fn() -> M>,
);
