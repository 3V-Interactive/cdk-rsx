//! Concrete codecs meet typed handlers before transport erases payload types.
use crate::{
    Address, ReactorView,
    wire::{Context, Decision, Origin, PAYLOAD_LIMITS, SendError, WorkPriority},
};
use crate::{Error, Result};
use cdk_rsx::wire::upstream::{Encoding, evolution::Evolving};
use serde::{Serialize, de::DeserializeOwned};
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

impl<I: for<'de> Evolving<'de>, O: Evolving<'static>> Endpoint<I, O> {
    /// Decode the request's evolution projection and encode the declared reply type.
    /// Scratch is for present reply extensions and open variant payloads.
    pub fn dispatch_evolving(
        &self,
        context: Context,
        bytes: &[u8],
        scratch: &mut [u8],
        handler: impl FnOnce(Context, I) -> Result<Decision<O>>,
    ) -> Result<Decision<Vec<u8>>> {
        Self::dispatch_with(
            context,
            decode_evolving(bytes),
            |value| encode_evolving(value, scratch),
            handler,
        )
    }
}

/// Encode an evolving route value, including its nested projections.
/// Reactor supplies route selection. Pass scratch for any fields and case bodies staged by the DTO.
pub fn encode_evolving<'de, T: Evolving<'de>>(value: &T, scratch: &mut [u8]) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    value
        .encode_evolving(&mut output, Encoding::Payload, PAYLOAD_LIMITS, scratch)
        .map_err(|_| Error::InvalidInput("Reactor evolving payload encoding"))?;
    Ok(output)
}

/// Admit one complete route value using the DTO's evolution projection.
pub fn decode_evolving<'de, T: Evolving<'de>>(bytes: &'de [u8]) -> Result<T> {
    T::decode_evolving(bytes, Encoding::Payload, PAYLOAD_LIMITS)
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

    #[derive(Debug, PartialEq, cdk_rsx::wire::upstream::Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct Number(u8);

    #[derive(Debug, PartialEq, cdk_rsx::wire::upstream::Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct Counter {
        current: u8,
        #[wire(id = 7)]
        previous: Option<u8>,
    }

    #[derive(Debug, PartialEq, cdk_rsx::wire::upstream::Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct Request<Reading> {
        reading: Reading,
    }

    #[test]
    fn evolving_route_validates_and_skips_unknown_extensions() {
        // Core u8 followed by a length-prefixed extension block.
        assert_eq!(encode_evolving(&Number(11), &mut []).unwrap(), [11, 0]);
        assert_eq!(decode_evolving::<Number>(&[11, 0]).unwrap(), Number(11));
        assert_eq!(
            decode_evolving::<Number>(&[11, 3, 7, 1, 255]).unwrap(),
            Number(11)
        );
        for malformed in [
            &[11][..],            // absent block
            &[11, 3, 7, 2, 255],  // truncated field span
            &[11, 4, 7, 0, 7, 0], // duplicate field ID
            &[11, 0, 0],          // trailing bytes
        ] {
            assert!(decode_evolving::<Number>(malformed).is_err());
        }
    }

    #[test]
    fn evolving_route_projects_added_fields_inside_a_request() {
        let old = Request {
            reading: Number(11),
        };
        let sent = encode_evolving(&old, &mut []).unwrap();
        let new: Request<Counter> = decode_evolving(&sent).unwrap();
        assert_eq!(
            new.reading,
            Counter {
                current: 11,
                previous: None
            }
        );

        let new = Request {
            reading: Counter {
                current: 12,
                previous: Some(11),
            },
        };
        let sent = encode_evolving(&new, &mut [0; 3]).unwrap();
        assert_eq!(sent, [12, 3, 7, 1, 11, 0]);
        assert_eq!(
            decode_evolving::<Request<Number>>(&sent).unwrap(),
            Request {
                reading: Number(12)
            }
        );
    }
}
