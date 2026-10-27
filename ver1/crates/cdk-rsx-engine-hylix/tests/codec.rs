use cdk_rsx_engine_hylix::{
    Arena, Block, Codec, Error, Result, Storage, encode, with_encoded, write_value,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

struct CountAllocations;
thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}
// SAFETY: allocation and deallocation delegate unchanged to the system allocator.
unsafe impl GlobalAlloc for CountAllocations {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACKING.try_with(Cell::get).unwrap_or(false) {
            let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: CountAllocations = CountAllocations;

fn allocations(operation: impl FnOnce()) -> usize {
    ALLOCATIONS.set(0);
    TRACKING.set(true);
    operation();
    TRACKING.set(false);
    ALLOCATIONS.get()
}

struct Bytes<const N: usize>([u8; N]);
impl<const N: usize> Codec for Bytes<N> {
    const __CODEC_POLICY: [u8; 32] = [0; 32];
    const SIZE: usize = N;
    fn encode(&self, bytes: &mut [u8]) {
        bytes.copy_from_slice(&self.0);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(bytes.try_into().map_err(|_| Error::Bounds)?))
    }
}

#[test]
fn bounded_encoding_is_exact_and_does_not_allocate() {
    for value in [Bytes([0; 4_096]), Bytes([91; 4_096])] {
        assert_eq!(
            allocations(|| with_encoded(&value, |bytes| assert_eq!(bytes, value.0))),
            0
        );
    }
    assert_eq!(
        allocations(|| with_encoded(&(), |bytes| assert!(bytes.is_empty()))),
        0
    );
    assert_eq!(
        allocations(|| with_encoded(&17u64, |bytes| assert_eq!(bytes, 17u64.to_le_bytes()))),
        0
    );
}

#[test]
fn larger_encoding_uses_one_exact_size_buffer() {
    let value = Bytes([37; 4_097]);
    assert_eq!(
        allocations(|| with_encoded(&value, |bytes| assert_eq!(bytes, value.0))),
        1
    );
    assert_eq!(with_encoded(&value, |bytes| bytes.to_vec()), encode(&value));
}

#[test]
fn nested_workspaces_do_not_alias_and_preserve_results() {
    let answer: Result<u64> = with_encoded(&23u64, |outer| {
        with_encoded(&41u64, |inner| {
            assert_eq!(outer, 23u64.to_le_bytes());
            assert_eq!(inner, 41u64.to_le_bytes());
            Err(Error::Bounds)
        })
    });
    assert!(matches!(answer, Err(Error::Bounds)));
}

#[test]
fn write_value_keeps_exact_span_and_storage_errors() {
    let mut arena = Arena::format(cdk_rsx_platform::memory::VecMemory::new(), [1; 32]).unwrap();
    let block = arena.allocate(24).unwrap();
    arena.write(block, 0, &[7; 24]).unwrap();
    assert_eq!(
        allocations(|| write_value(&mut arena, block, 8, &19u64).unwrap()),
        0
    );
    let mut bytes = [0; 24];
    arena.read(block, 0, &mut bytes).unwrap();
    assert_eq!(&bytes[..8], &[7; 8]);
    assert_eq!(&bytes[8..16], &19u64.to_le_bytes());
    assert_eq!(&bytes[16..], &[7; 8]);
    assert!(write_value(&mut arena, block, 20, &19u64).is_err());
    arena.deallocate(block).unwrap();
    assert!(write_value(&mut arena, block, 0, &19u64).is_err());
    assert!(write_value(&mut arena, Block::NULL, 0, &19u64).is_err());
}

#[test]
fn slice_codecs_preserve_exact_positional_values_and_reject_partial_records() {
    let values = [17u16, 29, 65_535];
    let encoded = u16::with_encoded_slice(&values, |bytes| bytes.to_vec());
    assert_eq!(encoded, [17, 0, 29, 0, 255, 255]);
    assert_eq!(u16::decode_slice(&encoded).unwrap(), values);
    assert!(u16::decode_slice(&encoded[..5]).is_err());
    assert!(bool::decode_slice(&[0, 1, 2]).is_err());
    assert!(<()>::decode_slice(&[]).is_err());
    assert!(u16::decode_slice(&[]).unwrap().is_empty());
}

#[test]
fn byte_slice_encoding_borrows_input_and_decoding_copies_once() {
    let values = [1u8, 3, 5, 7];
    assert_eq!(
        allocations(|| u8::with_encoded_slice(&values, |bytes| {
            assert_eq!(bytes.as_ptr(), values.as_ptr());
            assert_eq!(bytes, values);
        })),
        0
    );
    assert_eq!(
        allocations(|| assert_eq!(u8::decode_slice(&values).unwrap(), values)),
        1
    );
    assert_eq!(u8::with_encoded_slice(&[], <[u8]>::len), 0);
    assert!(u8::decode_slice(&[]).unwrap().is_empty());
}
