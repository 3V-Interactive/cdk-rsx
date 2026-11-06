#[kani::proof]
#[kani::unwind(5)]
fn projected_directory_retirement_reuses_same_real_page_resource() {
    let image = supplied_image();
    let origin = image.as_ptr();
    let q = kani::any::<u16>() as usize;
    let old_byte = image[BLOCK_BYTES as usize + q];
    let neighbor = image[2 * BLOCK_BYTES as usize + q];
    let linear = image[3 * BLOCK_BYTES as usize + q];
    let mut state = authority();
    let key = &state as *const Authority;
    let old_owner = owner(0, 5);
    {
        let (header, payload) = image.split_at_mut(BLOCK_BYTES as usize);
        let (first_bytes, payload) = payload.split_at_mut(BLOCK_BYTES as usize);
        let (second_bytes, linear_bytes) = payload.split_at_mut(BLOCK_BYTES as usize);
        let raw = RawResource { root: key, owner: old_owner,
            page: Page { physical: 1, generation: 7 }, bytes: first_bytes };
        let mut first = DirectoryResource { root: key, owner: old_owner,
            blocks: PageDirectory::new(), bytes: None };
        let mut second_blocks = PageDirectory::new();
        second_blocks.push(Page { physical: 2, generation: 13 });
        let second = DirectoryResource { root: key, owner: owner(1, 17),
            blocks: second_blocks, bytes: Some(second_bytes) };
        first.adopt(raw, &mut state);
        assert!(first.blocks.len() == 1 && first.blocks[0].physical == 1
            && first.blocks[0].generation == 7 && state.free == 0
            && state.slots[0].next_free == LIVE,
            "consumed raw resource is disarmed and admitted exactly once without release");
        let free = first.truncate(&mut state);
        assert!(first.blocks.len() == 0 && state.free == 1
            && state.slots[0].generation == 7 && state.slots[0].next_free == 0,
            "actual selected truncation transfers the same physical page to the free list");
        first.retire(&mut state);
        assert!(selected_validate(&state, 7, old_owner).is_err()
            && selected_validate(&state, 7, second.owner).is_ok(),
            "consumed empty collection retires only its own owner");
        let next_owner = selected_owner(&mut state, 7).unwrap();
        assert!(next_owner.owner == 0 && next_owner.generation == 6
            && selected_validate(&state, 7, old_owner).is_err(),
            "owner reuse advances its independent generation and refuses the stale identity");
        let reserved = free.reserve(&mut state);
        assert!(reserved.page.physical == 1 && reserved.page.generation == 8
            && state.free == 0 && state.slots[0].next_free == LIVE,
            "physical reservation consumes the retired capability with a separate reuse generation");
        assert!(reserved.bytes[q] == old_byte,
            "reservation still owns the original payload and does not claim it was cleared or published");
        assert!(second.blocks.len() == 1 && second.blocks[0].physical == 2
            && second.blocks[0].generation == 13 && second.bytes.as_ref().unwrap()[q] == neighbor
            && state.slots[1].generation == 13 && state.slots[1].next_free == LIVE,
            "other collection retains both its actual directory and disjoint physical bytes");
        assert!(state.linear.len() == 1 && state.linear[0].physical == 3
            && state.linear[0].generation == 19 && state.slots[2].generation == 19
            && state.slots[2].next_free == LIVE && linear_bytes[q] == linear,
            "linear destination retains its distinct live page and bytes");
        assert!(header.len() == BLOCK_BYTES as usize, "safe splitting retains the real header resource");
        kani::cover!(reserved.bytes[q] != 0 && neighbor != 0 && linear != 0,
            "dirty disjoint real resources traverse transfer retirement and reservation");
    }
    assert!(image.as_ptr() == origin && image[BLOCK_BYTES as usize + q] == old_byte
        && image[2 * BLOCK_BYTES as usize + q] == neighbor
        && image[3 * BLOCK_BYTES as usize + q] == linear,
        "all exclusive page loans rejoin the same original image");
}
