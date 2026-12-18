fn cursor(next: u64) -> Cursor {
    Cursor { next, initialized: kani::any(), has_hash: kani::any(), hash: kani::any() }
}

fn plan(original: &Cursor, max_blocks: u32, redirects: &[Redirect]) -> Poll {
    let owner = Reader { source: 1, limits: Limits { max_blocks } };
    View { owner }.begin(original, Saved { redirects }).unwrap()
}

fn archive(start: u64, length: u64) -> Redirect {
    Redirect { start, length, depth: 1, principal: 2, method: ArchiveMethod }
}

#[kani::proof]
#[kani::unwind(33)]
fn local_gap_before_saved_archive() {
    let original = cursor(kani::any());
    let first = original.next;
    let limit = kani::any::<u32>().clamp(1, 1000);
    let start = kani::any::<u64>();
    let length = kani::any::<u64>();
    let present = kani::any::<bool>();
    let redirect = present.then_some(archive(start, length));
    let poll = plan(&original, limit, redirect.as_slice());

    // Compute the intersection independently in a wider integer domain.
    let end = (first as u128 + limit as u128).min(u64::MAX as u128);
    let left = first.max(start) as u128;
    let right = (start as u128 + length as u128).min(end);
    let intersects = present && left < right;
    let remaining = (if intersects { left } else { end }) - first as u128;
    let probe = !original.initialized;
    let local = poll.local();

    assert!(poll.first == first && poll.end as u128 == end);
    assert!(local.is_some() == (probe || remaining > 0));
    assert!(poll.routes.len() == intersects as usize + local.is_some() as usize);
    if let Some(request) = local {
        assert!(request.probe == probe && request.range.start == first);
        assert!(request.range.length as u128 == if probe { 0 } else { remaining });
        assert!(request.callback.principal == 1 && request.callback.method == "get_blocks");
    }
    if intersects {
        let route = &poll.routes[0];
        assert!(route.range.start as u128 == left && route.range.length as u128 == right - left);
        assert!(route.depth == 1 && route.callback.principal == 2 && !route.probe);
    }
    kani::cover!(probe && local.is_some(), "uninitialized source probe");
    kani::cover!(!probe && intersects && remaining > 0 && local.is_some(), "local gap before archive");
    kani::cover!(!probe && intersects && start < first && local.is_none(), "archive covers cursor");
    kani::cover!(!probe && !present && remaining > 0, "source only");
    kani::cover!(!probe && present && !intersects && remaining > 0, "discarded archive");
    kani::cover!(!probe && end == u64::MAX as u128 && first < u64::MAX, "saturated window");
    kani::cover!(!probe && first == u64::MAX && local.is_none(), "exhausted window");
}

#[kani::proof]
#[kani::unwind(33)]
fn acknowledged_prefix_sets_cursor_and_hash() {
    let supplied = kani::any::<usize>().min(2);
    let first = kani::any::<u64>().min(u64::MAX - supplied as u64);
    let mut saved = cursor(first);
    let previous = (saved.has_hash, saved.hash);
    let first_hash: Hash = kani::any();
    let last_hash: Hash = kani::any();
    let verified = [(first, (), first_hash), (first.saturating_add(1), (), last_hash)];
    let actions = [10, 11];
    let poll = Poll { first, end: first + supplied as u64, routes: Calls::default() };
    let accepted = kani::any::<u32>().min(supplied as u32);
    let errored = kani::any::<bool>();
    let mut called = None;
    let result = acknowledge(
        &poll,
        &actions[..supplied],
        &verified[..supplied],
        |batch, id| {
            called = Some((batch.len(), id));
            if errored {
                ReadResult::Err { accepted, error: 7 }
            } else {
                ReadResult::Ok(accepted)
            }
        },
        &mut saved,
    );
    let expected_hash = match accepted {
        0 => previous,
        1 => (true, first_hash),
        _ => (true, last_hash),
    };
    assert!(called == (supplied > 0).then_some((supplied, first)));
    assert!(result == (accepted, (supplied > 0 && errored).then_some(7)));
    assert!(saved.initialized && saved.next as u128 == first as u128 + accepted as u128);
    assert!((saved.has_hash, saved.hash) == expected_hash);
    kani::cover!(supplied == 0 && called.is_none(), "empty prefix skips callback");
    kani::cover!(supplied == 2 && accepted == 0 && previous.0, "deferred prefix retains hash");
    kani::cover!(supplied == 2 && accepted == 1 && errored && first_hash != last_hash, "partial error");
    kani::cover!(accepted == 2 && !errored && saved.next == u64::MAX, "complete at maximum cursor");
}

#[kani::proof]
#[kani::unwind(33)]
fn previous_choice_strands_local_prefix() {
    let mut original = cursor(1);
    original.initialized = true;
    let poll = plan(&original, 3, &[archive(2, 2)]);
    assert!(poll.local().is_some(), "NEGATIVE_CONTROL_READER_OLD_ROUTE_SKIPS_GAP");
}

#[kani::proof]
#[kani::unwind(33)]
fn partial_error_cannot_save_the_suffix_hash() {
    let mut saved = cursor(0);
    let poll = Poll { first: 0, end: 2, routes: Calls::default() };
    let verified = [(0, (), [1; 32]), (1, (), [2; 32])];
    acknowledge(
        &poll,
        &[10, 11],
        &verified,
        |_, _| ReadResult::Err { accepted: 1, error: 7 },
        &mut saved,
    );
    assert!(saved.hash == [2; 32], "NEGATIVE_CONTROL_READER_ACKS_UNREAD_HASH");
}
