use super::*;
use std::alloc::{Allocator, Global};

struct Run { pointer: NonNull<u8>, layout: Layout, live: bool }
struct Source { runs: Vec<Run>, returned: Vec<usize> }
impl Source {
    fn new() -> Self { Self { runs: Vec::new(), returned: Vec::new() } }
    fn run_of(&self, pointer: *mut u8) -> usize {
        self.runs.iter().position(|run| run.live && run.pointer.addr().get() <= pointer.addr()
            && pointer.addr() < run.pointer.addr().get() + run.layout.size()).unwrap()
    }
    fn active(&self) -> usize { self.runs.iter().filter(|run| run.live).count() }
    fn done(&self) {
        assert_eq!(self.active(), 0);
        assert_eq!(self.returned.len(), self.runs.len());
        for (index, _) in self.runs.iter().enumerate() {
            assert_eq!(self.returned.iter().filter(|&&id| id == index).count(), 1);
        }
    }
}
unsafe impl PageSource for Source {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        assert_eq!((count, alignment), (1, 1));
        let layout = Layout::from_size_align(PAGE, PAGE).unwrap();
        let pointer = Global.allocate(layout).ok()?.cast::<u8>();
        self.runs.push(Run { pointer, layout, live: true });
        Some(pointer)
    }
    unsafe fn release_pages(&mut self, pointer: NonNull<u8>, count: usize) {
        assert_eq!(count, 1);
        let index = self.runs.iter().position(|run| run.live && run.pointer == pointer).unwrap();
        assert_eq!(unsafe { (*pointer.as_ptr().cast::<PageHeader>()).live_spans }, 0);
        self.runs[index].live = false;
        self.returned.push(index);
        unsafe { Global.deallocate(pointer, self.runs[index].layout) };
    }
}
impl Drop for Source {
    fn drop(&mut self) {
        for run in &mut self.runs {
            if run.live {
                unsafe { Global.deallocate(run.pointer, run.layout) };
                run.live = false;
            }
        }
    }
}

struct Record { pointer: *mut u8, layout: Layout, class: usize, run: usize, pattern: u8, live: bool }
fn allocate<const B: usize, const P: usize>(heap: &mut AllocatorHeap<B, P>, source: &mut Source,
    records: &mut Vec<Record>, layout: Layout, priority: WritePriority, pattern: u8) -> usize {
    let class = small_class(layout).unwrap();
    let pointer = unsafe { heap.allocate(source, layout, priority) };
    assert!(!pointer.is_null());
    assert_eq!(pointer.addr() % layout.align(), 0);
    let run = source.run_of(pointer);
    let start = pointer.addr();
    let end = start.checked_add(layout.size()).unwrap();
    let run_start = source.runs[run].pointer.addr().get();
    let run_end = run_start.checked_add(source.runs[run].layout.size()).unwrap();
    assert!(run_start <= start && end <= run_end);
    let span_start = span_base(pointer, class).addr();
    let span_end = span_start.checked_add(block_bytes(span_order(class))).unwrap();
    assert!(run_start.checked_add(PAGE_HEADER).unwrap() <= span_start && span_end <= run_end);
    let payload = span_start.checked_add(SLAB_HEADER).unwrap();
    assert!(payload <= start);
    let index = (start - payload) / stride(class);
    assert!(index < slots(class));
    assert_eq!(start, payload.checked_add(index.checked_mul(stride(class)).unwrap()).unwrap());
    assert!(end <= span_end);
    for old in records.iter().filter(|record| record.live) {
        assert!(source.runs[old.run].live);
        let old_end = old.pointer.addr().checked_add(old.layout.size()).unwrap();
        assert!(end <= old.pointer.addr() || old_end <= start);
    }
    unsafe { pointer.write_bytes(pattern, layout.size()) };
    records.push(Record { pointer, layout, class, run, pattern, live: true });
    records.len() - 1
}
fn release<const B: usize, const P: usize>(heap: &mut AllocatorHeap<B, P>, source: &mut Source,
    records: &mut [Record], index: usize) {
    let record = &mut records[index];
    assert!(record.live);
    unsafe { heap.release(source, record.pointer, record.layout) };
    record.live = false;
}

fn check<const B: usize, const P: usize>(heap: &AllocatorHeap<B, P>, source: &Source, records: &[Record]) {
    let mut spans: Vec<(*mut Slab, usize, usize)> = Vec::new();
    for record in records.iter().filter(|record| record.live) {
        assert!(source.runs[record.run].live);
        let slab = span_base(record.pointer, record.class).cast::<Slab>();
        if !spans.iter().any(|&(pointer, _, run)| pointer == slab && run == record.run) {
            spans.push((slab, record.class, record.run));
        }
        // Only the requested object prefix was initialized. Spare bytes are not read.
        for byte in 0..record.layout.size() {
            assert_eq!(unsafe { record.pointer.add(byte).read() }, record.pattern);
        }
    }
    let mut listed_pages: Vec<*mut PageHeader> = Vec::new();
    for band in 0..P {
        for order in 0..ORDERS {
            let mut current = heap.pages[band][order];
            let mut previous = ptr::null_mut();
            let mut steps = 0;
            while !current.is_null() {
                steps += 1;
                assert!(steps <= source.active());
                assert!(source.runs.iter().any(|run| run.live && run.pointer.as_ptr().cast::<PageHeader>() == current));
                assert!(!listed_pages.contains(&current));
                listed_pages.push(current);
                let header = unsafe { &*current };
                assert_eq!(header.previous, previous);
                assert_eq!(header.band as usize, band);
                assert_eq!(largest_order(header.available), order);
                previous = current;
                current = header.next;
            }
        }
    }
    for (run_index, run) in source.runs.iter().enumerate().filter(|(_, run)| run.live) {
        let page = run.pointer.as_ptr().cast::<PageHeader>();
        let header = unsafe { &*page };
        let active: Vec<_> = spans.iter().filter(|&&(_, _, id)| id == run_index).collect();
        assert!(!active.is_empty());
        assert_eq!(header.live_spans as usize, active.len());
        assert_eq!(listed_pages.iter().filter(|&&pointer| pointer == page).count(), usize::from(header.available != 0));
        let mut covered = [0u16; CELLS];
        covered[0] = 1; covered[1] = 1;
        let mut available = 0u8;
        for order in 0..ORDERS {
            for node in 0..(CELLS >> order) {
                let offset = node * block_bytes(order);
                let bit = tree_index(offset, order);
                if header.free[bit / 64] & (1u64 << (bit % 64)) != 0 {
                    available |= 1 << order;
                    for count in &mut covered[offset / MIN_BLOCK..(offset + block_bytes(order)) / MIN_BLOCK] { *count += 1; }
                }
            }
        }
        let mut nonempty = 0u8;
        assert_eq!(header.free[TREE_WORDS - 1] >> (TREE_BITS % 64), 0);
        for word in 0..TREE_WORDS { if header.free[word] != 0 { nonempty |= 1 << word; } }
        assert_eq!(header.available, available);
        assert_eq!(header.nonempty_words, nonempty);
        for &&(slab, class, _) in &active {
            let offset = slab.addr() - page.addr();
            let width = block_bytes(span_order(class));
            assert!(offset >= PAGE_HEADER && offset % width == 0 && offset + width <= PAGE);
            for count in &mut covered[offset / MIN_BLOCK..(offset + width) / MIN_BLOCK] { *count += 1; }
        }
        assert!(covered.iter().all(|&count| count == 1));
    }
    let mut listed_slabs: Vec<*mut Slab> = Vec::new();
    for band in 0..B {
        for class in 0..CLASSES {
            let mut current = heap.partial[band][class];
            let mut previous = ptr::null_mut();
            let mut steps = 0;
            while !current.is_null() {
                steps += 1;
                assert!(steps <= spans.len());
                assert!(spans.iter().any(|&(pointer, c, _)| pointer == current && c == class));
                assert!(!listed_slabs.contains(&current));
                listed_slabs.push(current);
                let header = unsafe { &*current };
                assert_eq!(header.previous, previous);
                assert_eq!(header.domain as usize, band);
                assert!(0 < header.live as usize && (header.live as usize) < slots(class));
                previous = current;
                current = header.next;
            }
        }
    }
    for &(slab, class, run) in &spans {
        let header = unsafe { &*slab };
        let capacity = slots(class);
        assert!((header.bump as usize) <= capacity);
        let index_of = |record: &Record| (record.pointer.addr() - slab.addr() - SLAB_HEADER) / stride(class);
        let relevant = |record: &&Record| record.run == run && record.class == class
            && span_base(record.pointer, class).cast::<Slab>() == slab;
        let live: Vec<_> = records.iter().filter(relevant).filter(|record| record.live).map(index_of).collect();
        let ever: Vec<_> = records.iter().filter(relevant).map(index_of).collect();
        assert_eq!(header.live as usize, live.len());
        for i in 0..header.bump as usize { assert!(ever.contains(&i)); }
        let mut free = Vec::new();
        let mut index = header.free;
        while index != NO_SLOT {
            let cell = index as usize;
            assert!(cell < header.bump as usize && ever.contains(&cell));
            assert!(!live.contains(&cell) && !free.contains(&cell));
            free.push(cell);
            // Every issued native object has at least two initialized bytes;
            // this metadata read never inspects unused/uninitialized padding.
            index = unsafe { slab.cast::<u8>().add(SLAB_HEADER + cell * stride(class)).cast::<u16>().read() };
        }
        for cell in 0..capacity {
            let live_count = live.iter().filter(|&&value| value == cell).count();
            let free_count = free.iter().filter(|&&value| value == cell).count();
            let bump_count = usize::from(cell >= header.bump as usize);
            assert_eq!(live_count + free_count + bump_count, 1);
        }
        assert_eq!(listed_slabs.iter().filter(|&&pointer| pointer == slab).count(), usize::from(live.len() < capacity));
    }
}

fn pages_history<const B: usize, const P: usize>(priority: WritePriority, pattern: u8) {
    let mut heap = AllocatorHeap::<B, P>::empty();
    let mut source = Source::new();
    let mut records = Vec::new();
    let big = Layout::from_size_align(16384, 16).unwrap();
    let tiny = Layout::from_size_align(2, 1).unwrap();
    let a = allocate(&mut heap, &mut source, &mut records, big, priority, pattern);
    let b = allocate(&mut heap, &mut source, &mut records, big, priority, pattern ^ 1);
    let c = allocate(&mut heap, &mut source, &mut records, big, priority, pattern ^ 2);
    assert_eq!(source.active(), 3);
    check(&heap, &source, &records);
    release(&mut heap, &mut source, &mut records, b); // populated middle unlink
    check(&heap, &source, &records);
    let x = allocate(&mut heap, &mut source, &mut records, tiny, priority, pattern ^ 3);
    let y = allocate(&mut heap, &mut source, &mut records, tiny, priority, pattern ^ 4);
    let z = allocate(&mut heap, &mut source, &mut records, tiny, priority, pattern ^ 5);
    check(&heap, &source, &records);
    let old = records[x].pointer;
    release(&mut heap, &mut source, &mut records, x);
    check(&heap, &source, &records);
    let reused = allocate(&mut heap, &mut source, &mut records, tiny, priority, pattern ^ 6);
    assert_eq!(records[reused].pointer, old);
    check(&heap, &source, &records);
    release(&mut heap, &mut source, &mut records, a);
    check(&heap, &source, &records);
    release(&mut heap, &mut source, &mut records, c); // rebin while small span remains live
    check(&heap, &source, &records);
    for index in [z, y, reused] {
        release(&mut heap, &mut source, &mut records, index);
        check(&heap, &source, &records);
    }
    source.done();
}

fn slabs_history<const B: usize, const P: usize>(priority: WritePriority, pattern: u8) {
    let mut heap = AllocatorHeap::<B, P>::empty();
    let mut source = Source::new();
    let mut records = Vec::new();
    let tiny = Layout::from_size_align(2, 1).unwrap();
    assert_eq!(slots(small_class(tiny).unwrap()), 28);
    for cell in 0..29 { allocate(&mut heap, &mut source, &mut records, tiny, priority, pattern ^ cell as u8); }
    check(&heap, &source, &records);
    let old = records[13].pointer;
    release(&mut heap, &mut source, &mut records, 13); // full -> partial before a live partial neighbor
    check(&heap, &source, &records);
    let reused = allocate(&mut heap, &mut source, &mut records, tiny, priority, pattern ^ 0x7f);
    assert_eq!(records[reused].pointer, old);
    check(&heap, &source, &records);
    for index in (0..29).rev().filter(|&index| index != 13) {
        release(&mut heap, &mut source, &mut records, index);
        check(&heap, &source, &records);
    }
    release(&mut heap, &mut source, &mut records, reused);
    check(&heap, &source, &records);
    source.done();
}

pub fn native_all() {
    for pattern in [0xa5u8, 0x3c] {
        pages_history::<2, 1>(WritePriority::MIXED, pattern);
        slabs_history::<2, 1>(WritePriority::MIXED, pattern);
        for priority in [WritePriority::WRITE_HOT, WritePriority::MIXED, WritePriority::READ_MOSTLY] {
            pages_history::<3, 2>(priority, pattern);
            slabs_history::<3, 2>(priority, pattern);
        }
    }
    println!("NYXUS_HISTORY_ACTUAL_NATIVE_OK");
}
