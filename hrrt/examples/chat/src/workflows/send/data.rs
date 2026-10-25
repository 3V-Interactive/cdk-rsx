//! Complete immutable heap carrier. Takt owns the exact prepared remote request.
use cdk_rsx::Principal;
use hrrt_common::PayloadSize;
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub caller: Principal,
    pub canister: Principal,
    pub destination: Principal,
    pub direct: bool,
    pub sender: u128,
    pub target: u128,
    pub nonce: u128,
    pub body: Rc<Vec<u8>>,
    pub timestamp: u64,
    pub sequence: u64,
    pub failure: Error,
}
#[derive(Clone, PartialEq, Eq)]
pub struct Error(pub(super) String);
impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // workflow_status exposes this text through Failure::App's Debug.
        // Preserve the source Rust response while storing an ordinary String.
        f.debug_tuple("BoundedString").field(&self.0).finish()
    }
}
impl Error {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl PayloadSize for Error {
    fn payload_bytes(&self) -> usize {
        self.0.len()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Request(Request),
}
impl PayloadSize for Request {
    fn payload_bytes(&self) -> usize {
        // Source record header12 +11 framed fields8, Principal3*30, bool1,
        // u1283*16, u64*2; bounded bytes/text retain only their contents.
        255usize
            .saturating_add(self.body.len())
            .saturating_add(self.failure.payload_bytes())
    }
}
impl PayloadSize for Progress {
    fn payload_bytes(&self) -> usize {
        match self {
            Self::Request(r) => 16usize.saturating_add(r.payload_bytes()),
        }
    }
}
#[allow(non_snake_case)]
pub mod Mem {
    pub use super::{Error, Progress, Request};
}
