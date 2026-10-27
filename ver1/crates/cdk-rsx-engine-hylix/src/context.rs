use crate::{Error, Result, Storage};
#[cfg(not(target_family = "wasm"))]
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy)]
enum Active {
    Read(*const dyn Storage),
    Write(*mut dyn Storage),
}
#[cfg(not(target_family = "wasm"))]
thread_local! {
    static ACTIVE: RefCell<Option<Active>> = const { RefCell::new(None) };
    // Separate from ACTIVE: a collection can acquire a short guard while its
    // explicit retirement already holds with_storage's exclusive byte loan.
    static NEXT_EPOCH: Cell<u64> = const { Cell::new(0) };
    static EPOCH: Cell<u64> = const { Cell::new(0) };
    static LOANS: Cell<usize> = const { Cell::new(0) };
    // IC rollback restores this flag with the entire message. A native host
    // must restore its complete image before explicitly clearing quarantine.
    static QUARANTINED: Cell<bool> = const { Cell::new(false) };
}
#[cfg(target_family = "wasm")]
mod hot;
#[cfg(target_family = "wasm")]
use hot::{ACTIVE, EPOCH, LOANS, NEXT_EPOCH, QUARANTINED};

/// Identity of this synchronous Hylix frame, distinct even when two providers
/// allocate identical offsets and generations. No provider borrow is granted.
pub fn context_id() -> Result<u64> {
    let epoch = EPOCH.get();
    if epoch == 0 {
        Err(Error::InvalidInput("no Hylix context"))
    } else {
        Ok(epoch)
    }
}

/// Check that all collection guards ended before a Store frame publishes its
/// buffered module records. This grants no provider borrow or allocation pin.
#[doc(hidden)]
pub fn check_no_loans() -> Result<()> {
    if LOANS.get() == 0 {
        Ok(())
    } else {
        Err(Error::InvalidInput(
            "Hylix context has live collection guards",
        ))
    }
}

/// One collection guard in the current Hylix frame. The token carries no
/// stable pointer, owning edge or entry registry. A forgotten or escaping token
/// rejects frame finalization before the caller can receive its result.
#[must_use = "a collection guard must retain its Hylix context loan"]
pub struct ContextLoan {
    epoch: u64,
    // The capability and its TLS counter belong to this thread.
    _local: std::marker::PhantomData<std::rc::Rc<()>>,
}
impl ContextLoan {
    pub fn new() -> Result<Self> {
        let epoch = context_id()?;
        LOANS.set(LOANS.get().checked_add(1).ok_or(Error::Overflow)?);
        Ok(Self {
            epoch,
            _local: std::marker::PhantomData,
        })
    }
    pub fn context_id(&self) -> u64 {
        self.epoch
    }
    /// Check before publishing a decoded edit. A guard from an aborted frame
    /// cannot write into another provider or a later frame of the same one.
    pub fn check(&self) -> Result<()> {
        if EPOCH.get() == self.epoch {
            Ok(())
        } else {
            Err(Error::InvalidInput("stale Hylix collection guard"))
        }
    }
}
impl Drop for ContextLoan {
    fn drop(&mut self) {
        if EPOCH.get() == self.epoch {
            LOANS.set(LOANS.get().checked_sub(1).expect("Hylix context loan"));
        }
    }
}

/// Restore native test-host access after an aborted frame. No production Wasm
/// bypass exists: the IC owns rollback of both stable bytes and transient TLS.
///
/// # Safety
/// The host must first restore the complete provider image and its dependent
/// native state. Every guard from the aborted frame must remain invalid. This
/// function is never a way to recover from a partially committed mutation.
#[cfg(not(target_family = "wasm"))]
pub unsafe fn reset_context_after_rollback() -> Result<()> {
    if EPOCH.get() != 0 {
        return Err(Error::InvalidInput("Hylix context still active"));
    }
    QUARANTINED.set(false);
    Ok(())
}

struct Reset;
impl Drop for Reset {
    fn drop(&mut self) {
        if LOANS.get() != 0 {
            QUARANTINED.set(true);
        }
        // This frame is over, including on unwinding. Quarantine prevents any
        // fresh frame from treating a forgotten live guard as a successful end.
        EPOCH.set(0);
        LOANS.set(0);
        ACTIVE.with(|active| *active.borrow_mut() = None);
    }
}
fn enter<R>(active: Active, f: impl FnOnce() -> Result<R>) -> Result<R> {
    if QUARANTINED.get() {
        return Err(Error::InvalidInput("Hylix context requires host rollback"));
    }
    ACTIVE.with(|slot| {
        let mut slot = slot
            .try_borrow_mut()
            .map_err(|_| Error::InvalidInput("Hylix context borrowed"))?;
        if slot.is_some() {
            return Err(Error::InvalidInput("Hylix context already active"));
        }
        *slot = Some(active);
        Ok(())
    })?;
    let epoch = NEXT_EPOCH.get().checked_add(1).ok_or_else(|| {
        ACTIVE.with(|slot| *slot.borrow_mut() = None);
        Error::Overflow
    })?;
    NEXT_EPOCH.set(epoch);
    EPOCH.set(epoch);
    let _reset = Reset;
    let result = f();
    if LOANS.get() != 0 {
        QUARANTINED.set(true);
        // Do not return R: it may contain the escaped guard itself. During this
        // unwind its destructor may still release its matching current token.
        // The Wasm executor's trap hook renders string payloads; keep the
        // native typed payload for test-host rollback assertions.
        #[cfg(target_family = "wasm")]
        panic!("Hylix context has live collection guards");
        #[cfg(not(target_family = "wasm"))]
        std::panic::panic_any(Error::InvalidInput(
            "Hylix context has live collection guards",
        ));
    }
    result
}

/// Discard on unwind; successful updates finish before disarming this guard.
/// This stores no reference that could alias the exclusive operation capability.
struct WorkingFrame {
    provider: *const dyn Storage,
    complete: bool,
}
impl Drop for WorkingFrame {
    fn drop(&mut self) {
        // SAFETY: using/using_read keep the provider alive through this guard;
        // all context operations and their borrowed views have ended first.
        if !self.complete {
            unsafe {
                (&*self.provider).frame_discard();
            }
        }
    }
}

/// Lend one Store-owned provider for a synchronous frame, then flush only after
/// Store has completed its normal owner retirement and module publication.
pub fn using<R>(storage: &mut dyn Storage, f: impl FnOnce() -> Result<R>) -> Result<R> {
    storage.frame_begin(true)?;
    // SAFETY: both guards are local and end before the provider borrow ends.
    let pointer: *mut (dyn Storage + 'static) =
        unsafe { std::mem::transmute(storage as *mut dyn Storage) };
    let mut working = WorkingFrame {
        provider: pointer,
        complete: false,
    };
    let result = enter(Active::Write(pointer), f);
    // Ordinary returned errors finalize exactly as ordinary successful calls do.
    // Store may already have changed retained ownership. A provider publication
    // failure must abort, rather than returning into a call that could commit it.
    storage
        .frame_finish()
        .unwrap_or_else(|error| panic!("Hylix frame finalization: {error:?}"));
    working.complete = true;
    result
}
pub fn using_read<R>(storage: &dyn Storage, f: impl FnOnce() -> Result<R>) -> Result<R> {
    storage.frame_begin(false)?;
    // SAFETY: same scoped erasure; this frame can never publish stable writes.
    let pointer: *const (dyn Storage + 'static) =
        unsafe { std::mem::transmute(storage as *const dyn Storage) };
    let _working = WorkingFrame {
        provider: pointer,
        complete: false,
    };
    // A query may reuse coherent clean update buffers, but never publishes or
    // leaves newly populated Global buffers attached after this read frame.
    enter(Active::Read(pointer), f)
}

/// A short exclusive operation. Reentrant storage access fails before another
/// reference is made; collection code must release it before invoking callbacks.
pub fn with_storage<R>(f: impl for<'a> FnOnce(&'a mut dyn Storage) -> Result<R>) -> Result<R> {
    ACTIVE.with(|active| {
        let slot = active
            .try_borrow_mut()
            .map_err(|_| Error::InvalidInput("Hylix context borrowed"))?;
        match *slot {
            Some(Active::Write(pointer)) => {
                // SAFETY: using owns the exclusive provider borrow and this
                // RefCell guard excludes all concurrent/reentrant loans.
                unsafe { f(&mut *pointer) }
            }
            Some(Active::Read(_)) => Err(Error::InvalidInput("read-only Hylix context")),
            None => Err(Error::InvalidInput("no Hylix context")),
        }
    })
}
pub fn with_storage_read<R>(f: impl for<'a> FnOnce(&'a dyn Storage) -> Result<R>) -> Result<R> {
    ACTIVE.with(|active| {
        let slot = active
            .try_borrow()
            .map_err(|_| Error::InvalidInput("Hylix context borrowed"))?;
        let pointer = match *slot {
            Some(Active::Read(pointer)) => pointer,
            Some(Active::Write(pointer)) => pointer as *const dyn Storage,
            None => return Err(Error::InvalidInput("no Hylix context")),
        };
        // SAFETY: the active scope pins its provider; shared RefCell loans
        // exclude a mutable operation for this callback's complete lifetime.
        unsafe { f(&*pointer) }
    })
}
