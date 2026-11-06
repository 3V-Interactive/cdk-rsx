#[kani::proof]
#[kani::unwind(5)]
fn projected_nonempty_collection_drop_releases_only_its_owned_page() {
    let image = supplied_image();
    let origin = image.as_ptr();
    let q = kani::any::<u16>() as usize;
    let dirty = image[BLOCK_BYTES as usize + q];
    let neighbor = image[2 * BLOCK_BYTES as usize + q];
    let linear = image[3 * BLOCK_BYTES as usize + q];
    let mut state = authority();
    let key = &state as *const Authority;
    {
        let (_, body) = image.split_at_mut(BLOCK_BYTES as usize);
        let (first_bytes, _) = body.split_at_mut(BLOCK_BYTES as usize);
        let mut blocks = PageDirectory::new();
        blocks.push(Page { physical: 1, generation: 7 });
        let first = DirectoryResource { root: key, owner: owner(0,5), blocks, bytes: Some(first_bytes) };
        let free = first.retire_owned(&mut state);
        assert!(state.free == 1 && state.slots[0].next_free == 0
            && state.free_owners == 1 && state.owners[0].next_free == 0,
            "selected nonempty Collection Drop releases its page and retires its owner once");
        assert!(selected_validate(&state,7,owner(0,5)).is_err()
            && selected_validate(&state,7,owner(1,17)).is_ok(),
            "direct owning retirement refuses the stale owner and preserves the other owner");
        let reserved = free.reserve(&mut state);
        assert!(reserved.page.physical == 1 && reserved.page.generation == 8
            && reserved.bytes[q] == dirty && state.free == 0,
            "direct Drop returns the same dirty exclusive page capability for unpublished reuse");
        assert!(state.slots[1].generation == 13 && state.slots[1].next_free == LIVE
            && state.slots[2].generation == 19 && state.slots[2].next_free == LIVE
            && state.linear.len() == 1 && state.linear[0].physical == 3,
            "direct Drop and reservation preserve the neighbor and linear live partition");
        kani::cover!(reserved.bytes[q] != 0, "direct Drop returns a genuinely dirty owned resource");
    }
    assert!(image.as_ptr() == origin && image[BLOCK_BYTES as usize+q] == dirty
        && image[2*BLOCK_BYTES as usize+q] == neighbor && image[3*BLOCK_BYTES as usize+q] == linear,
        "direct Drop and reservation rejoin the unchanged original byte owner");
}
