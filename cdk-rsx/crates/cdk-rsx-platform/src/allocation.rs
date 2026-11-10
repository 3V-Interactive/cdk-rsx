//! Optional placement intent for future small Nyxus allocations, never access rights.
use core::cell::Cell;

/// Lower values expect more writes; higher values expect mostly reads.
/// The allocator coarsens these values into a small number of placement bands.
/// This is neither a lifetime promise nor a restriction on later mutation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub struct WritePriority(pub u8);

impl Default for WritePriority {
    fn default() -> Self {
        Self::MIXED
    }
}

impl WritePriority {
    pub const WRITE_HOT: Self = Self(0);
    pub const MIXED: Self = Self(128);
    pub const READ_MOSTLY: Self = Self(255);

    pub(crate) const fn band(self) -> usize {
        if self.0 < 85 {
            0
        } else if self.0 < 171 {
            1
        } else {
            2
        }
    }

    pub(crate) const fn from_band(band: usize) -> Self {
        [Self::WRITE_HOT, Self::MIXED, Self::READ_MOSTLY][band]
    }
}

pub(crate) fn selected<T>(
    selection: &Cell<WritePriority>,
    priority: WritePriority,
    f: impl FnOnce() -> T,
) -> T {
    struct Restore<'a>(&'a Cell<WritePriority>, WritePriority);
    impl Drop for Restore<'_> {
        fn drop(&mut self) {
            self.0.set(self.1);
        }
    }
    let _restore = Restore(selection, selection.replace(priority));
    f()
}

#[cfg(not(target_family = "wasm"))]
std::thread_local! {
    static PRIORITY: Cell<WritePriority> = const { Cell::new(WritePriority::MIXED) };
}

/// Run synchronous Nyxus allocation work with optional placement intent.
/// Ordinary Global allocation ignores this hint and keeps its existing policy.
/// Owned results may escape. The private restoration guard cannot escape this
/// call. A returned future is polled after restoration and inherits no priority.
/// Enter this only when allocating/growing; existing-buffer reads need no scope.
pub fn with_allocation_priority<T>(priority: WritePriority, f: impl FnOnce() -> T) -> T {
    #[cfg(target_family = "wasm")]
    {
        crate::wasm::with_allocation_priority(priority, f)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        PRIORITY.with(|selection| selected(selection, priority, f))
    }
}

#[doc(hidden)]
pub fn allocation_priority() -> WritePriority {
    #[cfg(target_family = "wasm")]
    {
        crate::wasm::allocation_priority()
    }
    #[cfg(not(target_family = "wasm"))]
    {
        PRIORITY.with(Cell::get)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priorities_nest_restore_on_unwind_and_do_not_follow_owned_results() {
        assert_eq!(allocation_priority(), WritePriority::MIXED);
        let escaped = with_allocation_priority(WritePriority(17), || {
            assert_eq!(allocation_priority(), WritePriority(17));
            with_allocation_priority(WritePriority(231), || {
                assert_eq!(allocation_priority(), WritePriority(231));
            });
            assert_eq!(allocation_priority(), WritePriority(17));
            Box::new(42)
        });
        assert_eq!(allocation_priority(), WritePriority::MIXED);
        assert_eq!(*escaped, 42);
        let mut deferred = Box::pin(with_allocation_priority(
            WritePriority::WRITE_HOT,
            || async { allocation_priority() },
        ));
        let mut cx = core::task::Context::from_waker(core::task::Waker::noop());
        assert_eq!(
            core::future::Future::poll(deferred.as_mut(), &mut cx),
            core::task::Poll::Ready(WritePriority::MIXED)
        );
        let _ = std::panic::catch_unwind(|| {
            with_allocation_priority(WritePriority(255), || panic!("scope"))
        });
        assert_eq!(allocation_priority(), WritePriority::MIXED);
        std::thread::spawn(|| assert_eq!(allocation_priority(), WritePriority::MIXED))
            .join()
            .unwrap();
    }

    #[test]
    fn all_numeric_priorities_map_to_at_most_three_monotone_bands() {
        let mut previous = 0;
        for value in 0..=255 {
            let band = WritePriority(value).band();
            assert!(band < 3 && band >= previous);
            previous = band;
            assert_eq!(WritePriority::from_band(band).band(), band);
        }
    }
}
