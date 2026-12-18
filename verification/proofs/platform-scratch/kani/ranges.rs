use super::*;

// Pre-reserve one Page. Only the logical cap is seeded and inspected.
// The untouched suffix can contain arbitrary recycled bytes.
const CAP: usize = 4;
fn reserved(prefix: usize, dirty: [u8; CAP]) -> Workspace {
    let mut workspace = Workspace::new(CAP);
    let storage = workspace.storage.get_mut();
    storage.pages.try_reserve_exact(1).unwrap();
    let base = storage.pages.as_mut_ptr().cast::<u8>();
    for i in 0..CAP {
        // SAFETY: this exclusive fixture owns the page and initializes every
        // byte that image() can inspect, including the bytes outside a loan.
        unsafe { base.add(i).write(if i < prefix { 0 } else { dirty[i] }) };
    }
    storage.initialized = prefix;
    workspace
}

fn image(workspace: &Workspace) -> [u8; CAP] {
    let storage = workspace.storage.borrow();
    // SAFETY: reserved() initialized all CAP bytes. The shared borrow
    // excludes grants, and this array has byte alignment.
    unsafe { storage.pages.as_ptr().cast::<[u8; CAP]>().read() }
}

#[kani::proof]
#[kani::unwind(8)]
fn exact_grant_and_restoration() {
    let prefix = usize::from(kani::any::<u8>()) % (CAP + 1);
    let start = kani::any::<usize>();
    let end = kani::any::<usize>();
    let dirty = kani::any::<[u8; CAP]>();
    let workspace = reserved(prefix, dirty);
    let base = workspace.storage.borrow().pages.as_ptr().cast::<u8>();
    let allowed = start <= end && end <= CAP;
    let mut entered = false;
    let answer = workspace.with_range(start..end, |bytes| {
        entered = true;
        assert!(bytes.len() == end - start, "loan has exactly the requested length");
        if start != end {
            assert!(bytes.as_ptr() == base.wrapping_add(start), "nonempty loan starts at requested offset");
        }
        for byte in bytes {
            assert!(*byte == 0, "every granted byte is zero on entry");
            *byte = 0x71;
        }
        assert!(workspace.with_bytes(0, |_| ()) == Err(Error::Busy), "reentry is refused even for empty grants");
        Err::<(), u8>(23)
    });
    let expected = if allowed { Ok(Err(23)) } else { Err(Error::CapacityExceeded) };
    assert!(entered == allowed && answer == expected, "admit exactly valid ranges and retain callback errors");
    let next = if allowed && start <= prefix { prefix.max(end) } else { prefix };
    assert!(workspace.storage.borrow().initialized == next, "only touching or overlapping loans can extend a prefix");
    let after = image(&workspace);
    for i in 0..CAP {
        let cleared = i < prefix || (allowed && start <= i && i < end);
        let want = if cleared { 0 } else { dirty[i] };
        assert!(after[i] == want, "restored bytes and untouched neighbors match the original frame");
    }
    kani::cover!(entered && start == end && start == CAP, "empty one-past-end grant");
    kani::cover!(entered && start > prefix && start < end && after[prefix] != 0, "disjoint range leaves a dirty gap");
    kani::cover!(entered && start < prefix && end > prefix && dirty[prefix] != 0, "overlap extends a dirty suffix");
    kani::cover!(!entered && start > end, "inverted range refused");
    kani::cover!(!entered && start == 0 && end == usize::MAX, "maximal over-cap range refused");
}

#[kani::proof]
#[kani::unwind(8)]
fn island_then_bridge() {
    let workspace = reserved(0, [0xa7; CAP]);
    workspace.with_range(3..4, |b| {
        assert!(b[0] == 0, "island starts clean");
        b[0] = 0x51;
    }).unwrap();
    assert!(workspace.storage.borrow().initialized == 0, "island cannot extend through a hole");
    assert!(image(&workspace) == [0xa7, 0xa7, 0xa7, 0], "only island restored");
    workspace.with_bytes(1, |b| b[0] = 0x52).unwrap();
    assert!(image(&workspace) == [0, 0xa7, 0xa7, 0], "prefix leaves middle gap untouched");
    let span = workspace.with_range(1..4, |b| {
        assert!(b == [0, 0, 0], "bridge clears the hole before access");
        b.fill(0x53);
        b.len()
    }).unwrap();
    assert!(span == 3 && workspace.storage.borrow().initialized == CAP, "bridge rejoins contiguous prefix");
    let restored = image(&workspace);
    assert!(restored == [0; CAP], "whole prefix restored after bridge writes");
    kani::cover!(span == 3 && restored[2] == 0, "previously dirty hole restored after return");
}

#[kani::proof]
#[kani::unwind(8)]
fn negative_island_closes_gap() {
    let workspace = reserved(0, [0xa7; CAP]);
    workspace.with_range(3..4, |b| b[0] = 0x73).unwrap();
    let after = image(&workspace);
    assert!(after[3] == 0, "actual island was granted and restored");
    kani::cover!(after[0] == 0xa7 && after[3] == 0, "restored island coexists with dirty gap");
    assert!(workspace.storage.borrow().initialized == CAP, "NEGATIVE_CONTROL_SCRATCH_ISLAND_CLOSES_GAP");
}
