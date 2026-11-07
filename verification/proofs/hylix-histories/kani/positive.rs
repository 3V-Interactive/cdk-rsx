#[kani::proof]
#[kani::unwind(66)]
fn actual_descriptor_issue_relink_retire_and_publish_one_graph() {
    let q=(kani::any::<u16>()&8191) as usize;
    let byte:u8 = kani::any();
    let (mut arena,left,old,right)=fixture(q,byte);
    let origin=arena.working.memory.borrow().bytes.as_ptr();
    let before=arena.working.memory.borrow().bytes[q];
    assert!(same(arena.slab(LEFT).unwrap(),left) && same(arena.slab(OLD).unwrap(),old)
        && same(arena.slab(RIGHT).unwrap(),right),"actual cache reads the same image's coherent predecessor graph");
    let (at,fresh)=arena.take_descriptor();
    assert_eq!(at,FRESH,"actual unused-slot issue has exact descriptor identity");
    assert!(same(fresh,Slab::default()),"actual unused-slot issue initializes all descriptor metadata");
    {
        let allocator=arena.allocator.borrow();let allocator=allocator.as_ref().unwrap();
        assert!(allocator.descriptor_cursor==FRESH+64 && allocator.descriptor_limit==ISLAND_END
            && allocator.end==6144 && allocator.tail==RIGHT && allocator.dirty_common,
            "descriptor issue stays in its protected island and frames payload extent bounds");
    }
    let pending=Slab {counter:fresh.counter,..old};
    arena.link_extent(at,pending);
    let mut final_left=left;final_left.after=at;
    let mut final_right=right;final_right.before=at;
    assert!(same(arena.slab(LEFT).unwrap(),final_left) && same(arena.slab(RIGHT).unwrap(),final_right),
        "actual relink repairs both reciprocal neighbors for the unpublished descriptor");
    assert!(same(arena.slab(OLD).unwrap(),old) && arena.working.memory.borrow().writes.is_empty(),
        "unpublished overlay neither retires the old descriptor nor creates another physical allocation");
    arena.retire_descriptor(OLD,old);
    let retired=Slab {counter:COUNTER_MAX,..Slab::default()};
    assert!(same(arena.slab(OLD).unwrap(),retired)
        && arena.allocator.borrow().as_ref().unwrap().descriptor_free==0,
        "actual exhausted descriptor retirement preserves its counter and excludes reuse");
    arena.save_slab(at,pending);
    arena.publish_slabs();
    assert!(same(disk(&arena,LEFT),final_left) && same(disk(&arena,OLD),retired)
        && same(disk(&arena,RIGHT),final_right) && same(disk(&arena,at),pending),
        "actual final publication consumes pending metadata into the exact canonical graph");
    assert!(final_left.after==at && pending.before==LEFT && pending.after==RIGHT && final_right.before==at
        && final_left.base+final_left.span==pending.base && pending.base+pending.span==final_right.base,
        "published graph has reciprocal links and the same ordered nonoverlapping extents");
    assert!(at>=LEFT && at+64<=ISLAND_END && final_left.base>=ISLAND_END
        && pending.base>=ISLAND_END && final_right.base>=ISLAND_END,
        "descriptor and payload namespaces stay disjoint within one source image");
    let stale=Block {offset:old.base+HEADER_BYTES,generation:((OLD>>4)<<COUNTER_BITS)|COUNTER_MAX as u64};
    assert!(Arena::<Image>::validate_slab(stale,&disk(&arena,OLD),512,8192).is_err(),
        "retired canonical descriptor refuses old identity independently of payload headers");
    let image=arena.working.memory.borrow();
    let expected=if (LEFT as usize..LEFT as usize+64).contains(&q) {final_left.encode()[q-LEFT as usize]}
        else if (OLD as usize..OLD as usize+64).contains(&q) {retired.encode()[q-OLD as usize]}
        else if (RIGHT as usize..RIGHT as usize+64).contains(&q) {final_right.encode()[q-RIGHT as usize]}
        else if (FRESH as usize..FRESH as usize+64).contains(&q) {pending.encode()[q-FRESH as usize]}
        else {before};
    assert!(image.bytes.as_ptr()==origin && image.bytes[q]==expected,"all image bytes have exact descriptor effects or unchanged exterior frame");
    assert!(image.writes==[(LEFT,64),(OLD,64),(RIGHT,64),(FRESH,64)] && arena.dirty_slabs.get()==0,
        "publication writes every pending descriptor once at its own namespace key");
    kani::cover!(q>=ISLAND_END as usize && q<6144 && byte!=0,"dirty payload byte survives actual metadata identity replacement");
    kani::cover!(q>=OLD as usize && q<OLD as usize+64,"retired descriptor bytes are in the observation domain");
}
