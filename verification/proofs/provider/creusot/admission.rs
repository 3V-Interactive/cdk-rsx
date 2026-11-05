//! Actual native VecBacking count and a proof-side split byte-loan producer.
//! This does not construct the existing aligned u64 PhysicalState.
use super::*;
use creusot_std::{ghost::Perm, logic::Seq, prelude::*};

pub struct NativeBytes<'a> {
    pages: usize,
    root: &'a mut [u8],
    controls: &'a mut [u8],
    payload: &'a mut [u8],
}

#[logic(prophetic, open(self))]
fn final_image(resource: NativeBytes) -> Seq<u8> {
    pearlite! { (^resource.root)@.concat((^resource.controls)@).concat((^resource.payload)@) }
}

#[logic(open(self))]
fn admissible(bytes: Seq<u8>) -> bool {
    pearlite! { bytes.len() >= page_pool::PAGE_BYTES@ && bytes.len() % page_pool::PAGE_BYTES@ == 0 }
}

#[logic(open(self))]
fn admitted(resource: NativeBytes) -> bool {
    pearlite! {
        1usize <= resource.pages
        && resource.root@.len() == page_pool::ROOT_BYTES@
        && resource.controls@.len() == page_pool::PAGE_BYTES@ - page_pool::ROOT_BYTES@
        && resource.payload@.len() == resource.pages@ * page_pool::PAGE_BYTES@ - page_pool::PAGE_BYTES@
    }
}

impl VecBacking<'_> {
    #[erasure(<VecBacking<'_> as page_pool::Backing>::pages)]
    #[check(terminates)]
    #[ensures(result@ == self.0@.len() / page_pool::PAGE_BYTES@)]
    pub fn pages_proof(&self) -> usize {
        self.0.len() / page_pool::PAGE_BYTES
    }
}

#[ensures((result != None) == admissible(backing.0@))]
#[ensures(^(^backing).0 == ^backing.0)]
#[ensures(match result {
    None => (^backing).0@ == backing.0@,
    Some(resource) => admitted(resource)
        && resource.pages@ == backing.0@.len() / page_pool::PAGE_BYTES@
        && resource.root@ == backing.0@.subsequence(0, page_pool::ROOT_BYTES@)
        && resource.controls@ == backing.0@.subsequence(page_pool::ROOT_BYTES@, page_pool::PAGE_BYTES@)
        && resource.payload@ == backing.0@.subsequence(page_pool::PAGE_BYTES@, backing.0@.len())
        && (^backing).0@ == final_image(resource),
})]
pub fn admit<'a>(backing: &'a mut VecBacking<'_>) -> Option<NativeBytes<'a>> {
    let pages = backing.pages_proof();
    if pages == 0 || backing.0.len() % page_pool::PAGE_BYTES != 0 {
        return None;
    }
    let bytes: &mut [u8] = &mut **backing.0;
    let (root, rest) = bytes.split_at_mut(page_pool::ROOT_BYTES);
    let (controls, payload) = rest.split_at_mut(page_pool::PAGE_BYTES - page_pool::ROOT_BYTES);
    Some(NativeBytes { pages, root, controls, payload })
}

#[requires(admitted(*resource))]
#[ensures(admitted(^resource))]
#[ensures((^resource).pages == resource.pages)]
#[ensures((^resource).root@ == resource.root@)]
#[ensures((^resource).payload@ == resource.payload@)]
#[ensures((^resource).controls@.len() == resource.controls@.len())]
#[ensures((^resource).controls@[0] == value)]
#[ensures(forall<i> 1 <= i && i < resource.controls@.len() ==> (^resource).controls@[i] == resource.controls@[i])]
#[ensures(final_image(^resource) == final_image(*resource))]
pub fn write_control_while_root_loaned(resource: &mut NativeBytes, value: u8) {
    let original_root = snapshot!(resource.root@);
    let (root_pointer, root_permission) = Perm::from_ref(&*resource.root);
    resource.controls[0] = value;
    let root = unsafe { Perm::as_ref(root_pointer, root_permission) };
    proof_assert!(root@ == *original_root);
}

pub fn one_page_witness() {
    let mut bytes = creusot_std::vec![0xa5u8; page_pool::PAGE_BYTES];
    {
        let mut backing = VecBacking(&mut bytes);
        let mut resource = admit(&mut backing).unwrap();
        proof_assert!(admitted(resource));
        proof_assert!(resource.pages == 1usize);
        proof_assert!(resource.payload@.len() == 0);
        proof_assert!(resource.root@[0] == 0xa5u8);
        write_control_while_root_loaned(&mut resource, 0x5au8);
        proof_assert!(resource.root@[0] == 0xa5u8);
    }
    assert!(bytes[0] == 0xa5u8);
    assert!(bytes[page_pool::ROOT_BYTES] == 0x5au8);
}

pub fn empty_witness() {
    let mut bytes = Vec::<u8>::new();
    let mut backing = VecBacking(&mut bytes);
    assert!(admit(&mut backing).is_none());
}

pub fn partial_page_witness() {
    let mut bytes = creusot_std::vec![0xa5u8; page_pool::PAGE_BYTES + 1];
    {
        let mut backing = VecBacking(&mut bytes);
        assert!(backing.pages_proof() == 1);
        assert!(admit(&mut backing).is_none());
    }
    assert!(bytes[page_pool::PAGE_BYTES] == 0xa5u8);
}

pub fn two_page_witness() {
    let mut bytes = creusot_std::vec![0x33u8; page_pool::PAGE_BYTES * 2];
    {
        let mut backing = VecBacking(&mut bytes);
        let mut resource = admit(&mut backing).unwrap();
        proof_assert!(resource.pages == 2usize);
        proof_assert!(resource.payload@.len() == page_pool::PAGE_BYTES@);
        write_control_while_root_loaned(&mut resource, 0x5au8);
        proof_assert!(resource.payload@[0] == 0x33u8);
    }
    assert!(bytes[0] == 0x33u8);
    assert!(bytes[page_pool::ROOT_BYTES] == 0x5au8);
    assert!(bytes[page_pool::PAGE_BYTES] == 0x33u8);
}
