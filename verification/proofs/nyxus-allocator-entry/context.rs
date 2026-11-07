// Explicit local authority seam: complete actual HintedHeap methods execute,
// but this is not the production global lock/TLS/BTreeMap representation.
use super::*;
use crate::transient::{HintedHeap as Heap, PageSource, PAGE};
use core::{cell::UnsafeCell, sync::atomic::{AtomicPtr, Ordering}};
use std::alloc::Global;

struct Run { pointer: NonNull<u8>, layout: Layout, active: bool }
impl Run {
    fn retire_run(&mut self) {
        assert!(!self.active, "physical owner rejoins before fixture deallocation");
        unsafe { Global.deallocate(self.pointer, self.layout) };
    }
}
impl Drop for Run { fn drop(&mut self) { self.retire_run(); } }
struct Resources {
    runs: [Option<Run>; 4], calls: usize, returns: usize, refuse_after: usize,
}
impl Resources {
    fn new(refuse_after: usize) -> Self {
        Self { runs: [None, None, None, None], calls: 0, returns: 0, refuse_after }
    }
}
struct Pages<'a>(&'a mut Resources);
unsafe impl PageSource for Pages<'_> {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        self.0.calls += 1;
        if self.0.calls > self.0.refuse_after { return None; }
        let layout = Layout::from_size_align(count.checked_mul(PAGE)?, alignment.checked_mul(PAGE)?).ok()?;
        let pointer = Global.allocate(layout).ok()?.cast::<u8>();
        for slot in &mut self.0.runs {
            if slot.is_none() {
                *slot = Some(Run { pointer, layout, active: true });
                return Some(pointer);
            }
        }
        panic!("bounded fixture exhausted its four real physical owners");
    }
    unsafe fn release_pages(&mut self, pointer: NonNull<u8>, count: usize) {
        for slot in &mut self.0.runs {
            if let Some(run) = slot {
                if run.pointer == pointer {
                    assert!(run.active && run.layout.size() == count * PAGE,
                        "actual heap returns the exact issued live physical run");
                    run.active = false;
                    self.0.returns += 1;
                    return;
                }
            }
        }
        panic!("actual heap returned an unissued physical owner");
    }
}
pub(super) struct State { heap: Heap, runs: Resources, priority: crate::allocation::WritePriority }
impl State {
    pub(super) fn new(refuse_after: usize) -> Self {
        Self { heap: Heap::empty(), runs: Resources::new(refuse_after), priority: crate::allocation::WritePriority::MIXED }
    }
}
static ACTIVE: AtomicPtr<State> = AtomicPtr::new(ptr::null_mut());
pub(super) fn inactive() -> bool { ACTIVE.load(Ordering::SeqCst).is_null() }

pub(super) struct Scope<'a> { owner: &'a UnsafeCell<State> }
impl<'a> Scope<'a> {
    pub(super) fn install(owner: &'a mut UnsafeCell<State>) -> Self {
        assert!(ACTIVE.compare_exchange(ptr::null_mut(), owner.get(), Ordering::SeqCst, Ordering::SeqCst).is_ok(),
            "one actual context owner");
        Self { owner }
    }
    pub(super) fn counts(&self) -> (usize, usize) {
        let state = unsafe { &*self.owner.get() };
        (state.runs.calls, state.runs.returns)
    }
    pub(super) fn allocate(&self, layout: Layout, zeroed: bool) -> Owned<'_, 'a> {
        let pointer = if zeroed { Nyxus.allocate_zeroed(layout) } else { Nyxus.allocate(layout) }.unwrap().cast::<u8>();
        Owned { pointer, layout, scope: self }
    }
}
impl Scope<'_> {
    fn leave(&mut self) {
        assert!(ACTIVE.swap(ptr::null_mut(), Ordering::SeqCst) == self.owner.get());
        assert!(unsafe { &*self.owner.get() }.runs.runs.iter().all(|run| run.as_ref().is_none_or(|r| !r.active)),
            "no live allocation can escape its ultimate context owner");
    }
}
impl Drop for Scope<'_> { fn drop(&mut self) { self.leave(); } }
pub(super) struct Owned<'s, 'a> {
    pub(super) pointer: NonNull<u8>, pub(super) layout: Layout, scope: &'s Scope<'a>,
}
impl Owned<'_, '_> {
    pub(super) fn resize(mut self, new: Layout, zeroed: bool) -> Result<Self, Self> {
        let result = unsafe {
            if new.size() < self.layout.size() { Nyxus.shrink(self.pointer, self.layout, new) }
            else if zeroed { Nyxus.grow_zeroed(self.pointer, self.layout, new) }
            else { Nyxus.grow(self.pointer, self.layout, new) }
        };
        match result {
            Ok(pointer) => { self.pointer = pointer.cast(); self.layout = new; Ok(self) }
            Err(_) => Err(self),
        }
    }
}
impl Drop for Owned<'_, '_> {
    fn drop(&mut self) { unsafe { Nyxus.deallocate(self.pointer, self.layout) }; }
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let pointer = ACTIVE.load(Ordering::SeqCst);
    assert!(!pointer.is_null(), "actual operation has a live ultimate context owner");
    f(unsafe { &mut *pointer })
}
mod cdk_rsx_platform {
    pub(crate) mod allocation {
        pub(crate) fn allocation_priority() -> crate::allocation::WritePriority {
            super::super::with(|state| state.priority)
        }
    }
}
