use super::*;
use crate::SliceSource;
use std::cell::Cell;
struct Observed<'a> { actual: SliceSource<'a>, copies: Cell<usize> }
impl Source for Observed<'_> {
    fn len(&self) -> usize { self.actual.len() }
    fn copy_range(&self, at: usize, out: &mut [u8]) -> Result<(), Error> {
        self.copies.set(self.copies.get() + 1);
        self.actual.copy_range(at, out)
    }
    fn copy_range_uninit<'a>(&self, at: usize, out: &'a mut [MaybeUninit<u8>]) -> Result<&'a mut [u8], Error> {
        self.copies.set(self.copies.get() + 1);
        self.actual.copy_range_uninit(at, out)
    }
    fn borrow_range(&self, at: usize, length: usize) -> Option<&[u8]> {
        self.actual.borrow_range(at, length)
    }
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_slice_source_window_reads_have_exact_bytes_origin_and_frames() {
    let original: [u8; 12] = kani::any();
    let source = Observed { actual: SliceSource::new(&original), copies: Cell::new(0) };
    let parent = SourceWindow::new(&source, 2..10).unwrap();
    let child = parent.slice(1..5).unwrap();
    let offset: usize = kani::any();
    let count = kani::any::<usize>() % 5;
    let expected = offset as u128 + count as u128 <= 4;
    let mut output = [0xa7; 8];
    let result = child.copy_range(offset, &mut output[..count]);
    assert!(result.is_ok() == expected, "window copy returns exactly its checked relative range");
    assert!(source.copies.get() == usize::from(expected && count != 0), "rejected and empty window copies never fetch source bytes");
    for i in 0..8 {
        if expected && i < count {
            assert!(output[i] == original[3 + offset + i], "initialized copy reads the original nested source bytes");
        } else {
            assert!(output[i] == 0xa7, "copy preserves every byte outside its admitted destination");
        }
    }
    let borrowed = child.borrow_range(offset, count);
    assert!(borrowed.is_some() == expected, "actual SliceSource borrowed range follows checked window bounds");
    if let Some(bytes) = borrowed {
        assert!(bytes.len() == count && bytes.as_ptr() == original[3 + offset..].as_ptr(), "borrow keeps original slice origin including empty one-past window");
    }
    kani::cover!(expected && count == 0 && offset == 4, "empty end-of-child read is reachable");
    kani::cover!(expected && count != 0 && offset != 0, "nonempty nested offset read is reachable");
    kani::cover!(!expected && offset.checked_add(count).is_none(), "read overflow rejects before source dispatch");
}

#[kani::proof]
#[kani::unwind(18)]
fn actual_slice_source_initializes_exact_uninitialized_destination_and_rejoins_owner() {
    let original: [u8; 12] = kani::any();
    let source = Observed { actual: SliceSource::new(&original), copies: Cell::new(0) };
    let child = SourceWindow::new(&source, 2..10).unwrap().slice(1..5).unwrap();
    let offset: usize = kani::any();
    let count = kani::any::<usize>() % 5;
    let expected = offset as u128 + count as u128 <= 4;
    let mut output = [MaybeUninit::new(0xa7); 8];
    for byte in &mut output[..count] { *byte = MaybeUninit::uninit(); }
    let pointer = output.as_mut_ptr().cast::<u8>();
    let result = child.copy_range_uninit(offset, &mut output[..count]);
    assert!(result.is_ok() == expected, "uninitialized copy returns exactly its checked relative range");
    if let Ok(bytes) = result {
        assert!(bytes.as_mut_ptr() == pointer && bytes.len() == count, "successful source initializes exactly the requested destination span");
        for i in 0..count {
            assert!(bytes[i] == original[3 + offset + i], "initialized destination contains exact original nested bytes");
        }
    }
    assert!(source.copies.get() == usize::from(expected && count != 0), "uninitialized empty and rejected copies never dispatch to the source");
    for i in count..8 {
        assert!(unsafe { output[i].assume_init() } == 0xa7, "source copy rejoins the complete destination owner with its untouched tail");
    }
    kani::cover!(expected && count != 0, "uninitialized nonempty exact copy is reachable");
    kani::cover!(expected && count == 0 && offset == 4, "uninitialized empty end boundary is reachable without dereference");
}
