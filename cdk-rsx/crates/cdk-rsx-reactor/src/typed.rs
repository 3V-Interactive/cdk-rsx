//! Concrete codecs meet typed handlers before transport erases payload types.
use crate::{
    Address, ReactorView,
    wire::{Context, Decision, Origin, PAYLOAD_LIMITS, SendError, WorkPriority},
};
use crate::{Error, Result};
use cdk_rsx::wire::upstream::{
    Encoding,
    evolution::{Extensions, decode_projected, encode_projected_into},
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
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
        cdk_rsx::wire::encode(input, PAYLOAD_LIMITS)
            .map_err(|_| Error::InvalidInput("Reactor input encoding"))
    }
    pub fn decode(&self, output: &[u8]) -> Result<O> {
        cdk_rsx::wire::decode::<O>(output, PAYLOAD_LIMITS)
            .map_err(|_| Error::InvalidInput("Reactor output decoding"))
    }
    pub fn dispatch(
        &self,
        context: Context,
        bytes: &[u8],
        handler: impl FnOnce(Context, I) -> Result<Decision<O>>,
    ) -> Result<Decision<Vec<u8>>> {
        Self::dispatch_with(
            context,
            cdk_rsx::wire::decode(bytes, PAYLOAD_LIMITS)
                .map_err(|_| Error::InvalidInput("Reactor input decoding")),
            |value| {
                cdk_rsx::wire::encode(value, PAYLOAD_LIMITS)
                    .map_err(|_| Error::InvalidInput("Reactor output encoding"))
            },
            handler,
        )
    }
    /// Dispatch a request with a sparse extension block at each route root.
    pub fn dispatch_evolving(
        &self,
        context: Context,
        bytes: &[u8],
        handler: impl FnOnce(Context, I) -> Result<Decision<O>>,
    ) -> Result<Decision<Vec<u8>>> {
        Self::dispatch_with(context, decode_evolving(bytes), encode_evolving, handler)
    }
    fn dispatch_with(
        context: Context,
        input: Result<I>,
        encode: impl FnOnce(&O) -> Result<Vec<u8>>,
        handler: impl FnOnce(Context, I) -> Result<Decision<O>>,
    ) -> Result<Decision<Vec<u8>>> {
        let Ok(input) = input else {
            return Ok(Decision::Blocked);
        };
        match handler(context, input)? {
            Decision::Reply(value) => Ok(Decision::Reply(encode(&value)?)),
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

/// Encode the fixed Serde core and an empty extension block for a typed route.
/// Route selection is carried by Reactor; the value needs no additional frame.
pub fn encode_evolving<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    encode_projected_into(&mut output, Encoding::Payload, PAYLOAD_LIMITS, |_| {
        Ok((value, Extensions::empty()))
    })
    .map_err(|_| Error::InvalidInput("Reactor evolving payload encoding"))?;
    Ok(output)
}

/// Admit the core and validate sparse headers under the same Wire budget.
/// Unknown extension fields are skipped by their admitted spans.
pub fn decode_evolving<'de, T: Deserialize<'de>>(bytes: &'de [u8]) -> Result<T> {
    decode_projected(
        bytes,
        Encoding::Payload,
        PAYLOAD_LIMITS,
        |(value, fields): (T, Extensions<'de>), context| {
            fields.visit(context, |_, _| Ok(()))?;
            Ok(value)
        },
    )
    .map_err(|_| Error::InvalidInput("Reactor evolving payload decoding"))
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

#[cfg(test)]
mod tests {
    use super::{decode_evolving, encode_evolving};

    #[test]
    fn evolving_route_validates_and_skips_unknown_extensions() {
        // Core u8 followed by a length-prefixed extension block.
        assert_eq!(encode_evolving(&11_u8).unwrap(), [11, 0]);
        assert_eq!(decode_evolving::<u8>(&[11, 0]).unwrap(), 11);
        assert_eq!(decode_evolving::<u8>(&[11, 3, 7, 1, 255]).unwrap(), 11);
        for malformed in [
            &[11][..],            // absent block
            &[11, 3, 7, 2, 255],  // truncated field span
            &[11, 4, 7, 0, 7, 0], // duplicate field ID
            &[11, 0, 0],          // trailing bytes
        ] {
            assert!(decode_evolving::<u8>(malformed).is_err());
        }
    }
}
