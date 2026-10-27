use cdk_rsx_engine_hylix::{Arena, Codec, HylixValue};
use cdk_rsx_platform::memory::VecMemory;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, PartialEq, Codec, HylixValue)]
struct Record<T, const N: usize>
where
    T: PartialEq,
{
    id: u64,
    data: [Option<T>; N],
    state: State,
}

#[derive(Debug, PartialEq, Codec, HylixValue)]
enum State {
    Empty,
    Waiting(u64, u16),
    Done { result: u32, valid: bool },
}

#[derive(Debug, PartialEq, Codec, HylixValue)]
struct Pair(u16, u8);
#[derive(Debug, PartialEq, Codec, HylixValue)]
struct Unit;

#[test]
fn records_have_exact_padding_independent_formats() {
    let value = Record {
        id: 42,
        data: [Some(8u16), None],
        state: State::Done {
            result: 9,
            valid: true,
        },
    };
    let bytes = cdk_rsx_engine_hylix::encode(&value);
    assert_eq!(Record::<u16, 2>::SIZE, 8 + 2 * 3 + 4 + 10);
    assert_eq!(&bytes[..8], &42u64.to_le_bytes());
    assert_eq!(&bytes[8..14], &[1, 8, 0, 0, 0, 0]);
    assert_eq!(&bytes[14..18], &2u32.to_le_bytes());
    assert_eq!(&bytes[18..23], &[9, 0, 0, 0, 1]);
    assert!(bytes[23..].iter().all(|byte| *byte == 0));
    assert_eq!(
        cdk_rsx_engine_hylix::decode::<Record<u16, 2>>(&bytes).unwrap(),
        value
    );
    assert_eq!(
        cdk_rsx_engine_hylix::encode(&Pair(0x1234, 5)),
        [0x34, 0x12, 5]
    );
    assert_eq!(cdk_rsx_engine_hylix::decode::<Unit>(&[]).unwrap(), Unit);
}

#[test]
fn enum_variants_round_trip_and_reject_invalid_sources() {
    for state in [
        State::Empty,
        State::Waiting(17, 2),
        State::Done {
            result: 3,
            valid: false,
        },
    ] {
        assert_eq!(
            State::decode(&cdk_rsx_engine_hylix::encode(&state)).unwrap(),
            state
        );
    }
    assert!(State::decode(&[]).is_err());
    assert!(State::decode(&[255; State::SIZE]).is_err());
    let mut bytes = cdk_rsx_engine_hylix::encode(&State::Done {
        result: 3,
        valid: false,
    });
    bytes[8] = 7;
    assert!(State::decode(&bytes).is_err());
}

static RETAINED: AtomicUsize = AtomicUsize::new(0);
static RETIRED: AtomicUsize = AtomicUsize::new(0);
#[derive(Codec)]
struct Owned(u32);
// SAFETY: synthetic owners only count explicit hook invocations; no Drop action.
unsafe impl HylixValue for Owned {
    fn retain(
        &self,
        _: &mut dyn cdk_rsx_engine_hylix::Storage,
    ) -> cdk_rsx_engine_hylix::Result<()> {
        RETAINED.fetch_add(self.0 as usize, Ordering::Relaxed);
        Ok(())
    }
    fn retire(self, _: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> {
        RETIRED.fetch_add(self.0 as usize, Ordering::Relaxed);
        Ok(())
    }
}

#[derive(Codec, HylixValue)]
enum Owners<T> {
    None,
    Some { owners: [Option<T>; 2] },
}

#[test]
fn decoding_and_dropping_snapshots_do_not_publish_or_retire_owners() {
    let mut arena = Arena::format(VecMemory::new(), [3; 32]).unwrap();
    let value = Owners::Some {
        owners: [Some(Owned(3)), Some(Owned(5))],
    };
    let bytes = cdk_rsx_engine_hylix::encode(&value);
    drop(Owners::<Owned>::decode(&bytes).unwrap());
    assert_eq!(RETAINED.load(Ordering::Relaxed), 0);
    assert_eq!(RETIRED.load(Ordering::Relaxed), 0);
    value.retain(&mut arena).unwrap();
    value.retire(&mut arena).unwrap();
    assert_eq!(RETAINED.load(Ordering::Relaxed), 8);
    assert_eq!(RETIRED.load(Ordering::Relaxed), 8);
}

struct TransientOnly(std::vec::Vec<u8>);
struct Carrier<T>(u64, std::marker::PhantomData<fn() -> T>);
impl<T> Codec for Carrier<T> {
    const __CODEC_POLICY: [u8; 32] = [0; 32];
    const SIZE: usize = 8;
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self(u64::decode(bytes)?, std::marker::PhantomData))
    }
}
// SAFETY: the generic parameter is not persisted and the carrier owns no edges.
unsafe impl<T: 'static> HylixValue for Carrier<T> {
    fn retire(self, _: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> {
        Ok(())
    }
}
#[derive(Codec, HylixValue)]
struct Generic<T> {
    carrier: Carrier<T>,
}

#[test]
fn bounds_follow_the_persisted_carrier_not_its_transient_parameter() {
    let transient = TransientOnly(vec![1, 2, 3]);
    assert_eq!(transient.0.len(), 3);
    let value = Generic::<TransientOnly> {
        carrier: Carrier(27, std::marker::PhantomData),
    };
    let decoded = Generic::<TransientOnly>::decode(&cdk_rsx_engine_hylix::encode(&value)).unwrap();
    assert_eq!(decoded.carrier.0, 27);
    let mut arena = Arena::format(VecMemory::new(), [8; 32]).unwrap();
    decoded.retire(&mut arena).unwrap();
}

#[test]
fn derived_field_spans_follow_codec_order_without_native_padding() {
    type Concrete = Record<u16, 2>;
    assert_eq!(Concrete::FIELDS.id.offset(), 0);
    assert_eq!(Concrete::FIELDS.data.offset(), 8);
    assert_eq!(Concrete::FIELDS.state.offset(), 14);
    assert_eq!(Generic::<TransientOnly>::FIELDS.carrier.offset(), 0);
    #[derive(Codec)]
    struct Nested {
        tag: u8,
        record: Concrete,
    }
    let field = Nested::FIELDS.record.then(Concrete::FIELDS.state);
    assert_eq!(field.offset(), 15);
    let value = Nested {
        tag: 7,
        record: Concrete {
            id: 23,
            data: [Some(5), None],
            state: State::Waiting(42, 9),
        },
    };
    let bytes = cdk_rsx_engine_hylix::encode(&value);
    assert_eq!(
        State::decode(&bytes[field.offset()..field.offset() + State::SIZE]).unwrap(),
        State::Waiting(42, 9)
    );
    assert_eq!(field.get(&value), &State::Waiting(42, 9));
    let mut value = value;
    *field.get_mut(&mut value) = State::Done {
        result: 63,
        valid: true,
    };
    assert_eq!(
        value.record.state,
        State::Done {
            result: 63,
            valid: true
        }
    );
}
