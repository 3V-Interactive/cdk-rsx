struct Facts { overlap: bool }

fn mixed<S: PageSink + Inspect>(mut destination: S, query: u16, high: bool) -> Facts {
    destination.reserve_pages(3);
    destination.push_page(Page { physical: 1, generation: 7 });
    let bytes = supplied_image();
    let origin = bytes.as_ptr();
    let q = query as usize;
    let header_before = bytes[q];
    let linear_before = bytes[BLOCK_BYTES as usize + q];
    let exterior_before = bytes[2 * BLOCK_BYTES as usize + q];
    let dirty = bytes[3 * BLOCK_BYTES as usize + q];
    let mut image = QueryImage::new(bytes, query);
    let mut destination = Observed::new(destination, image.writes.clone(), image.grows.clone());
    let mut slots = initial_slots(high);
    let mut free = 3;
    let result = Shared::<QueryImage<'_>>::claim_pages(&mut slots, &mut free, &mut image, &mut destination, 2);
    assert!(result == Ok(()) && free == 0 && slots.len() == 4 && destination.sink.count() == 3, "mixed complete bulk claim consumes one free page and grows one fresh page");
    let old = destination.sink.page(0);
    let reused = destination.sink.page(1);
    let fresh = destination.sink.page(2);
    assert!(old.physical == 1 && reused.physical == 3 && fresh.physical == 4 && old.physical != reused.physical && old.physical != fresh.physical && reused.physical != fresh.physical, "actual bulk destination is injective and excludes the exterior physical page");
    assert!(old.generation == 7 && reused.generation == if high { u64::MAX } else { 14 } && fresh.generation == 1 && slots[2].generation == reused.generation && slots[2].next_free == LIVE && slots[3].generation == 1 && slots[3].next_free == LIVE, "reused and fresh issued generations agree exactly with actual slot publication");
    assert!(slots[0].generation == 7 && slots[0].next_free == LIVE && slots[1].generation == 11 && slots[1].next_free == LIVE, "bulk issuance frames the two previously live slot identities");
    assert!(image.len() == 5 * BLOCK_BYTES && image.grows.get() == 1 && image.writes.get() == 16 && destination.reserves == 1 && destination.pushes == 2 && destination.writes_at_push == [16,16] && destination.grows_at_push == [1,1], "actual reserve growth clear and publication ordering covers the full mixed batch");
    assert!(destination.sink.count() as u64 * BLOCK_BYTES <= image.len() && (old.physical + 1) * BLOCK_BYTES <= image.len() && (reused.physical + 1) * BLOCK_BYTES <= image.len() && (fresh.physical + 1) * BLOCK_BYTES <= image.len(), "derived bulk map satisfies the existing byte-loop complete-page bound predicate");
    assert!(image.bytes[q] == header_before && image.bytes[BLOCK_BYTES as usize + q] == linear_before && image.bytes[2 * BLOCK_BYTES as usize + q] == exterior_before && image.bytes[3 * BLOCK_BYTES as usize + q] == 0 && image.bytes[4 * BLOCK_BYTES as usize + q] == 0, "source-bound point law clears reused and fresh queries and frames header and live neighbors");
    let QueryImage { bytes, .. } = image;
    {
        let (header, rest) = bytes.split_at_mut(BLOCK_BYTES as usize);
        let (linear, rest) = rest.split_at_mut(BLOCK_BYTES as usize);
        let (exterior, issued) = rest.split_at_mut(BLOCK_BYTES as usize);
        let (reused_bytes, fresh_bytes) = issued.split_at_mut(BLOCK_BYTES as usize);
        reused_bytes[q] = 71;
        fresh_bytes[q] = 89;
        assert!(header[q] == header_before && linear[q] == linear_before && exterior[q] == exterior_before && reused_bytes[q] == 71 && fresh_bytes[q] == 89, "derived distinct physical pages admit separate real mutable slice resources under one image owner");
    }
    assert!(bytes.as_ptr() == origin && bytes.len() == 5 * BLOCK_BYTES as usize && bytes[3 * BLOCK_BYTES as usize + q] == 71 && bytes[4 * BLOCK_BYTES as usize + q] == 89 && bytes[2 * BLOCK_BYTES as usize + q] == exterior_before, "all physical loans rejoin the unchanged ultimate image origin with exterior state preserved");
    kani::cover!(query == u16::MAX && high && dirty != 0, "last-byte dirty reuse and maximum issued generation reach complete mixed issuance");
    Facts { overlap: reused.physical == fresh.physical }
}

fn preflight(query: u16) {
    let bytes = supplied_image();
    let q = query as usize;
    let header = bytes[q];
    let exterior = bytes[2 * BLOCK_BYTES as usize + q];
    let dirty = bytes[3 * BLOCK_BYTES as usize + q];
    let mut image = QueryImage::new(bytes, query);
    let mut sink = RetainedVec::with_capacity_in(3, Nyxus);
    sink.push(Page { physical: 1, generation: 7 });
    let mut sink = Observed::new(sink, image.writes.clone(), image.grows.clone());
    let mut slots = initial_slots(false);
    let mut free = 3;
    let result = Shared::<QueryImage<'_>>::claim_pages(&mut slots, &mut free, &mut image, &mut sink, usize::MAX);
    assert!(matches!(result,Err(Error::Capacity)), "actual bulk capacity preflight refuses an overflowing fresh range");
    assert!(free == 3 && slots.len() == 3 && slots[2].generation == 13 && slots[2].next_free == 0 && sink.sink.len() == 1 && sink.sink[0].physical == 1, "capacity refusal preserves free metadata and the existing destination mapping");
    assert!(image.len() == 4 * BLOCK_BYTES && image.grows.get() == 0 && image.writes.get() == 0 && sink.reserves == 0 && sink.pushes == 0, "preflight capacity refusal precedes reservations physical growth clear and publication");
    assert!(image.bytes[q] == header && image.bytes[2 * BLOCK_BYTES as usize + q] == exterior && image.bytes[3 * BLOCK_BYTES as usize + q] == dirty, "effect-free preflight refusal rejoins its unchanged physical query resources");
    kani::cover!(query == u16::MAX && dirty != 0, "capacity refusal has a dirty owned free page at the last byte");
}
