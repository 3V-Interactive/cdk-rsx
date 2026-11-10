//! Bounded Tripwire message contracts shared by orchestration clients.
//! These traits never invoke Serde or Wire.
use crate::{Error, Result};
use cdk_rsx::{
    Principal,
    tripwire::{BytesView, TextView},
    wire::Nat,
};

pub const MAX_MESSAGE: usize = 2_000_000;
pub trait Encode {
    fn tripwire_encode(&self) -> Result<Vec<u8>>;
}
pub trait Decode: Sized {
    fn tripwire_decode(bytes: &[u8]) -> Result<Self>;
}
pub fn encode<T: Encode + ?Sized>(value: &T) -> Result<Vec<u8>> {
    let bytes = value.tripwire_encode()?;
    if bytes.len() > MAX_MESSAGE {
        return Err(Error::Bounds);
    }
    Ok(bytes)
}
pub fn decode<T: Decode>(bytes: &[u8]) -> Result<T> {
    if bytes.len() > MAX_MESSAGE {
        return Err(Error::Bounds);
    }
    T::tripwire_decode(bytes)
}
impl<T: Encode + ?Sized> Encode for &T {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        (*self).tripwire_encode()
    }
}
impl From<cdk_rsx::tripwire::Error> for Error {
    fn from(_: cdk_rsx::tripwire::Error) -> Self {
        Error::Codec("Tripwire field")
    }
}
pub fn bytes<const MAX: usize>(view: BytesView<'_, MAX>) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    output
        .try_reserve_exact(view.len())
        .map_err(|_| Error::Capacity)?;
    output.resize(view.len(), 0);
    view.read_into(&mut output)?;
    Ok(output)
}
pub fn text<const MAX: usize>(view: TextView<'_, MAX>) -> Result<String> {
    let mut output = Vec::new();
    output
        .try_reserve_exact(view.len())
        .map_err(|_| Error::Capacity)?;
    output.resize(view.len(), 0);
    view.read_into(&mut output)?;
    String::from_utf8(output).map_err(|_| Error::Codec("Tripwire UTF-8"))
}
pub fn principal(value: Principal) -> [u8; 30] {
    let mut output = [0; 30];
    let bytes = value.as_slice();
    output[0] = bytes.len() as u8;
    output[1..1 + bytes.len()].copy_from_slice(bytes);
    output
}
pub fn read_principal(value: [u8; 30]) -> Result<Principal> {
    let len = value[0] as usize;
    if len > 29 || value[1 + len..].iter().any(|byte| *byte != 0) {
        return Err(Error::Codec("Tripwire Principal"));
    }
    Ok(Principal::from_slice(&value[1..1 + len]))
}
pub fn nat(value: Vec<u8>) -> Result<Nat> {
    Nat::from_le_bytes(value).map_err(|_| Error::Codec("Tripwire Nat"))
}

#[cdk_rsx::tripwire::message]
/// Magnitude-only frame reusable by direct parent encoders. Producers supply a
/// canonical magnitude; consumers still validate the natural-number domain.
pub struct NaturalValue {
    magnitude: Bytes<1_000_000>,
}
impl Encode for Nat {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        encode_magnitude(self.as_le_bytes())
    }
}
/// Encode an already validated magnitude directly from its current owner.
pub fn encode_magnitude(magnitude: &[u8]) -> Result<Vec<u8>> {
    Ok(NaturalValueArgs { magnitude }.encode()?)
}
impl Decode for Nat {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        NaturalValue::with_slice(input, MAX_MESSAGE, |value| nat(bytes(value.magnitude()?)?))?
    }
}
#[cdk_rsx::tripwire::message]
struct UnitValue {
    unit: u8,
}
impl Encode for () {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(UnitValueArgs { unit: 0 }.encode()?)
    }
}
impl Decode for () {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        UnitValue::with_slice(input, MAX_MESSAGE, |value| {
            if value.unit() != 0 {
                return Err(Error::Codec("Tripwire unit"));
            }
            Ok(())
        })?
    }
}

#[cdk_rsx::tripwire::message]
struct Unsigned64Value {
    value: u64,
}
impl Encode for u64 {
    fn tripwire_encode(&self) -> Result<Vec<u8>> {
        Ok(Unsigned64ValueArgs { value: *self }.encode()?)
    }
}
impl Decode for u64 {
    fn tripwire_decode(input: &[u8]) -> Result<Self> {
        Ok(Unsigned64Value::with_slice(input, MAX_MESSAGE, |value| {
            value.value()
        })?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx::tripwire::{Error as SourceError, Source};
    use std::cell::RefCell;

    #[cdk_rsx::tripwire::message]
    struct Selected {
        tag: u32,
        body: Bytes<64>,
    }
    #[cdk_rsx::tripwire::message]
    struct Envelope {
        selected: Nested<Selected>,
        ignored: Bytes<64>,
    }

    #[derive(Debug, PartialEq)]
    struct InputAddress(usize);
    struct Spy<'a> {
        bytes: &'a [u8],
        reads: RefCell<Vec<(usize, usize)>>,
        fail_payload: bool,
    }
    impl Source for Spy<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(
            &self,
            offset: usize,
            output: &mut [u8],
        ) -> core::result::Result<(), SourceError> {
            self.reads.borrow_mut().push((offset, output.len()));
            if self.fail_payload && offset >= Envelope::FIXED_LEN + Selected::FIXED_LEN {
                return Err(SourceError::Source);
            }
            let end = offset
                .checked_add(output.len())
                .ok_or(SourceError::Bounds)?;
            output.copy_from_slice(self.bytes.get(offset..end).ok_or(SourceError::Bounds)?);
            Ok(())
        }
    }

    #[test]
    fn typed_child_borrows_original_payload_after_its_header_handle_drops() {
        let bytes = EnvelopeArgs {
            selected: SelectedArgs {
                tag: 77,
                body: b"selected",
            },
            ignored: b"unread",
        }
        .encode()
        .unwrap();
        let address = Envelope::with_slice(&bytes, MAX_MESSAGE, |packet| {
            let body = {
                let selected = packet.selected()?;
                assert_eq!(selected.tag(), 77);
                selected.body()?
            };
            let input = body.as_slice().ok_or(Error::Codec("Tripwire field"))?;
            assert_eq!(input, b"selected");
            Ok::<_, Error>(InputAddress(input.as_ptr() as usize))
        })
        .unwrap()
        .unwrap();
        assert_eq!(
            address.0,
            bytes[Envelope::FIXED_LEN + Selected::FIXED_LEN..].as_ptr() as usize
        );
    }

    #[test]
    fn nested_custom_source_fetches_only_selected_headers_and_range_and_propagates_failure() {
        let bytes = EnvelopeArgs {
            selected: SelectedArgs {
                tag: 77,
                body: b"selected",
            },
            ignored: b"unread",
        }
        .encode()
        .unwrap();
        for fail_payload in [false, true] {
            let source = Spy {
                bytes: &bytes,
                reads: RefCell::new(Vec::new()),
                fail_payload,
            };
            let result = Envelope::with_source(&source, MAX_MESSAGE, |packet| {
                let selected = packet.selected()?;
                assert_eq!(selected.tag(), 77);
                let mut bytes = [0; 3];
                selected.body()?.read_range_into(1..4, &mut bytes)?;
                Ok::<_, Error>(bytes)
            })
            .unwrap();
            if fail_payload {
                assert_eq!(result, Err(Error::Codec("Tripwire field")));
            } else {
                assert_eq!(result.unwrap(), *b"ele");
            }
            assert_eq!(
                *source.reads.borrow(),
                [
                    (0, Envelope::FIXED_LEN),
                    (Envelope::FIXED_LEN, Selected::FIXED_LEN),
                    (Envelope::FIXED_LEN + Selected::FIXED_LEN + 1, 3),
                ]
            );
        }
    }

    #[test]
    fn natural_contract_is_the_exact_canonical_magnitude() {
        assert_eq!(NaturalValue::FIXED_LEN, 0);
        for magnitude in [vec![], vec![1], vec![255; 80], vec![255; 256]] {
            let value = Nat::from_le_bytes(magnitude.clone()).unwrap();
            assert_eq!(encode(&value).unwrap(), magnitude);
            assert_eq!(decode::<Nat>(&magnitude).unwrap(), value);
        }
        for magnitude in [vec![0], vec![1, 0], vec![255, 0]] {
            assert!(decode::<Nat>(&magnitude).is_err());
        }
        assert_eq!(encode(&()).unwrap(), [0]);
        assert_eq!(encode(&u64::MAX).unwrap(), u64::MAX.to_le_bytes());
    }
}
