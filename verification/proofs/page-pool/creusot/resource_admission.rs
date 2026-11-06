//! Construct the metadata resource from an actual exclusive byte image.
//! Byte permissions support production unaligned access; no typed-u64 cast occurs.
use super::*;
use super::super::super::borrowed_backing::BorrowedBacking;

unsafe impl ResourceBacking for BorrowedBacking<'_> {
    #[logic(open(super))]
    fn resource_base(self) -> *mut u8 { self.base }
    #[logic(open(super))]
    fn resource_pages(self) -> usize { self.pages }
    #[logic(open(super))]
    fn resource_payload(self) -> Seq<u8> { pearlite! { self.payload@ } }
    #[logic(prophetic, open(super))]
    fn resource_end(self) -> Seq<u8> { pearlite! { (^self.payload)@ } }
}

impl BorrowedBacking<'_> {
    #[erasure(<BorrowedBacking<'_> as Backing>::pages)]
    #[check(terminates)]
    #[ensures(result == self.pages && result == backing_pages(*self))]
    pub(super) fn page_observation(&self) -> usize { self.pages }

    #[erasure(<BorrowedBacking<'_> as Backing>::control_ptr)]
    #[check(terminates)]
    #[ensures(result == self.base && result == backing_key(*self))]
    pub(super) fn base_observation(&self) -> *mut u8 { self.base }

    #[erasure(<BorrowedBacking<'_> as Backing>::grow_to)]
    #[check(terminates)]
    #[ensures(self.base == (^self).base && self.pages == (^self).pages)]
    #[ensures((^self).payload@ == self.payload@)]
    #[ensures(^(^self).payload == ^self.payload)]
    #[ensures(result == (pages <= self.pages))]
    pub(super) fn fixed_growth(&mut self, pages: usize) -> bool { pages <= self.pages }
}

#[check(ghost)]
#[requires(physical_bound(*backing, **state) && wrong_pages != backing.pages)]
#[ensures(!(physical_key(**state) == backing_key(*backing)
    && page_count(**state) == wrong_pages))]
fn receiver_count_is_required(backing: &BorrowedBacking, state: Ghost<&PhysicalState>, wrong_pages: usize) {}


#[logic(open)]
fn image_admissible(image: Seq<u8>) -> bool {
    pearlite! { PAGE_BYTES@ <= image.len() && image.len() % PAGE_BYTES@ == 0 }
}

#[check(ghost)]
#[requires(super::super::initialize::header_format(*before, config,
    super::super::initialize::protected_run(config), pages))]
#[requires(well_sized(*after))]
#[requires(forall<i> 0 <= i && i < before.len()
    && !(HEADER_OFFSET@ / 8 <= i && i < HEADER_OFFSET@ / 8 + 2)
    && !(OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8) ==> after[i] == before[i])]
#[ensures(word_at(*after, HEADER_OFFSET, 2usize) == 0u64)]
#[ensures(word_at(*after, HEADER_OFFSET, 3usize) == !0u64)]
fn installation_frame(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>,
    config: Config, pages: usize) {
    proof_assert!(before[(HEADER_OFFSET + 16usize)@ / 8] == 0u64);
    proof_assert!(before[(HEADER_OFFSET + 24usize)@ / 8] == !0u64);
    proof_assert!(after[(HEADER_OFFSET + 16usize)@ / 8] == before[(HEADER_OFFSET + 16usize)@ / 8]);
    proof_assert!(after[(HEADER_OFFSET + 24usize)@ / 8] == before[(HEADER_OFFSET + 24usize)@ / 8]);
}

#[requires(image_admissible(image@))]
#[requires(image@.len() / PAGE_BYTES@ <= MAX_PAGES@)]
#[requires(!clear_one || 2 * PAGE_BYTES@ <= image@.len())]
#[ensures(result == Ok(()))]
#[ensures((^image)@.len() == image@.len())]
#[ensures((^image)@.subsequence(0, ROOT_BYTES@) == image@.subsequence(0, ROOT_BYTES@))]
#[ensures(forall<i> PAGE_BYTES@ <= i && i < image@.len() ==> (^image)@[i] ==
    if clear_one && i < 2 * PAGE_BYTES@ { 0u8 } else { image@[i] })]
#[ensures(decode_word((^image)@, (HEADER_OFFSET + 16usize)@) == 1u64)]
#[ensures(decode_word((^image)@, (HEADER_OFFSET + 24usize)@) == !1u64)]
pub(super) fn initialize_and_install_borrowed_image(image: &mut [u8], clear_one: bool) -> Result<(), PoolError> {
    let original = snapshot!(image@);
    let (result, final_metadata) = {
        let pages = image.len() / PAGE_BYTES;

        let (base, mut whole) = Perm::from_mut(image);
        ghost! {
            let _live = whole.inner.live();
            proof_assert!((base as *const u8).addr_logic()@ + original.len() <= usize::MAX@);
        };
        let image_live = ghost! { Perm::live_mut(&whole.inner) };
        let payload_start = unsafe { (base as *mut u8).add_live(PAGE_BYTES, image_live) };
        let root_cut = snapshot!(ROOT_BYTES@);
        let metadata_cut = snapshot!((PAGE_BYTES - ROOT_BYTES)@);
        let (root_permission, mut rest_permission) =
            ghost! { whole.inner.split_at_mut(root_cut.into_ghost().into_inner()) }.split();
        let (mut metadata_permission, mut payload_permission) = ghost! {
            rest_permission.inner.split_at_mut(metadata_cut.into_ghost().into_inner())
        }.split();
        ghost_let!(mut payload_token = &mut *payload_permission.inner);
        let payload_key = snapshot!(*payload_token.ward());
        let payload_len = pages * PAGE_BYTES - PAGE_BYTES;
        let payload_pointer = core::ptr::slice_from_raw_parts_mut(
            payload_start, payload_len);
        let payload = unsafe { Perm::as_mut(payload_pointer, ghost!(&mut **payload_token)) };
        let backing = BorrowedBacking { base: base as *mut u8, pages, payload };
        let original_payload = snapshot!(backing_payload(backing));
        proof_assert!(*original_payload == original.subsequence(PAGE_BYTES@, original.len()));
        assert!(backing.page_observation() == pages);
        assert!(backing.base_observation() == base as *mut u8);
        let config = Config { reserved_pages: 1, max_pages: pages, alignment_origin: 0, protected: None };
        ghost_let!(mut metadata_token = &mut *metadata_permission.inner);
        let mut state = borrow_control(ghost!(&mut **metadata_token), pages);
        let original_byte_key = snapshot!(physical_byte_key(*state));
        let _ = snapshot!((base as *const u8).offset_logic_assoc(ROOT_BYTES@, -ROOT_BYTES@));
        let _ = snapshot!((base as *const u8).offset_logic_zero());
        proof_assert!(physical_bound(backing, *state));
        ghost! { receiver_count_is_required(&backing, state.borrow(), pages + 1); };
        proof_assert!(well_sized(physical_words(*state)));
        proof_assert!(physical_ready(*state));
        let root_pointer = core::ptr::slice_from_raw_parts(base as *const u8, ROOT_BYTES);
        let root = unsafe { Perm::as_ref(root_pointer, ghost!(&*root_permission.inner)) };
        let root_before = snapshot!(root@);
        let mut pool = unsafe { Pool::initialize_proof(backing, config, state.borrow_mut())? };
        let initialized_words = snapshot!(physical_words(*state));
        let initial_pages = snapshot!(page_count(*state));
        if clear_one {
            ghost! { super::super::claim::fresh_store_admitted(
                snapshot!(physical_words(*state)), config, pages); };
            let run = pool.claim_proof(Owner::Store, 1, 1, state.borrow_mut())?;
            assert!(run.start == 1usize && run.count == 1usize);
            ghost! { initialized_bytes(snapshot!(pool.backing), state.borrow(), run); };
            ghost! { initialized_byte(snapshot!(pool.backing), run, run.start, 0); };
            ghost! { initialized_byte(snapshot!(pool.backing), run, run.start, PAGE_BYTES - 1); };
            proof_assert!(payload_zero_run(pool.backing, run));
            proof_assert!(backing_payload(pool.backing)[0] == 0u8);
            proof_assert!(backing_payload(pool.backing)[PAGE_BYTES@ - 1] == 0u8);
            let before_handoff = snapshot!(*state);
            handoff_payload(state.borrow_mut(), run);
            ghost! { forget_bound(snapshot!(pool.backing), before_handoff, snapshot!(*state)); };
        }
        ghost! { installation_frame(initialized_words, snapshot!(physical_words(*state)),
            config, initial_pages.into_ghost().into_inner()); };
        proof_assert!(word_at(physical_words(*state), HEADER_OFFSET, 2usize) == 0u64);
        proof_assert!(word_at(physical_words(*state), HEADER_OFFSET, 3usize) == !0u64);
        let result = pool.install_store_proof(ghost! { state.control_mut() });
        proof_assert!(match result { Ok(()) => true, _ => false });
        proof_assert!(word_at(physical_words(*state), HEADER_OFFSET, 2usize) == 1u64);
        proof_assert!(word_at(physical_words(*state), HEADER_OFFSET, 3usize) == !1u64);
        ghost! { metadata_word(state.control(), HEADER_OFFSET + 16); };
        ghost! { metadata_word(state.control(), HEADER_OFFSET + 24); };
        proof_assert!(decode_word(state.control.val_unsized()@, (HEADER_OFFSET + 16usize - ROOT_BYTES)@) == 1u64);
        proof_assert!(decode_word(state.control.val_unsized()@, (HEADER_OFFSET + 24usize - ROOT_BYTES)@) == !1u64);
        proof_assert!(physical_byte_key(*state) == *original_byte_key);
        proof_assert!(root@ == *root_before);
        proof_assert!(root@ == original.subsequence(0, ROOT_BYTES@));
        let backing = pool.into_backing_proof();
        let returned_payload = snapshot!(backing_payload(backing));
        proof_assert!(returned_payload.len() == original_payload.len());
        proof_assert!(forall<j> 0 <= j && j < original_payload.len() ==> returned_payload[j] ==
            if clear_one && j < PAGE_BYTES@ { 0u8 } else { original_payload[j] });
        if clear_one {
            assert!(backing.payload[0] == 0u8);
            assert!(backing.payload[PAGE_BYTES - 1] == 0u8);
        }
        drop(backing);
        proof_assert!(payload_token.val_unsized()@ == *returned_payload);
        let final_metadata = snapshot!(state.control.val_unsized()@);
        drop(state);
        proof_assert!(metadata_token.val_unsized()@ == *final_metadata);
        proof_assert!(*metadata_token.ward() == *original_byte_key);
        drop(metadata_token);
        drop(metadata_permission);
        proof_assert!(*payload_token.ward() == *payload_key);
        let final_payload = snapshot!(payload_token.val_unsized()@);
        proof_assert!(*final_payload == *returned_payload);
        drop(payload_token);
        drop(payload_permission);
        proof_assert!(rest_permission.inner.val_unsized()@ == final_metadata.concat(*final_payload));
        let final_root = snapshot!(root@);
        drop(root_permission);
        drop(rest_permission);
        proof_assert!(whole.inner.val_unsized()@ == final_root.concat(final_metadata.concat(*final_payload)));
        proof_assert!(final_root.len() == ROOT_BYTES@);
        proof_assert!(final_metadata.len() == (PAGE_BYTES - ROOT_BYTES)@);
        ghost! { metadata_join(final_root, final_metadata, final_payload); };
        ghost! { payload_join(original, final_root, final_metadata, final_payload, clear_one); };
        proof_assert!(whole.inner.val_unsized()@.subsequence(ROOT_BYTES@, PAGE_BYTES@) == *final_metadata);
        drop(whole);
        (result, final_metadata)
    };
    proof_assert!(image@.subsequence(ROOT_BYTES@, PAGE_BYTES@) == *final_metadata);
    ghost! { decode_window(snapshot!(image@), ROOT_BYTES, PAGE_BYTES, HEADER_OFFSET + 16); };
    ghost! { decode_window(snapshot!(image@), ROOT_BYTES, PAGE_BYTES, HEADER_OFFSET + 24); };
    result
}

#[check(ghost)]
#[requires(PAGE_BYTES@ <= original.len())]
#[requires(root.len() == ROOT_BYTES@ && metadata.len() == (PAGE_BYTES - ROOT_BYTES)@)]
#[requires(payload.len() == original.len() - PAGE_BYTES@)]
#[requires(forall<j> 0 <= j && j < payload.len() ==> payload[j] ==
    if clear_one && j < PAGE_BYTES@ { 0u8 } else { original[PAGE_BYTES@ + j] })]
#[ensures(forall<i> PAGE_BYTES@ <= i && i < original.len() ==>
    root.concat(metadata.concat(*payload))[i] ==
        if clear_one && i < 2 * PAGE_BYTES@ { 0u8 } else { original[i] })]
fn payload_join(original: Snapshot<Seq<u8>>, root: Snapshot<Seq<u8>>,
    metadata: Snapshot<Seq<u8>>, payload: Snapshot<Seq<u8>>, clear_one: bool) {
    proof_assert!(forall<j> 0 <= j && j < payload.len() ==>
        root.concat(metadata.concat(*payload))[PAGE_BYTES@ + j] == payload[j]);
}

#[check(ghost)]
#[requires(root.len() == ROOT_BYTES@)]
#[requires(metadata.len() == (PAGE_BYTES - ROOT_BYTES)@)]
#[ensures(root.concat(metadata.concat(*payload)).subsequence(ROOT_BYTES@, PAGE_BYTES@) == *metadata)]
fn metadata_join(root: Snapshot<Seq<u8>>, metadata: Snapshot<Seq<u8>>, payload: Snapshot<Seq<u8>>) {
    proof_assert!(forall<i> 0 <= i && i < metadata.len() ==>
        root.concat(metadata.concat(*payload))[i + ROOT_BYTES@] == metadata[i]);
}

#[check(ghost)]
#[requires(well_sized(control_words(*permission)))]
#[requires(ROOT_BYTES <= offset && offset <= PAGE_BYTES - 8usize && offset@ % 8 == 0)]
#[ensures(control_words(*permission)[offset@ / 8] ==
    decode_word(permission.val_unsized()@, offset@ - ROOT_BYTES@))]
fn metadata_word(permission: &Perm<*const [u8]>, offset: usize) {
    proof_assert!(offset@ / 8 * 8 == offset@);
}

#[check(ghost)]
#[requires(start <= offset && offset@ + 8 <= end@ && end@ <= bytes.len())]
#[ensures(decode_word(bytes.subsequence(start@, end@), offset@ - start@) ==
    decode_word(*bytes, offset@))]
fn decode_window(bytes: Snapshot<Seq<u8>>, start: usize, end: usize, offset: usize) {
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 0] == bytes[offset@ + 0]);
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 1] == bytes[offset@ + 1]);
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 2] == bytes[offset@ + 2]);
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 3] == bytes[offset@ + 3]);
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 4] == bytes[offset@ + 4]);
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 5] == bytes[offset@ + 5]);
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 6] == bytes[offset@ + 6]);
    proof_assert!(bytes.subsequence(start@, end@)[offset@ - start@ + 7] == bytes[offset@ + 7]);
}

#[check(ghost)]
#[bitwise_proof]
#[ensures((!1u64) as u8 == 254u8)]
fn complement_low_byte() {}

#[check(ghost)]
#[bitwise_proof]
#[requires(0 <= start@ && start@ + 8 <= bytes.len())]
#[ensures(decode_word(*bytes, start@) as u8 == bytes[start@])]
fn decoded_low_byte(bytes: Snapshot<Seq<u8>>, start: usize) {}

pub(super) fn actual_owner_witness() {
    let mut image = creusot_std::vec![0xa5u8; PAGE_BYTES * 2];
    assert!(match initialize_and_install_borrowed_image(&mut image, false) { Ok(()) => true, Err(_) => false });
    assert!(image[0] == 0xa5u8);
    assert!(image[PAGE_BYTES] == 0xa5u8);
    ghost! { decoded_low_byte(snapshot!(image@), HEADER_OFFSET + 16); };
    ghost! { decoded_low_byte(snapshot!(image@), HEADER_OFFSET + 24); };
    assert!(image[HEADER_OFFSET + 16] == 1u8);
    ghost! { complement_low_byte(); };
    assert!(image[HEADER_OFFSET + 24] == 254u8);
}


pub(super) fn actual_store_owner_witness() {
    let mut image = creusot_std::vec![0xa5u8; PAGE_BYTES * 3];
    assert!(match initialize_and_install_borrowed_image(&mut image, true) { Ok(()) => true, Err(_) => false });
    assert!(image[0] == 0xa5u8);
    assert!(image[PAGE_BYTES] == 0u8);
    assert!(image[PAGE_BYTES * 2 - 1] == 0u8);
    assert!(image[PAGE_BYTES * 2] == 0xa5u8);
}


/// Chain two committed claims and release one in the same actual owned image.
/// The second fit follows from the first call's frame, not a supplied fit axiom.
#[requires(image@.len() == 3 * PAGE_BYTES@)]
#[ensures((^image)@[0] == image@[0])]
#[ensures(match result { Ok(run) => run.count == 1usize
    && run.start@ + run.count@ <= 3, _ => false })]
fn committed_claim_borrowed_image(image: &mut [u8]) -> Result<Run, PoolError> {
    let original = snapshot!(image@);
    let pages = image.len() / PAGE_BYTES;
    assert!(pages == 3usize);
    let (base, mut whole) = Perm::from_mut(image);
    ghost! {
        let _live = whole.inner.live();
        proof_assert!((base as *const u8).addr_logic()@ + original.len() <= usize::MAX@);
    };
    let image_live = ghost! { Perm::live_mut(&whole.inner) };
    let payload_start = unsafe { (base as *mut u8).add_live(PAGE_BYTES, image_live) };
    let root_cut = snapshot!(ROOT_BYTES@);
    let metadata_cut = snapshot!((PAGE_BYTES - ROOT_BYTES)@);
    let (root_permission, mut rest_permission) =
        ghost! { whole.inner.split_at_mut(root_cut.into_ghost().into_inner()) }.split();
    let (mut metadata_permission, mut payload_permission) = ghost! {
        rest_permission.inner.split_at_mut(metadata_cut.into_ghost().into_inner())
    }.split();
    ghost_let!(mut payload_token = &mut *payload_permission.inner);
    let payload_pointer = core::ptr::slice_from_raw_parts_mut(
        payload_start, pages * PAGE_BYTES - PAGE_BYTES);
    let payload = unsafe { Perm::as_mut(payload_pointer, ghost!(&mut **payload_token)) };
    let backing = BorrowedBacking { base: base as *mut u8, pages, payload };
    let config = Config { reserved_pages: 1, max_pages: pages, alignment_origin: 0, protected: None };
    ghost_let!(mut metadata_token = &mut *metadata_permission.inner);
    let mut state = borrow_control(ghost!(&mut **metadata_token), pages);
    let _ = snapshot!((base as *const u8).offset_logic_assoc(ROOT_BYTES@, -ROOT_BYTES@));
    let _ = snapshot!((base as *const u8).offset_logic_zero());
    proof_assert!(physical_bound(backing, *state) && physical_ready(*state));
    let root_pointer = core::ptr::slice_from_raw_parts(base as *const u8, ROOT_BYTES);
    let root = unsafe { Perm::as_ref(root_pointer, ghost!(&*root_permission.inner)) };
    let root_before = snapshot!(root@);
    proof_assert!(root_before[0] == original[0]);
    let mut pool = unsafe { Pool::initialize_proof(backing, config, state.borrow_mut())? };
    assert!(pool.config.reserved_pages == 1usize);
    proof_assert!(page_count(*state) == 3usize);
    ghost! { super::super::claim::fresh_store_admitted(
        snapshot!(physical_words(*state)), config, pages); };
    proof_assert!(super::super::queries::all_owned(physical_words(*state), 1usize, 3usize, 0u64));
    let initialized_words = snapshot!(physical_words(*state));
    ghost! { super::super::claim::committed_admit(snapshot!(physical_words(*state)),
        config, 1usize, 1usize, snapshot!(pages), 1usize); };
    let first = super::super::claim::claim_committed_without_growth(
        &mut pool, 1, 1, state.borrow_mut())?;
    assert!(pool.config.reserved_pages == 1usize);
    proof_assert!(page_count(*state) == 3usize);
    proof_assert!(1usize <= first.start && first.start@ + first.count@ <= 3);
    assert!(first.count == 1usize && (first.start == 1usize || first.start == 2usize));
    // In the admitted two-page suffix, subtraction names the other page
    // without splitting every later owner/rejoin obligation into two paths.
    let remaining = 3usize - first.start;
    proof_assert!(remaining != first.start && 1usize <= remaining && remaining < 3usize);
    proof_assert!(super::super::queries::all_owned(*initialized_words, remaining, remaining + 1usize, 0u64));
    // The first call's exact owner frame preserves the other committed page.
    proof_assert!(super::super::queries::all_owned(physical_words(*state), remaining, remaining + 1usize, 0u64));
    ghost! { super::super::claim::chain_alignment_one(remaining); };
    ghost! { super::super::claim::committed_admit(snapshot!(physical_words(*state)),
        config, 1usize, 1usize, snapshot!(pages), remaining); };
    let first_words = snapshot!(physical_words(*state));
    let second = super::super::claim::claim_committed_without_growth(
        &mut pool, 1, 1, state.borrow_mut())?;
    assert!(second.count == 1usize);
    proof_assert!(first.start != second.start);
    proof_assert!(super::super::lookup::exact_run(*first_words, 1u64, first));
    proof_assert!(super::super::owner_bits(physical_words(*state), first.start) == 1u64);
    proof_assert!(super::super::updates::table_bit(physical_words(*state), HEAD_OFFSET, first.start));
    proof_assert!(super::super::updates::table_bit(physical_words(*state), END_OFFSET, first.start));
    ghost! { super::super::claim::chain_singleton_run(snapshot!(physical_words(*state)), 1u64, first); };
    let before_release_state = snapshot!(*state);
    let before_release_backing = snapshot!(pool.backing);
    let released = unsafe { pool.release_proof(
        Owner::Runtime, first, ghost! { state.control_mut() }) };
    assert!(match released { Ok(()) => true, _ => false });
    ghost! { metadata_frame(before_release_backing, snapshot!(pool.backing),
        before_release_state, snapshot!(*state)); };
    proof_assert!(super::super::queries::all_owned(physical_words(*state), first.start, first.start + first.count, 0u64));
    proof_assert!(super::super::owner_bits(physical_words(*state), second.start) == 1u64);
    proof_assert!(super::super::updates::table_bit(physical_words(*state), HEAD_OFFSET, second.start));
    proof_assert!(super::super::updates::table_bit(physical_words(*state), END_OFFSET, second.start));
    ghost! { super::super::claim::chain_singleton_run(snapshot!(physical_words(*state)), 1u64, second); };
    proof_assert!(root@ == *root_before);
    drop(pool);
    drop(state);
    drop(metadata_token);
    drop(metadata_permission);
    drop(payload_token);
    drop(payload_permission);
    drop(root_permission);
    drop(rest_permission);
    proof_assert!(whole.inner.val_unsized()@[0] == root_before[0]);
    drop(whole);
    Ok(second)
}

pub(super) fn actual_committed_owner_witness() {
    let mut image = creusot_std::vec![0xa5u8; PAGE_BYTES * 3];
    assert!(match committed_claim_borrowed_image(&mut image) {
        Ok(run) => run.count == 1usize && run.start + run.count <= 3usize,
        _ => false,
    });
    // Committed fit preserves the independently retained root loan.
    assert!(image[0] == 0xa5u8);
}
