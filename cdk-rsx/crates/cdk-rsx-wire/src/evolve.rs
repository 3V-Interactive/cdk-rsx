//! Wire projections for nested evolving SDK types.

use crate::{Error, Int, LimitKind, Limits, Nat};
use ic_wire::{
    Encoding,
    evolution::{Evolving, inline},
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::any::Any;

/// Keep a subtree's ordinary Serde layout inside an evolving value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fixed<T>(pub T);

impl<T> inline::Fixed for Fixed<T> {}
impl inline::Fixed for Nat {}
impl inline::Fixed for Int {}

/// Ordinary one-slot method tuples only. Postcard encodes a `Vec<u8>` and a
/// byte span identically, but Wire can meter the span in one visit. Keep the
/// declared list schema and leave nested values on their own Serde paths.
#[doc(hidden)]
pub struct Endpoint<T>(pub T);

impl<T> inline::Fixed for Endpoint<T> {}

impl<T: Serialize + 'static> Serialize for Endpoint<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match (&self.0 as &dyn Any).downcast_ref::<Vec<u8>>() {
            Some(bytes) => serializer.serialize_bytes(bytes),
            None => self.0.serialize(serializer),
        }
    }
}

impl<'de, T: Deserialize<'de> + 'static> Deserialize<'de> for Endpoint<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Downcast the destination so aliases work without boxing the result.
        let mut value = None::<T>;
        if let Some(bytes) = (&mut value as &mut dyn Any).downcast_mut::<Option<Vec<u8>>>() {
            *bytes = Some(serde_bytes::deserialize(deserializer)?);
            Ok(Self(value.expect("just filled the byte vector slot")))
        } else {
            T::deserialize(deserializer).map(Self)
        }
    }
}

/// Encode an evolving value. The IC method name already routes the payload.
pub fn encode_payload<'de, T: Evolving<'de>>(value: &T, limits: Limits) -> Result<Vec<u8>, Error> {
    ic_wire::encode(value, Encoding::Payload, limits)
}

/// Admit and project one complete evolving payload.
pub fn decode_payload<'de, T: Evolving<'de>>(bytes: &'de [u8], limits: Limits) -> Result<T, Error> {
    ic_wire::decode(bytes, Encoding::Payload, limits)
}

/// Lend a complete evolving reply, using stack output for short replies.
pub fn with_encoded_payload<'de, T: inline::InlineMessage<'de>, R>(
    value: T,
    limits: Limits,
    consume: impl FnOnce(&[u8]) -> R,
) -> Result<R, Error> {
    let mut stack = [0; 128];
    let result = ic_wire::encode_to_slice(&value, Encoding::Payload, limits, &mut stack);
    match result {
        Ok(bytes) => {
            drop(value);
            Ok(consume(bytes))
        }
        Err(Error::Limit(LimitKind::Output)) => {
            // The owned encoder writes directly into spare capacity. Keep
            // that path for ordinary replies, including large byte spans.
            let bytes = match encode_payload(&value, limits) {
                Err(Error::Limit(LimitKind::Nodes)) => encode_dense_reply(&value, limits)?,
                result => result?,
            };
            drop(value);
            Ok(consume(&bytes))
        }
        Err(error) => Err(error),
    }
}

// The owned encoder shares one traversal budget across sizing and writing.
// For dense replies, allow one independently bounded call per pass. No
// splitting into submessages, partial output, or retry on other errors.
#[cold]
fn encode_dense_reply<'de, T: inline::InlineMessage<'de>>(
    value: &T,
    limits: Limits,
) -> Result<Vec<u8>, Error> {
    let size = ic_wire::encoded_len(value, Encoding::Payload, limits)?;
    let mut output = Vec::new();
    output
        .try_reserve_exact(size)
        .map_err(|_| Error::Allocation)?;
    output.resize(size, 0);
    let bytes = ic_wire::encode_to_slice(value, Encoding::Payload, limits, &mut output)?;
    if bytes.len() != size {
        return Err(Error::Malformed);
    }
    Ok(output)
}

#[cfg(not(target_family = "wasm"))]
mod metadata;
#[cfg(not(target_family = "wasm"))]
pub use metadata::schema_for;

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits::new(4096);

    #[derive(Debug, PartialEq, ic_wire::Wire)]
    struct Original {
        count: Nat,
        owner: Fixed<ic_principal::Principal>,
    }

    #[derive(Debug, PartialEq, ic_wire::Wire)]
    struct WithTag {
        count: Nat,
        owner: Fixed<ic_principal::Principal>,
        #[wire(id = 7)]
        label: Option<String>,
    }

    #[test]
    fn evolving_payloads_skip_and_supply_optional_fields() {
        let count = Nat::from(42_u64);
        let owner = Fixed(ic_principal::Principal::anonymous());
        let original = Original {
            count: count.clone(),
            owner,
        };
        let old = encode_payload(&original, LIMITS).unwrap();
        assert_eq!(old.last(), Some(&0));
        assert_eq!(
            decode_payload::<WithTag>(&old, LIMITS),
            Ok(WithTag {
                count: count.clone(),
                owner,
                label: None
            }),
        );

        for length in [1, 256] {
            let added = WithTag {
                count: count.clone(),
                owner,
                label: Some("x".repeat(length)),
            };
            let expected = encode_payload(&added, LIMITS).unwrap();
            let actual = with_encoded_payload(added, LIMITS, <[u8]>::to_vec).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(
                decode_payload::<WithTag>(&actual, LIMITS).unwrap().label,
                Some("x".repeat(length)),
            );
            assert_eq!(
                decode_payload::<Original>(&actual, LIMITS),
                Ok(Original {
                    count: count.clone(),
                    owner
                })
            );
        }
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn derives_supply_nested_metadata_and_sdk_domain_types() {
        let mut registry = crate::Registry::default();
        let reference = schema_for::<WithTag>(&mut registry);
        let root = &registry.types[reference["name"].as_str().unwrap()];
        assert_eq!(root["k"], "extension-record");
        assert_eq!(root["fields"][0]["value"]["k"], "nat");
        assert_eq!(root["fields"][1]["value"]["k"], "principal");
        assert_eq!(root["extensions"][0]["id"], 7);
        assert_eq!(root["extensions"][0]["value"]["k"], "text");
    }
}
