//! Owned transient encodings preserve exact bytes while avoiding scalar-sized
//! heap objects. Allocation assertions isolate this helper, not Store internals.
use cdk_rsx_store::{Codec, Error, Result, codec::EncodedBytes};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

thread_local! {
    static TRACK: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static REALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static ORDINARY_ENCODINGS: Cell<usize> = const { Cell::new(0) };
    static FIXED_ENCODINGS: Cell<usize> = const { Cell::new(0) };
}

struct MeasuredAllocator;
#[global_allocator]
static ALLOCATOR: MeasuredAllocator = MeasuredAllocator;

fn observe(reallocation: bool) {
    let _ = TRACK.try_with(|track| {
        if track.get() {
            if reallocation {
                let _ = REALLOCATIONS.try_with(|count| count.set(count.get() + 1));
            } else {
                let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
            }
        }
    });
}
unsafe impl GlobalAlloc for MeasuredAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        observe(false);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        observe(false);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        observe(true);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

fn measure<T>(f: impl FnOnce() -> T) -> (T, (usize, usize)) {
    struct Stop;
    impl Drop for Stop {
        fn drop(&mut self) {
            TRACK.set(false);
        }
    }
    assert!(!TRACK.get(), "allocation measurements cannot nest");
    ALLOCATIONS.set(0);
    REALLOCATIONS.set(0);
    TRACK.set(true);
    let stop = Stop;
    let value = f();
    drop(stop);
    (value, (ALLOCATIONS.get(), REALLOCATIONS.get()))
}

#[test]
fn slice_construction_and_clone_preserve_exact_owned_bytes_at_inline_boundary() {
    for len in [0, 1, 8, 16, 31, 32, 33, 512] {
        let mut source: Vec<u8> = (0..len).map(|n| (n * 73 % 251) as u8).collect();
        let expected = source.clone();
        let (encoded, construction) = measure(|| EncodedBytes::from_slice(&source));
        let (cloned, cloning) = measure(|| encoded.clone());
        let expected_allocations = usize::from(len > 32);
        assert_eq!(construction, (expected_allocations, 0));
        assert_eq!(cloning, (expected_allocations, 0));
        source.fill(0xff);
        assert_eq!(encoded.as_slice(), expected);
        assert_eq!(cloned.as_slice(), expected);
        assert_eq!(encoded.len(), len);
        assert_eq!(encoded.is_empty(), len == 0);
        let as_ref: &[u8] = encoded.as_ref();
        assert_eq!(as_ref, expected);
        assert_eq!(&*encoded, expected);
        if len > 32 {
            assert_ne!(encoded.as_slice().as_ptr(), cloned.as_slice().as_ptr());
        }
    }
}

struct Counted<const N: usize, const FIXED: bool>([u8; N]);
impl<const N: usize, const FIXED: bool> Codec for Counted<N, FIXED> {
    const SCHEMA: u64 = 0x656e636279746573;
    const MAX_SIZE: usize = N;
    const FIXED_SIZE: Option<usize> = if FIXED { Some(N) } else { None };
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        ORDINARY_ENCODINGS.set(ORDINARY_ENCODINGS.get() + 1);
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        FIXED_ENCODINGS.set(FIXED_ENCODINGS.get() + 1);
        if out.len() != N {
            return Err(Error::Codec("wrong counted fixed width"));
        }
        out.copy_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(
            bytes
                .try_into()
                .map_err(|_| Error::Codec("wrong counted width"))?,
        ))
    }
}

fn check_encoding_route<const N: usize, const FIXED: bool>() -> Result<()> {
    ORDINARY_ENCODINGS.set(0);
    FIXED_ENCODINGS.set(0);
    let value = Counted::<N, FIXED>([0x9d; N]);
    let (encoded, allocations) = measure(|| EncodedBytes::from_value(&value));
    let encoded = encoded?;
    let direct = FIXED && N <= 32;
    assert_eq!(FIXED_ENCODINGS.get(), usize::from(direct));
    assert_eq!(ORDINARY_ENCODINGS.get(), usize::from(!direct));
    // The fallback encoder makes one Vec; adopting that Vec must not make a
    // second allocation or copy. Small fallback output is normalized inline.
    assert_eq!(allocations, (usize::from(!direct && N != 0), 0));
    assert_eq!(encoded.as_slice(), &value.0);
    let (cloned, cloning) = measure(|| encoded.clone());
    assert_eq!(cloning, (usize::from(N > 32), 0));
    assert_eq!(cloned.as_slice(), &value.0);
    Ok(())
}

#[test]
fn fixed_encoding_uses_inline_output_and_fallback_adopts_its_single_allocation() -> Result<()> {
    check_encoding_route::<0, true>()?;
    check_encoding_route::<8, true>()?;
    check_encoding_route::<32, true>()?;
    check_encoding_route::<33, true>()?;
    check_encoding_route::<512, true>()?;
    check_encoding_route::<0, false>()?;
    check_encoding_route::<8, false>()?;
    check_encoding_route::<32, false>()?;
    check_encoding_route::<33, false>()?;
    check_encoding_route::<512, false>()
}

#[test]
fn built_in_scalar_and_fixed_array_encodings_allocate_nothing() -> Result<()> {
    let value = 0x8070_6050_4030_2010u64;
    let (encoded, allocations) = measure(|| EncodedBytes::from_value(&value));
    assert_eq!(allocations, (0, 0));
    assert_eq!(encoded?.as_slice(), value.to_le_bytes());
    let (encoded, allocations) = measure(|| EncodedBytes::from_value(&[0x81u8; 32]));
    assert_eq!(allocations, (0, 0));
    assert_eq!(encoded?.as_slice(), [0x81; 32]);
    Ok(())
}

#[test]
fn failed_or_oversized_encoders_do_not_publish_partial_encodings() {
    struct TooWide;
    impl Codec for TooWide {
        const SCHEMA: u64 = 1;
        const MAX_SIZE: usize = 1;
        fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
            out.extend_from_slice(&[1, 2]);
            Ok(())
        }
        fn decode(_: &[u8]) -> Result<Self> {
            Ok(Self)
        }
    }
    assert_eq!(
        EncodedBytes::from_value(&TooWide).err(),
        Some(Error::Codec("codec exceeded its maximum size"))
    );
    struct Failing<const FIXED: bool>;
    impl<const FIXED: bool> Codec for Failing<FIXED> {
        const SCHEMA: u64 = 2;
        const MAX_SIZE: usize = 4;
        const FIXED_SIZE: Option<usize> = if FIXED { Some(4) } else { None };
        fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
            out.extend_from_slice(&[1, 2]);
            Err(Error::Codec("ordinary encoder failed"))
        }
        fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
            out.fill(3);
            Err(Error::Codec("fixed encoder failed"))
        }
        fn decode(_: &[u8]) -> Result<Self> {
            Ok(Self)
        }
    }
    assert_eq!(
        EncodedBytes::from_value(&Failing::<false>).err(),
        Some(Error::Codec("ordinary encoder failed"))
    );
    assert_eq!(
        EncodedBytes::from_value(&Failing::<true>).err(),
        Some(Error::Codec("fixed encoder failed"))
    );
}
