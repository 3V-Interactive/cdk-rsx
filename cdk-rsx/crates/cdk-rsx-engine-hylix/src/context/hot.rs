//! Only the synchronous context header occupies its platform-owned partition.
//! Providers, decoded records and segment-cache payloads keep their owners.
use super::Active;
use cdk_rsx_platform::profile;
use std::{
    cell::{Cell, RefCell, UnsafeCell},
    marker::PhantomData,
    mem::{MaybeUninit, align_of, size_of},
};

pub(super) struct Control {
    active: RefCell<Option<Active>>,
    next_epoch: Cell<u64>,
    epoch: Cell<u64>,
    loans: Cell<usize>,
    quarantined: Cell<bool>,
}
impl Control {
    const fn new() -> Self {
        Self {
            active: RefCell::new(None),
            next_epoch: Cell::new(0),
            epoch: Cell::new(0),
            loans: Cell::new(0),
            quarantined: Cell::new(false),
        }
    }
}
#[repr(C)]
struct Storage {
    initialized: Cell<u8>,
    value: UnsafeCell<MaybeUninit<Control>>,
}
const _: () = {
    assert!(size_of::<Storage>() <= profile::HOT_HYLIX_BYTES);
    assert!(align_of::<Storage>() <= profile::HOT_CONTROL_ALIGNMENT);
    assert!(profile::HOT_HYLIX_BASE.is_multiple_of(align_of::<Storage>()));
};
fn control() -> &'static Control {
    // SAFETY: the platform const intervals exclude executor/root headers and
    // prepare excludes linker data/stack and zeros this entire range before
    // Rust starts. Storage is valid in zeros. Wasm is single-threaded; the pure
    // const constructor cannot reenter and publishes only after a full write.
    // The header stays pinned for the executable lifetime. Active pointers are
    // still scoped by enter/Reset and provider guards; no payload owner moves
    // here. Old-code teardown drains these scopes before checked KEEP/startup.
    let storage = unsafe { &*(profile::HOT_HYLIX_BASE as *const Storage) };
    if storage.initialized.get() == 0 {
        unsafe { (*storage.value.get()).write(Control::new()) };
        storage.initialized.set(1);
    }
    unsafe { (&*storage.value.get()).assume_init_ref() }
}
pub(super) trait Field: 'static {
    type Value;
    fn get(control: &Control) -> &Self::Value;
}
pub(super) struct Key<F>(PhantomData<fn() -> F>);
impl<F: Field> Key<F> {
    pub(super) fn with<R>(&self, f: impl FnOnce(&F::Value) -> R) -> R {
        f(F::get(control()))
    }
}
impl<F, T: Copy> Key<F>
where
    F: Field<Value = Cell<T>>,
{
    pub(super) fn get(&self) -> T {
        self.with(Cell::get)
    }
    pub(super) fn set(&self, value: T) {
        self.with(|cell| cell.set(value));
    }
}
macro_rules! key {
    ($name:ident, $projection:ident, $field:ident, $value:ty) => {
        pub(super) struct $projection;
        impl Field for $projection {
            type Value = $value;
            fn get(control: &Control) -> &Self::Value {
                &control.$field
            }
        }
        pub(super) static $name: Key<$projection> = Key(PhantomData);
    };
}
key!(ACTIVE, ActiveField, active, RefCell<Option<Active>>);
key!(NEXT_EPOCH, NextEpoch, next_epoch, Cell<u64>);
key!(EPOCH, Epoch, epoch, Cell<u64>);
key!(LOANS, Loans, loans, Cell<usize>);
key!(QUARANTINED, Quarantined, quarantined, Cell<bool>);
