use std::{alloc::Global, cell::Cell};

struct PartialFailure { calls: Cell<usize>, changed: Cell<bool> }
impl Source for PartialFailure {
    fn len(&self) -> usize { 8 }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { Err(Error::Source) }
    fn copy_range_uninit<'a>(&self, _: usize, out: &'a mut [MaybeUninit<u8>]) -> Result<&'a mut [u8], Error> {
        self.calls.set(self.calls.get() + 1);
        if let Some(first) = out.first_mut() { first.write(93); self.changed.set(true); }
        Err(Error::Source)
    }
}
struct ForeignSource { calls: Cell<usize> }
impl Source for ForeignSource {
    fn len(&self) -> usize { 8 }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { Err(Error::Source) }
    fn copy_range_uninit<'a>(&self, _: usize, out: &'a mut [MaybeUninit<u8>]) -> Result<&'a mut [u8], Error> {
        self.calls.set(self.calls.get() + 1);
        // Safe source: return a fully initialized, live equal-length foreign span.
        // Leaking this small fixture allocation supplies its lifetime explicitly.
        Ok(Box::leak(vec![71; out.len()].into_boxed_slice()))
    }
}
struct ShortSource { calls: Cell<usize> }
impl Source for ShortSource {
    fn len(&self) -> usize { 8 }
    fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> { Err(Error::Source) }
    fn copy_range_uninit<'a>(&self, _: usize, out: &'a mut [MaybeUninit<u8>]) -> Result<&'a mut [u8], Error> {
        self.calls.set(self.calls.get() + 1);
        let length = out.len() - 1;
        for byte in &mut out[..length] { byte.write(37); }
        Ok(unsafe { out[..length].assume_init_mut() })
    }
}

