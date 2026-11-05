// Same valid byte-slab/typed-heap prestate for independent true/false checks.
// Neither preparation nor the negative path assumes the correct postcondition.
use super::*;
use core::mem::MaybeUninit;

#[repr(C, align(512))]
struct Span512(MaybeUninit<[u8; 512]>);
#[repr(C, align(256))]
struct Span256(MaybeUninit<[u8; 256]>);

struct NoAcquire { allocations: usize, releases: usize }
unsafe impl PageSource for NoAcquire {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        self.allocations += 1;
        panic!("existing partial slab must not request pages");
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        self.releases += 1;
        panic!("allocation or local unlink must not return pages");
    }
}

struct Observation {
    retained: bool, replaced: bool, next_framed: bool,
    removed_framed: bool, counters_correct: bool,
    pointer_correct: bool, source_quiet: bool,
}

// MODE 0: actual unlink; MODE 1: exact partial-allocation fragment;
// MODE 2: actual old ordinary-Heap complete allocate call on Span256.
fn observe<const B: usize, const P: usize, const C: usize, const N: usize, const MODE: u8>(
    storage: &mut MaybeUninit<[u8; N]>,
) -> Observation {
    let extent = if C == 0 { 256 } else { 512 };
    let width = (C + 1) * 8;
    let capacity = (extent - 32) / width;
    assert!(C == 0 || C == 15);
    assert!(MODE <= 2 && (MODE != 2 || (B == 2 && P == 1 && C == 0 && N == 256)));
    assert!(N >= extent && SLAB_HEADER == 32);
    assert!(stride(C) == width && slots(C) == capacity && span_bytes(C) == extent);
    let domain = if B == 2 { 0 } else { 2 };
    assert!(domain < B && C < CLASSES);
    let base = storage.as_mut_ptr().cast::<u8>();
    assert!(base.addr().is_multiple_of(extent));
    let slab = base.cast::<Slab>();
    let old_count = (capacity - 1) as u16;
    let mut next = Slab {
        previous: slab, next: ptr::null_mut(), free: NO_SLOT,
        bump: 1, live: 1, domain: domain as u8, reserved: [9; SLAB_RESERVED],
    };
    let next_pointer = &mut next as *mut Slab;
    assert!(slab != next_pointer && !next_pointer.is_null());
    unsafe {
        slab.write(Slab {
            previous: ptr::null_mut(), next: next_pointer, free: NO_SLOT,
            bump: old_count, live: old_count, domain: domain as u8,
            reserved: [7; SLAB_RESERVED],
        });
    }
    let mut heap = AllocatorHeap::<B, P>::empty();
    heap.partial[domain][C] = slab;
    assert!(heap.partial[domain][C] == slab);
    let mut source = NoAcquire { allocations: 0, releases: 0 };
    let result = if MODE == 0 {
        unsafe { heap.unlink_slab(slab, C) };
        ptr::null_mut()
    } else if MODE == 1 {
        unsafe { heap.proof_partial_allocate(slab, C) }
    } else {
        unsafe { heap.allocate(&mut source, Layout::from_size_align(8, 8).unwrap(), WritePriority::MIXED) }
    };
    #[cfg(kani)] kani::cover!(true, "valid mixed representation reaches independent unlink postconditions");
    // Merely recording both relations introduces no assertion/assumption.
    // Raw pointer comparisons occur while all three owners remain alive.
    Observation {
        retained: heap.partial[domain][C] == slab,
        replaced: heap.partial[domain][C] == next_pointer,
        next_framed: next.previous.is_null() && next.next.is_null()
            && next.free == NO_SLOT && next.bump == 1 && next.live == 1
            && next.domain as usize == domain && next.reserved == [9; SLAB_RESERVED],
        removed_framed: unsafe {
            (*slab).previous.is_null() && (*slab).next == next_pointer
                && (*slab).free == NO_SLOT && (*slab).domain as usize == domain
                && (*slab).reserved == [7; SLAB_RESERVED]
        },
        counters_correct: unsafe {
            (*slab).live as usize == if MODE == 0 { capacity - 1 } else { capacity }
                && (*slab).bump == (*slab).live
        },
        pointer_correct: MODE == 0 || result == unsafe { base.add(32 + (capacity - 1) * width) },
        source_quiet: source.allocations == 0 && source.releases == 0,
    }
}

fn correct(observation: Observation) {
    assert!(observation.replaced);
    assert!(!observation.retained);
    assert!(observation.next_framed && observation.removed_framed);
    assert!(observation.counters_correct && observation.pointer_correct && observation.source_quiet);
}
fn opposite(observation: Observation) {
    // No successful-head assertion precedes this false claim in this harness.
    assert!(observation.retained, "NEGATIVE_CONTROL_SLAB_UNLINK_RETAINED_HEAD");
}

#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn unlink_heap_class0() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<2,1,0,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn unlink_hinted_class0() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<3,2,0,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn unlink_heap_class15() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<2,1,15,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn unlink_hinted_class15() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<3,2,15,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn partial_heap_class0() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<2,1,0,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn partial_hinted_class0() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<3,2,0,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn partial_heap_class15() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<2,1,15,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn partial_hinted_class15() { let mut s = Span512(MaybeUninit::uninit()); correct(observe::<3,2,15,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn complete_heap_span256() { let mut s = Span256(MaybeUninit::uninit()); correct(observe::<2,1,0,256,2>(&mut s.0)); }

#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_unlink_heap_class0() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<2,1,0,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_unlink_hinted_class0() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<3,2,0,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_unlink_heap_class15() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<2,1,15,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_unlink_hinted_class15() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<3,2,15,512,0>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_partial_heap_class0() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<2,1,0,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_partial_hinted_class0() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<3,2,0,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_partial_heap_class15() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<2,1,15,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_partial_hinted_class15() { let mut s = Span512(MaybeUninit::uninit()); opposite(observe::<3,2,15,512,1>(&mut s.0)); }
#[cfg_attr(kani, kani::proof)] #[cfg_attr(kani, kani::unwind(80))]
pub fn negative_complete_heap_span256() { let mut s = Span256(MaybeUninit::uninit()); opposite(observe::<2,1,0,256,2>(&mut s.0)); }
