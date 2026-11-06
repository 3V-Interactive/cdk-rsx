#[kani::proof]
#[kani::unwind(5)]
fn negative_disarmed_transfer_releases_its_page() {
    let image = supplied_image();
    let mut state = authority();
    let key = &state as *const Authority;
    let (_, body) = image.split_at_mut(BLOCK_BYTES as usize);
    let (bytes, _) = body.split_at_mut(BLOCK_BYTES as usize);
    let raw = RawResource { root:key, owner:owner(0,5), page:Page {physical:1,generation:7}, bytes };
    let mut directory = DirectoryResource { root:key, owner:owner(0,5), blocks:PageDirectory::new(),bytes:None };
    directory.adopt(raw,&mut state);
    kani::cover!(directory.bytes.as_ref().unwrap()[31] != 0,"transfer false control owns dirty real bytes");
    assert!(state.free == 1,"NEGATIVE_CONTROL_MINIMA_TRANSFER_RELEASE");
}
#[kani::proof]
#[kani::unwind(5)]
fn negative_retired_directory_owner_remains_live() {
    let image = supplied_image();
    let mut state = authority();
    let key = &state as *const Authority;
    let (_, body) = image.split_at_mut(BLOCK_BYTES as usize);
    let (bytes, _) = body.split_at_mut(BLOCK_BYTES as usize);
    let mut blocks = PageDirectory::new(); blocks.push(Page{physical:1,generation:7});
    let first = DirectoryResource {root:key,owner:owner(0,5),blocks,bytes:Some(bytes)};
    let free = first.retire_owned(&mut state);
    kani::cover!(free.bytes[31] != 0,"owner false control retains the same real page capability");
    assert!(selected_validate(&state,7,owner(0,5)).is_ok(),"NEGATIVE_CONTROL_MINIMA_DIRECTORY_OWNER");
}
#[kani::proof]
#[kani::unwind(5)]
fn negative_directory_reuse_accepts_old_generation() {
    let image = supplied_image();
    let mut state = authority();
    let key = &state as *const Authority;
    let (_, body) = image.split_at_mut(BLOCK_BYTES as usize);
    let (bytes, _) = body.split_at_mut(BLOCK_BYTES as usize);
    let mut blocks = PageDirectory::new(); blocks.push(Page{physical:1,generation:7});
    let first = DirectoryResource {root:key,owner:owner(0,5),blocks,bytes:Some(bytes)};
    let reserved = first.retire_owned(&mut state).reserve(&mut state);
    kani::cover!(reserved.bytes[31] != 0,"generation false control retains dirty exclusive bytes");
    assert!(reserved.page.generation == 7,"NEGATIVE_CONTROL_MINIMA_DIRECTORY_GENERATION");
}
#[kani::proof]
#[kani::unwind(5)]
fn negative_directory_retirement_releases_linear_neighbor() {
    let image = supplied_image();
    let mut state = authority();
    let key = &state as *const Authority;
    let (_, body) = image.split_at_mut(BLOCK_BYTES as usize);
    let (bytes, _) = body.split_at_mut(BLOCK_BYTES as usize);
    let mut blocks = PageDirectory::new(); blocks.push(Page{physical:1,generation:7});
    let first = DirectoryResource {root:key,owner:owner(0,5),blocks,bytes:Some(bytes)};
    let free = first.retire_owned(&mut state);
    kani::cover!(free.bytes[31] != 0,"neighbor false control retains dirty exclusive bytes");
    assert!(state.slots[2].next_free != LIVE,"NEGATIVE_CONTROL_MINIMA_DIRECTORY_NEIGHBOR");
}
