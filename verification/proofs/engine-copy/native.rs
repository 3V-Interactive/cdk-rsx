use crate::{memory::Memory, working_set::{WorkingSet, WorkingSetConfig}, Error, Result};
use std::{cell::Cell, panic::{AssertUnwindSafe, catch_unwind}, rc::Rc};

#[derive(Default)]
struct Control {
    reads: Cell<usize>,
    writes: Cell<usize>,
    fail_read: Cell<Option<usize>>,
    fail_write: Cell<Option<usize>>,
}
struct Domain { bytes: Vec<u8>, control: Rc<Control> }
// This owns the only writable byte provider. Cloned controls contain no bytes.
unsafe impl Memory for Domain {
    fn len(&self) -> u64 { self.bytes.len() as u64 }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.bytes.resize(usize::try_from(len).map_err(|_| Error::Bounds)?, 0);
        Ok(())
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).filter(|n| *n <= self.bytes.len()).ok_or(Error::Bounds)?;
        let next = self.control.reads.get() + 1;
        self.control.reads.set(next);
        if self.control.fail_read.get() == Some(next) {
            let prefix = out.len().min(8);
            out[..prefix].copy_from_slice(&self.bytes[start..start + prefix]);
            return Err(Error::Corrupt("injected copy read"));
        }
        out.copy_from_slice(&self.bytes[start..end]);
        Ok(())
    }
    fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).filter(|n| *n <= self.bytes.len()).ok_or(Error::Bounds)?;
        let next = self.control.writes.get() + 1;
        self.control.writes.set(next);
        if self.control.fail_write.get() == Some(next) {
            if !input.is_empty() { self.bytes[start] = input[0]; }
            return Err(Error::Corrupt("injected copy write"));
        }
        self.bytes[start..end].copy_from_slice(input);
        Ok(())
    }
}
fn config() -> WorkingSetConfig {
    WorkingSetConfig { segment_bytes: 512, max_segments: 1, retain_clean: true }
}
fn data() -> Vec<u8> { (0..24576usize).map(|i| ((i * 37 + 13) % 251) as u8).collect() }
fn world(bytes: Vec<u8>, control: Rc<Control>) -> WorkingSet<Domain> {
    WorkingSet::new(Domain { bytes, control }, config()).unwrap()
}
fn success_cases() {
    for active in [false, true] {
        for (source, target) in [(0, 1), (1, 0), (64, 128), (128, 64), (4095, 4100),
                                 (8192, 32), (32, 8192), (700, 700)] {
            for len in [0, 1, 4079, 4080, 4081, 8160, 8161] {
                let mut expected = data();
                expected.copy_within(source..source + len, target);
                let control = Rc::new(Control::default());
                let mut set = world(data(), control);
                if active { set.begin(true).unwrap(); }
                set.copy(source as u64, target as u64, len).unwrap();
                if active { set.finish().unwrap(); }
                assert!(set.into_memory().bytes == expected, "COPY_NATIVE_COMPLETE_IMAGE");
            }
        }
    }
    // The optimized one-resident path uses copy_within and flushes exact bytes.
    let mut expected = data(); expected.copy_within(32..132, 64);
    let control = Rc::new(Control::default()); let mut set = world(data(), control.clone());
    set.begin(true).unwrap(); set.copy(32, 64, 100).unwrap(); set.finish().unwrap();
    assert!(set.into_memory().bytes == expected, "COPY_NATIVE_ONE_RESIDENT_FAST_PATH");
    assert!(control.writes.get() == 1, "COPY_NATIVE_ONE_DIRTY_FLUSH");
}
fn rejection_cases() {
    let control = Rc::new(Control::default()); let before = data(); let mut set = world(before.clone(), control.clone());
    assert!(matches!(set.copy(u64::MAX, 0, 2), Err(Error::Bounds)));
    assert!(matches!(set.copy(24575, 0, 2), Err(Error::Bounds)));
    assert!(matches!(set.copy(0, 24575, 2), Err(Error::Bounds)));
    assert!(control.reads.get() == 0 && control.writes.get() == 0, "COPY_NATIVE_BOTH_RANGES_PRECEDE_IO");
    assert!(set.into_memory().bytes == before);

    let control = Rc::new(Control::default()); let mut set = world(data(), control.clone());
    set.begin(false).unwrap();
    assert!(matches!(set.copy(0, 1, 4), Err(Error::InvalidInput("read-only Hylix working set"))));
    assert!(matches!(set.copy(0, 0, 0), Err(Error::InvalidInput("read-only Hylix working set"))));
    assert!(control.reads.get() == 0 && control.writes.get() == 0);
    set.discard();
}
fn failure_cases() {
    let control = Rc::new(Control::default()); control.fail_read.set(Some(1));
    let before = data(); let mut set = world(before.clone(), control.clone());
    assert!(matches!(set.copy(0, 1, 5000), Err(Error::Corrupt("injected copy read"))));
    assert!(control.reads.get() == 1 && control.writes.get() == 0);
    assert!(set.into_memory().bytes == before, "COPY_NATIVE_FIRST_READ_REFUSAL_PRESERVES_IMAGE");

    let control = Rc::new(Control::default()); control.fail_read.set(Some(2));
    let mut set = world(data(), control.clone());
    let failed = catch_unwind(AssertUnwindSafe(|| set.copy(64, 128, 5000)));
    assert!(matches!(failed.as_ref().err().and_then(|p| p.downcast_ref::<Error>()), Some(Error::Corrupt("injected copy read"))),
            "COPY_NATIVE_LATE_READ_MUST_ABORT");
    assert!(control.reads.get() == 2 && control.writes.get() > 0);
    drop(set); // Native failed image is abandoned, never reused or flushed.

    let control = Rc::new(Control::default()); control.fail_write.set(Some(1));
    let mut set = world(data(), control.clone());
    let failed = catch_unwind(AssertUnwindSafe(|| set.copy(64, 128, 5000)));
    assert!(matches!(failed.as_ref().err().and_then(|p| p.downcast_ref::<Error>()), Some(Error::Corrupt("injected copy write"))),
            "COPY_NATIVE_PARTIAL_FIRST_WRITE_MUST_ABORT");
    assert!(control.reads.get() == 1 && control.writes.get() == 1);
    drop(set);
}
fn workspace_cases() {
    for count in 0..=4080 {
        let mut workspace = core::mem::MaybeUninit::new([0xa5u8; 4080]);
        let prefix = crate::workspace_prefix(&mut workspace, count);
        assert!(prefix.len() == count && prefix.iter().all(|v| *v == 0), "COPY_NATIVE_EXACT_INITIALIZED_PREFIX");
        // The input was fully initialized, so reading the untouched tail is valid.
        let image = unsafe { workspace.assume_init() };
        assert!(image[..count].iter().all(|v| *v == 0));
        assert!(image[count..].iter().all(|v| *v == 0xa5), "COPY_NATIVE_WORKSPACE_TAIL_FRAME");
    }
}
pub fn run() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !matches!(info.payload().downcast_ref::<Error>(), Some(Error::Corrupt("injected copy read" | "injected copy write"))) {
            original(info);
        }
    }));
    workspace_cases(); success_cases(); rejection_cases(); failure_cases();
    println!("ENGINE_COPY_NATIVE_OK");
}
