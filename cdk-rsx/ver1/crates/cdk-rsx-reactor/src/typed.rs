//! Concrete codecs meet typed handlers before transport erases payload types.
use crate::{
    Address, ReactorView,
    wire::{Context, Decision, Origin, SendError, WorkPriority},
};
use cdk_rsx_common::{Error, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::marker::PhantomData;
pub struct Endpoint<I, O> {
    pub route: &'static str,
    marker: PhantomData<fn(I) -> O>,
}
impl<I, O> Copy for Endpoint<I, O> {}
impl<I, O> Clone for Endpoint<I, O> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<I, O> Endpoint<I, O> {
    pub const fn new(route: &'static str) -> Self {
        Self {
            route,
            marker: PhantomData,
        }
    }
}
impl<I: Serialize + DeserializeOwned, O: Serialize + DeserializeOwned> Endpoint<I, O> {
    pub fn encode(&self, input: &I) -> Result<Vec<u8>> {
        cdk_rsx::wire::encode(input, crate::wire::PAYLOAD_LIMITS)
            .map_err(|_| Error::InvalidInput("Reactor input encoding"))
    }
    pub fn decode(&self, output: &[u8]) -> Result<O> {
        cdk_rsx::wire::decode::<O>(output, crate::wire::PAYLOAD_LIMITS)
            .map_err(|_| Error::InvalidInput("Reactor output decoding"))
    }
    pub fn dispatch(
        &self,
        context: Context,
        bytes: &[u8],
        handler: impl FnOnce(Context, I) -> Result<Decision<O>>,
    ) -> Result<Decision<Vec<u8>>> {
        let Ok(input) = cdk_rsx::wire::decode::<I>(bytes, crate::wire::PAYLOAD_LIMITS) else {
            return Ok(Decision::Blocked);
        };
        match handler(context, input)? {
            Decision::Reply(value) => Ok(Decision::Reply(
                cdk_rsx::wire::encode(&value, crate::wire::PAYLOAD_LIMITS)
                    .map_err(|_| Error::InvalidInput("Reactor output encoding"))?,
            )),
            Decision::Later => Ok(Decision::Later),
            Decision::Blocked => Ok(Decision::Blocked),
        }
    }
    pub fn request(
        &self,
        reactor: &ReactorView<'_, cdk_rsx_store::Scope<'_>>,
        destination: cdk_rsx::Principal,
        priority: WorkPriority,
        origin: Origin,
        input: &I,
        expires_at: Option<u64>,
        now: u64,
    ) -> Result<std::result::Result<Address, SendError>> {
        reactor.request_encoded_until(
            destination,
            priority,
            origin,
            self.route,
            reactor.runtime_handle().reader_version,
            self.encode(input)?,
            expires_at,
            now,
        )
    }
}

/// Endpoint input/output mismatches are compiler errors.
/// ```compile_fail
/// use cdk_rsx_reactor::typed::Endpoint;
/// let endpoint = Endpoint::<u64,u64>::new("counter");
/// endpoint.encode(&"wrong input");
/// ```
/// Applications cannot select the library Control lane for requests.
/// ```compile_fail
/// use cdk_rsx_reactor::WorkPriority;
/// let priority = WorkPriority::Control;
/// ```
pub struct TypeSafety;
