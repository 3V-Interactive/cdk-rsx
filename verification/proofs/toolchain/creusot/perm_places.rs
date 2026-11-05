//! Immediate permission reborrows: source linkage, not an allocator ownership proof.
use creusot_std::{ghost::Perm, prelude::*};
struct Header { words: [u64; 8], marker: u64 }

#[trusted]
unsafe fn read(pointer: *const Header, index: usize) -> u64 { unsafe { (*pointer).words[index] } }
#[trusted]
unsafe fn write(pointer: *mut Header, index: usize, value: u64) { unsafe { (*pointer).words[index] = value; } }
#[trusted]
unsafe fn combine(pointer: *mut Header, index: usize, value: u64) { unsafe { (*pointer).words[index] |= value; } }
#[trusted]
unsafe fn marker(pointer: *const Header) -> u64 { unsafe { (*pointer).marker } }

mod proof {
    use super::*;
    #[erasure(super::read)]
    #[requires(index < 8usize && *(**own).ward() == pointer)]
    #[ensures(result == (**own).val().words@[index@])]
    unsafe fn checked_read(pointer: *const Header, index: usize, own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*Perm::as_ref(pointer, own)).words[index] }
    }
    #[erasure(super::write)]
    #[requires(index < 8usize && *(**own).ward() == pointer as *const Header)]
    #[ensures((^*own).ward() == (**own).ward())]
    #[ensures((^*own).val().words@ == (**own).val().words@.set(index@, value))]
    #[ensures((^*own).val().marker == (**own).val().marker)]
    unsafe fn checked_write(pointer: *mut Header, index: usize, value: u64, own: Ghost<&mut Perm<*const Header>>) {
        unsafe { (*Perm::as_mut(pointer, own)).words[index] = value; }
    }
    #[erasure(super::combine)]
    #[requires(index < 8usize && *(**own).ward() == pointer as *const Header)]
    #[ensures((^*own).ward() == (**own).ward())]
    #[ensures((^*own).val().words@[index@] == (**own).val().words@[index@] | value)]
    #[ensures(forall<j: usize> j < 8usize && j != index ==> (^*own).val().words@[j@] == (**own).val().words@[j@])]
    #[ensures((^*own).val().marker == (**own).val().marker)]
    unsafe fn checked_combine(pointer: *mut Header, index: usize, value: u64, own: Ghost<&mut Perm<*const Header>>) {
        unsafe { (*Perm::as_mut(pointer, own)).words[index] |= value; }
    }
    #[erasure(super::marker)]
    #[requires(*(**own).ward() == pointer)]
    #[ensures(result == (**own).val().marker)]
    unsafe fn checked_marker(pointer: *const Header, own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*Perm::as_ref(pointer, own)).marker }
    }
}

#[trusted]
fn effect(pointer: *const Header, calls: &mut usize) -> *const Header { *calls += 1; pointer }
#[trusted]
unsafe fn effect_read(pointer: *const Header, calls: &mut usize) -> u64 {
    let observed = effect(pointer, calls);
    unsafe { (*observed).words[0] }
}
#[trusted]
unsafe fn bogus_as_ref<'a>(pointer: *const Header) -> &'a Header { unsafe { &*pointer } }
#[trusted]
unsafe fn escaping<'a>(pointer: *const Header) -> &'a Header { unsafe { &*pointer } }

mod translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::effect_read)]
    unsafe fn checked_effect(pointer: *const Header, calls: &mut usize, own: Ghost<&Perm<*const Header>>) -> u64 {
        let observed = effect(pointer, calls);
        unsafe { (*Perm::as_ref(observed, own)).words[0] }
    }
    // Escaping reference creation is retained, using the original erasure rule.
    #[requires(false)]
    #[erasure(super::escaping)]
    unsafe fn checked_escaping<'a>(pointer: *const Header, own: Ghost<&'a Perm<*const Header>>) -> &'a Header {
        unsafe { Perm::as_ref(pointer, own) }
    }
}

#[trusted]
fn switch(pointer: &mut *mut Header, replacement: *mut Header, trace: &mut usize) -> usize {
    *trace += 1;
    *pointer = replacement;
    0
}
#[trusted]
unsafe fn immutable_index(pointer: *mut Header, replacement: *mut Header, trace: &mut usize, value: u64) {
    let mut cursor = pointer;
    unsafe { (*pointer).words[switch(&mut cursor, replacement, trace)] = value; }
}
#[trusted]
unsafe fn permission_after(mut pointer: *mut Header, replacement: *mut Header, index: usize, value: u64) {
    pointer = replacement;
    let selected = pointer;
    unsafe { (*selected).words[index] = value; }
}
mod capture_translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::immutable_index)]
    unsafe fn checked_immutable_index(pointer: *mut Header, replacement: *mut Header, trace: &mut usize, value: u64,
        own: Ghost<&mut Perm<*const Header>>) {
        let mut cursor = pointer;
        unsafe { (*Perm::as_mut(pointer, own)).words[switch(&mut cursor, replacement, trace)] = value; }
    }
    // This positive keeps the same mutation-before-dereference order as source.
    #[requires(false)]
    #[erasure(super::permission_after)]
    unsafe fn checked_permission_after(mut pointer: *mut Header, replacement: *mut Header, index: usize, value: u64,
        own: Ghost<&mut Perm<*const Header>>) {
        let returned = { pointer = replacement; own };
        let selected = pointer;
        unsafe { (*Perm::as_mut(selected, returned)).words[index] = value; }
    }
}

#[trusted]
unsafe fn permission_counter(pointer: *const Header, calls: &mut usize) -> u64 {
    *calls += 1;
    unsafe { (*pointer).words[0] }
}
mod permission_translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::permission_counter)]
    unsafe fn checked_permission_counter(pointer: *const Header, calls: &mut usize,
        own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*Perm::as_ref(pointer, { *calls += 1; own })).words[0] }
    }
}
