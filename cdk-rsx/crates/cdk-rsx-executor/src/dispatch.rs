//! One transient dispatch switch shared by calls and the SDK timer driver.
use std::cell::Cell;

thread_local! {
    static PAUSED: Cell<bool> = const { Cell::new(false) };
}

pub fn is_paused() -> bool {
    PAUSED.get()
}

pub fn set_paused(paused: bool) -> bool {
    PAUSED.replace(paused) != paused
}
