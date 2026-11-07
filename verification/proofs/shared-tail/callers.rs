fn raw_origin() {
    let (owner, tail) = SharedSlice::<u8>::zeroed_for_spans(4);
    assert!(owner.len() == 4 && SharedSlice::strong_count(&owner) == 1);
    assert!(size_of::<Header<u8>>() == 16 && layout::<u8>(4).size() == 24);
    assert!(tail.as_ptr() == unsafe { owner.header.as_ptr().cast::<u8>().add(16) },
        "tail derives from the same allocation after the real header");
    let bytes = unsafe { owner.as_range_unchecked(0..4) };
    assert!(bytes == [0, 0, 0, 0]);
    let alias = owner.clone();
    assert!(SharedSlice::strong_count(&owner) == 2 && alias.header == owner.header);
    drop(owner);
    assert!(SharedSlice::strong_count(&alias) == 1 && RELEASES.load(Ordering::Relaxed) == 0);
    assert!(unsafe { alias.as_range_unchecked(0..4) } == [0, 0, 0, 0]);
    drop(alias);
    assert!(ALLOCATIONS.load(Ordering::Relaxed) == 1 && RELEASES.load(Ordering::Relaxed) == 1);
}

struct AppendOutcome { prefix: [u8; 2], second: [u8; 2], count: usize }
fn append_checked(builder: &mut SharedBytesBuilder, len: usize, bytes: &[u8]) -> (Option<SharedBytes>, usize) {
    let mut calls = 0;
    let result = builder.append_from_reader(len, |destination| {
        calls += 1;
        destination.write_copy_of_slice(bytes)
    });
    (result, calls)
}
fn append_live(first: [u8; 2], next: [u8; 2]) -> AppendOutcome {
    let mut builder = SharedBytesBuilder::new(4);
    let (first_owner, first_calls) = append_checked(&mut builder, 2, &first);
    let first_owner = first_owner.unwrap();
    let prefix = first_owner.as_slice();
    let (second_owner, next_calls) = append_checked(&mut builder, 2, &next);
    let second_owner = second_owner.unwrap();
    assert!(first_calls == 1 && next_calls == 1);
    // This original immutable loan stays live across the actual raw-tail write,
    // clone and count update. No safe split or replacement tail is supplied.
    assert!(prefix == first, "live published prefix survives later append");
    assert!(second_owner.as_slice() == next && builder.len() == 4);
    assert!(first_owner.owner.header == second_owner.owner.header);
    assert!(first_owner.start == 0 && second_owner.start == 2);
    assert!(SharedSlice::strong_count(&first_owner.owner) == 3);
    let (rejected, calls) = append_checked(&mut builder, 1, &[9]);
    assert!(rejected.is_none() && calls == 0 && builder.len() == 4);
    let (empty, calls) = append_checked(&mut builder, 0, &[]);
    let empty = empty.unwrap();
    assert!(calls == 0 && empty.as_slice().is_empty() && empty.start == 4);
    let count = SharedSlice::strong_count(&first_owner.owner);
    assert!(count == 4);
    drop(empty);
    drop(builder);
    assert!(prefix == first && second_owner.as_slice() == next);
    assert!(SharedSlice::strong_count(&first_owner.owner) == 2 && RELEASES.load(Ordering::Relaxed) == 0);
    let observed = AppendOutcome { prefix: [prefix[0], prefix[1]], second: [second_owner.as_slice()[0], second_owner.as_slice()[1]], count };
    drop(first_owner);
    assert!(second_owner.as_slice() == next && SharedSlice::strong_count(&second_owner.owner) == 1);
    drop(second_owner);
    assert!(ALLOCATIONS.load(Ordering::Relaxed) == 1 && RELEASES.load(Ordering::Relaxed) == 1);
    observed
}

fn cleanup_destination(value: u8) -> u8 {
    let mut builder = SharedBytesBuilder::new(4);
    let owner = append_checked(&mut builder, 2, &[7, 8]).0.unwrap();
    let prefix = owner.as_slice();
    let pointer = unsafe { builder.tail.add(builder.used) };
    let guard = UnpublishedBytes { pointer, len: 2, reset: true };
    // Exercise the real cleanup body after a callback has left part of this
    // destination uninitialized. This is a local destructor component; Kani
    // does not establish the caller's panic/unwind path.
    unsafe {
        pointer.as_ptr().write(value);
        pointer.as_ptr().add(1).cast::<MaybeUninit<u8>>().write(MaybeUninit::uninit());
    }
    drop(guard);
    assert!(prefix == [7, 8] && builder.len() == 2);
    let reset = unsafe { pointer.as_ptr().read() };
    assert!(reset == 0 && unsafe { pointer.as_ptr().add(1).read() } == 0,
        "cleanup reinitializes exactly the unpublished destination");
    let next = append_checked(&mut builder, 2, &[3, 4]).0.unwrap();
    assert!(prefix == [7, 8] && next.as_slice() == [3, 4]);
    drop(builder);
    assert!(prefix == [7, 8]);
    drop(owner);
    drop(next);
    assert!(ALLOCATIONS.load(Ordering::Relaxed) == 1 && RELEASES.load(Ordering::Relaxed) == 1);
    reset
}

fn initialized_prefix(count: u8) {
    let mut building = Building::<Tracked>::new(3);
    for identity in 0..count {
        building.push(Tracked(identity));
    }
    assert!(building.initialized == count as usize && DROPPED.load(Ordering::Relaxed) == 0);
    if count == 3 {
        let owner = building.finish();
        let alias = owner.clone();
        assert!(unsafe { owner.as_range_unchecked(0..3) }[2].0 == 2);
        drop(owner);
        assert!(DROPPED.load(Ordering::Relaxed) == 0 && RELEASES.load(Ordering::Relaxed) == 0);
        drop(alias);
    } else {
        drop(building);
    }
    assert!(DROPPED.load(Ordering::Relaxed) == (1usize << count) - 1,
        "exact initialized prefix and no uninitialized element is destroyed");
    assert!(ALLOCATIONS.load(Ordering::Relaxed) == 1 && RELEASES.load(Ordering::Relaxed) == 1);
}
