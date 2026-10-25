#![cfg(feature = "derive")]

use cdk_rsx_store::codec::{BoundedBytes, BoundedString, object, to_bytes};
use cdk_rsx_store::{Codec, Error, OwnerId, Persistent, Result, Store, StoreRead, VecMemory};

#[derive(Debug, PartialEq, Persistent)]
struct Mixed {
    a: u64,
    b: BoundedBytes<1024>,
    c: BoundedString<512>,
    d: bool,
}

#[derive(Debug, PartialEq, Persistent)]
struct Reordered {
    d: bool,
    c: BoundedString<512>,
    a: u64,
    b: BoundedBytes<1024>,
}

#[derive(Debug, PartialEq, Persistent)]
#[persistent(transparent)]
struct Wrapped {
    inner: Mixed,
}

fn sample() -> Mixed {
    Mixed {
        a: 73,
        b: BoundedBytes::new([9, 8, 7]).unwrap(),
        c: BoundedString::new("hello").unwrap(),
        d: true,
    }
}

fn stored<T: Codec>(value: &T) -> Vec<u8> {
    object::with_encoded(value, |bytes| Ok(bytes.to_vec())).unwrap()
}

#[test]
fn mixed_records_compile_prefix_offsets_and_only_allocate_actual_tails() {
    let value = sample();
    assert_eq!(Mixed::OBJECT_SIZE, None);
    assert_eq!(Mixed::OBJECT_PREFIX_SIZE, 32);
    assert_eq!(Mixed::OBJECT_MAX_SIZE, 32 + 1024 + 512);
    let bytes = stored(&value);
    assert_eq!(bytes.len(), 32 + 3 + 5);
    assert_eq!(&bytes[..8], &73u64.to_le_bytes());
    assert_eq!(&bytes[8..12], &32u32.to_le_bytes());
    assert_eq!(&bytes[12..16], &3u32.to_le_bytes());
    assert_eq!(&bytes[16..20], &35u32.to_le_bytes());
    assert_eq!(&bytes[20..24], &5u32.to_le_bytes());
    assert_eq!(bytes[24], 1);
    assert_eq!(&bytes[25..32], &[0; 7]);
    assert_eq!(&bytes[32..], &[9, 8, 7, b'h', b'e', b'l', b'l', b'o']);
    assert_eq!(object::decode::<Mixed>(&bytes).unwrap(), value);
    assert_ne!(bytes, to_bytes(&value).unwrap());
}

#[test]
fn mixed_tail_decode_rejects_gaps_overlaps_trailing_and_out_of_bounds_ranges() {
    let bytes = stored(&sample());
    for (offset, replacement) in [
        (8, 31u32),
        (8, 33),
        (16, 34),
        (16, 36),
        (12, 1025),
        (20, u32::MAX),
    ] {
        let mut invalid = bytes.clone();
        invalid[offset..offset + 4].copy_from_slice(&replacement.to_le_bytes());
        assert!(
            object::decode::<Mixed>(&invalid).is_err(),
            "offset={offset} value={replacement}"
        );
    }
    for length in [0, 24, 31, bytes.len() - 1] {
        assert!(object::decode::<Mixed>(&bytes[..length]).is_err());
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(object::decode::<Mixed>(&trailing).is_err());
    let mut invalid_bool = bytes.clone();
    invalid_bool[24] = 2;
    assert!(object::decode::<Mixed>(&invalid_bool).is_err());
    let mut invalid_utf8 = bytes;
    invalid_utf8[35] = 0xff;
    assert!(object::decode::<Mixed>(&invalid_utf8).is_err());
}

#[test]
fn reordering_and_transparent_wrappers_preserve_mixed_object_contract() {
    let value = sample();
    let reordered = Reordered {
        a: value.a,
        b: value.b.clone(),
        c: value.c.clone(),
        d: value.d,
    };
    assert_eq!(Mixed::OBJECT_CONTRACT, Reordered::OBJECT_CONTRACT);
    assert_eq!(stored(&value), stored(&reordered));
    assert_eq!(
        object::decode::<Reordered>(&stored(&value)).unwrap(),
        reordered
    );
    let wrapped = Wrapped { inner: value };
    assert_eq!(Wrapped::OBJECT_PREFIX_SIZE, Mixed::OBJECT_PREFIX_SIZE);
    assert_eq!(Wrapped::OBJECT_MAX_SIZE, Mixed::OBJECT_MAX_SIZE);
    assert_eq!(Wrapped::OBJECT_CONTRACT, Mixed::OBJECT_CONTRACT);
    assert_eq!(stored(&wrapped), stored(&wrapped.inner));
    assert_eq!(
        object::decode::<Wrapped>(&stored(&wrapped)).unwrap(),
        wrapped
    );
}

#[derive(Debug, PartialEq, Persistent)]
struct Outer {
    a: Mixed,
    b: u64,
}

#[test]
fn nested_variable_records_use_their_canonical_field_encoding_in_tails() {
    let value = Outer { a: sample(), b: 82 };
    let bytes = stored(&value);
    assert_eq!(Outer::OBJECT_PREFIX_SIZE, 16);
    assert_eq!(&bytes[16..], to_bytes(&value.a).unwrap());
    assert_eq!(object::decode::<Outer>(&bytes).unwrap(), value);
    // Tuple/Option containers keep their canonical variable representation.
    let tuple = (sample(), 11u64);
    assert_eq!(stored(&tuple), to_bytes(&tuple).unwrap());
    assert_eq!(
        object::decode::<(Mixed, u64)>(&stored(&tuple)).unwrap(),
        tuple
    );
}

#[test]
fn empty_and_maximum_tails_roundtrip_without_stale_padding() {
    for length in [0, 1, 511, 1024] {
        let value = Mixed {
            a: length as u64,
            b: BoundedBytes::new(vec![7; length]).unwrap(),
            c: BoundedString::new("z".repeat(length.min(512))).unwrap(),
            d: false,
        };
        let mut out = vec![0x55; 7];
        value.encode_object_variable(&mut out).unwrap();
        assert_eq!(&out[..7], &[0x55; 7]);
        assert_eq!(object::decode::<Mixed>(&out[7..]).unwrap(), value);
        assert_eq!(
            out.len() - 7,
            Mixed::OBJECT_PREFIX_SIZE + length + length.min(512)
        );
    }
}

// A trusted custom object ABI can reserve more space than its canonical wire
// codec. Cell capacity and metadata checks must use OBJECT_MAX_SIZE, not MAX_SIZE.
#[derive(Debug, PartialEq)]
struct Padded(u8);
impl Codec for Padded {
    const SCHEMA: u64 = 101_892;
    const MAX_SIZE: usize = 1;
    const OBJECT_SIZE: Option<usize> = Some(64);
    const OBJECT_ALIGN: usize = 8;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(u8::decode(bytes)?))
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        object::check_size(out, Self::OBJECT_SIZE)?;
        out.fill(0);
        out[0] = self.0;
        Ok(())
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        object::check_size(bytes, Self::OBJECT_SIZE)?;
        Ok(Self(*bytes.first().ok_or(Error::Bounds)?))
    }
}
#[derive(Debug, PartialEq, Persistent)]
struct PaddedMixed {
    a: Padded,
    b: BoundedBytes<1024>,
}

#[test]
fn cell_checks_object_maximum_even_when_it_exceeds_canonical_maximum() {
    use cdk_rsx_store::collections::cell::Cell;
    assert!(PaddedMixed::OBJECT_MAX_SIZE > PaddedMixed::MAX_SIZE);
    let value = PaddedMixed {
        a: Padded(29),
        b: BoundedBytes::new([8; 1024]).unwrap(),
    };
    let bytes = stored(&value);
    assert_eq!(bytes.len(), PaddedMixed::OBJECT_MAX_SIZE);
    assert!(bytes.len() > PaddedMixed::MAX_SIZE);
    let mut store = Store::format(VecMemory::new()).unwrap();
    let owner = OwnerId(83);
    let cell = store.write(owner, |tx| Cell::new(tx, value)).unwrap();
    store
        .read(owner, |read| {
            assert_eq!(
                read.meta(cell.resource())?.len as usize,
                PaddedMixed::OBJECT_MAX_SIZE
            );
            assert_eq!(cell.get(read)?.a, Padded(29));
            Ok(())
        })
        .unwrap();
    store
        .write(owner, |tx| {
            cell.set(
                tx,
                PaddedMixed {
                    a: Padded(31),
                    b: BoundedBytes::new([])?,
                },
            )
        })
        .unwrap();
    let reopened = Store::open(store.into_memory()).unwrap();
    reopened
        .read(owner, |read| {
            let value = cell.get(read)?;
            assert_eq!(value.a, Padded(31));
            assert!(value.b.is_empty());
            Ok(())
        })
        .unwrap();
}

mod v1 {
    use super::*;
    #[derive(Persistent, cdk_rsx_store::MemoryContract)]
    pub struct Root {
        pub count: u64,
        pub tail: BoundedBytes<8192>,
        pub child: Option<cdk_rsx_store::collections::cell::Cell<u64>>,
    }
}

#[test]
fn mixed_actor_root_uses_the_same_generated_projection_and_replacement_path() -> Result<()> {
    use cdk_rsx_store::binding::Actor;
    use cdk_rsx_store::collections::cell::Cell;
    use cdk_rsx_store::module::Module;
    use cdk_rsx_store::{HybridMemory, Storage};
    for placement in [Storage::Retained, Storage::Stable] {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
        let root = Module::create_in(&mut store, placement, |tx| {
            Ok(v1::Root {
                count: 3,
                tail: BoundedBytes::new([7; 8192])?,
                child: Some(Cell::new(tx, 19u64)?),
            })
        })?;
        let actor = Actor::bind(&store, root, |module, _| Ok(module))?;
        let old = actor.update(&mut store, |bound| {
            let fields = v1::RootView::__from_bound(bound);
            let old = fields.child()?.unwrap();
            fields.set_count(29)?;
            fields.set_tail(BoundedBytes::new([8; 17])?)?;
            fields.set_child(None)?;
            assert_eq!(fields.count()?, 29);
            assert_eq!(fields.tail()?.as_slice(), &[8; 17]);
            Ok(old)
        })?;
        let store = Store::open(store.into_memory())?;
        actor.read(&store, |bound| {
            let fields = v1::RootView::__from_bound(bound);
            assert_eq!(fields.count()?, 29);
            assert_eq!(fields.tail()?.as_slice(), &[8; 17]);
            assert_eq!(fields.child()?, None);
            assert!(fields.service(&old).get().is_err());
            Ok(())
        })?;
    }
    Ok(())
}
