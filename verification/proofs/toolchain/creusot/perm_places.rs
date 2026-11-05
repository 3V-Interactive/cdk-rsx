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
#[trusted]
unsafe fn counted_marker(pointer: *const Header, calls: &mut usize) -> u64 {
    *calls += 1;
    unsafe { (*pointer).marker }
}
#[trusted]
unsafe fn counted_read(pointer: *const Header, index: usize, calls: &mut usize) -> u64 {
    *calls += 1;
    unsafe { (*pointer).words[index] }
}
#[trusted]
unsafe fn counted_mut_marker(pointer: *mut Header, calls: &mut usize) -> u64 {
    *calls += 1;
    unsafe { (*pointer).marker }
}
#[trusted]
unsafe fn counted_write(pointer: *mut Header, index: usize, value: u64, calls: &mut usize) {
    *calls += 1;
    unsafe { (*pointer).words[index] = value; }
}
#[trusted]
unsafe fn alias_index(pointer: *mut Header) -> usize {
    unsafe { (*pointer).marker = 9; }
    0
}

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

    #[erasure(super::counted_marker)]
    #[requires(*(**own).ward() == pointer && *calls < usize::MAX)]
    #[ensures(result == (**own).val().marker)]
    #[ensures((^calls)@ == (*calls)@ + 1)]
    unsafe fn checked_callee_ref_value(pointer: *const Header, calls: &mut usize,
        own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*({ *calls += 1; Perm::as_ref })(pointer, own)).marker }
    }

    #[erasure(super::counted_read)]
    #[requires(index < 8usize && *(**own).ward() == pointer && *calls < usize::MAX)]
    #[ensures(result == (**own).val().words@[index@])]
    #[ensures((^calls)@ == (*calls)@ + 1)]
    unsafe fn checked_callee_ref_place(pointer: *const Header, index: usize, calls: &mut usize,
        own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*({ *calls += 1; Perm::as_ref })(pointer, own)).words[index] }
    }

    #[erasure(super::counted_mut_marker)]
    #[requires(*(**own).ward() == pointer as *const Header && *calls < usize::MAX)]
    #[ensures(result == (**own).val().marker)]
    #[ensures((^calls)@ == (*calls)@ + 1)]
    #[ensures((^*own).ward() == (**own).ward())]
    #[ensures((^*own).val().words@ == (**own).val().words@)]
    #[ensures((^*own).val().marker == (**own).val().marker)]
    unsafe fn checked_callee_mut_value(pointer: *mut Header, calls: &mut usize,
        own: Ghost<&mut Perm<*const Header>>) -> u64 {
        unsafe { (*({ *calls += 1; Perm::as_mut })(pointer, own)).marker }
    }

    #[erasure(super::counted_write)]
    #[requires(index < 8usize && *(**own).ward() == pointer as *const Header && *calls < usize::MAX)]
    #[ensures((^calls)@ == (*calls)@ + 1)]
    #[ensures((^*own).ward() == (**own).ward())]
    #[ensures((^*own).val().words@ == (**own).val().words@.set(index@, value))]
    #[ensures((^*own).val().marker == (**own).val().marker)]
    unsafe fn checked_callee_mut_place(pointer: *mut Header, index: usize, value: u64, calls: &mut usize,
        own: Ghost<&mut Perm<*const Header>>) {
        unsafe { (*({ *calls += 1; Perm::as_mut })(pointer, own)).words[index] = value; }
    }

    // The alias control uses this checked helper and its real permission loan.
    #[erasure(super::alias_index)]
    #[requires(*(**own).ward() == pointer as *const Header)]
    #[ensures(result == 0usize && (^*own).ward() == (**own).ward())]
    #[ensures((^*own).val().marker == 9u64)]
    #[ensures((^*own).val().words@ == (**own).val().words@)]
    pub(super) unsafe fn checked_alias_index(pointer: *mut Header, own: Ghost<&mut Perm<*const Header>>) -> usize {
        unsafe { (*Perm::as_mut(pointer, own)).marker = 9; }
        0
    }

    fn callee_resource_client() {
        let (pointer, mut own) = Perm::new(Header { words: [0; 8], marker: 13 });
        let mut calls = 0;
        let shared = pointer as *const Header;
        let value = unsafe { checked_callee_ref_value(shared, &mut calls, ghost!(&*own)) };
        assert!(value == 13u64 && calls == 1usize);
        let value = unsafe { checked_callee_ref_place(shared, 0, &mut calls, ghost!(&*own)) };
        assert!(value == 0u64 && calls == 2usize);
        let value = unsafe { checked_callee_mut_value(pointer, &mut calls, ghost!(&mut *own)) };
        assert!(value == 13u64 && calls == 3usize);
        unsafe { checked_callee_mut_place(pointer, 0, 42, &mut calls, ghost!(&mut *own)); }
        assert!(calls == 4usize);
        let index = unsafe { checked_alias_index(pointer, ghost!(&mut *own)) };
        assert!(index == 0usize);
        let header = unsafe { Perm::to_box(pointer, own) };
        assert!(header.marker == 9u64 && header.words[0] == 42u64);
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

#[cfg(any())] // translation-only fixture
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
#[cfg(any())] // translation-only fixture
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
#[cfg(any())] // translation-only fixture
mod permission_translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::permission_counter)]
    unsafe fn checked_permission_counter(pointer: *const Header, calls: &mut usize,
        own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*Perm::as_ref(pointer, { *calls += 1; own })).words[0] }
    }
}

#[trusted]
unsafe fn quiet_read(pointer: *const Header, _calls: &mut usize) -> u64 {
    unsafe { (*pointer).words[0] }
}
#[trusted]
unsafe fn quiet_write(pointer: *mut Header, value: u64, _calls: &mut usize) {
    unsafe { (*pointer).words[0] = value; }
}
#[trusted]
fn trace_tag(trace: &mut usize, tag: usize) { *trace = *trace * 10 + tag; }
#[trusted]
unsafe fn ordered_callee_read(pointer: *const Header, trace: &mut usize) -> u64 {
    trace_tag(trace, 1);
    trace_tag(trace, 2);
    unsafe { (*pointer).marker }
}
#[trusted]
unsafe fn ordered_callee_write(pointer: *mut Header, value: u64, trace: &mut usize) {
    trace_tag(trace, 1);
    trace_tag(trace, 2);
    unsafe { (*pointer).words[0] = value; }
}
#[trusted]
unsafe fn alias_sequence(pointer: *mut Header) {
    unsafe {
        let index = alias_index(pointer);
        (*pointer).words[index] = 7;
    }
}

#[cfg(any())] // translation-only fixture
mod callee_translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::quiet_read)]
    unsafe fn checked_quiet_ref(pointer: *const Header, calls: &mut usize,
        own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*Perm::as_ref(pointer, own)).words[0] }
    }
    #[requires(false)]
    #[erasure(super::quiet_write)]
    unsafe fn checked_quiet_mut(pointer: *mut Header, value: u64, calls: &mut usize,
        own: Ghost<&mut Perm<*const Header>>) {
        unsafe { (*Perm::as_mut(pointer, own)).words[0] = value; }
    }
    #[requires(false)]
    #[erasure(super::ordered_callee_read)]
    unsafe fn checked_callee_ref_order(pointer: *const Header, trace: &mut usize,
        own: Ghost<&Perm<*const Header>>) -> u64 {
        unsafe { (*({ trace_tag(trace, 1); Perm::as_ref })(pointer, { trace_tag(trace, 2); own })).marker }
    }
    #[requires(false)]
    #[erasure(super::ordered_callee_write)]
    unsafe fn checked_callee_mut_order(pointer: *mut Header, value: u64, trace: &mut usize,
        own: Ghost<&mut Perm<*const Header>>) {
        unsafe { (*({ trace_tag(trace, 1); Perm::as_mut })(pointer, { trace_tag(trace, 2); own })).words[0] = value; }
    }
}

#[cfg(any())] // translation-only fixture
mod alias_translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::alias_sequence)]
    unsafe fn checked_alias_sequence(pointer: *mut Header, mut own: Ghost<&mut Perm<*const Header>>) {
        unsafe {
            let index = proof::checked_alias_index(pointer, ghost!(&mut **own));
            (*Perm::as_mut(pointer, ghost!(&mut **own))).words[index] = 7;
        }
    }
}
