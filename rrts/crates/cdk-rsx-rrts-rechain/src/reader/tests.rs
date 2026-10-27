use super::*;
use std::cell::RefCell;

struct Root;
cdk_rsx_store::module_children! { struct Children {
    reader: cdk_rsx_store::ChildSlot<memory::Memory>,
} }
unsafe impl cdk_rsx_store::ModuleMemory for Root {
    type Data = ();
    type Children = Children;
    const CONTRACT: [u8; 32] = [111; 32];
    fn physical_contract() -> [u8; 32] { [112; 32] }
}
const KEY: cdk_rsx_store::MemoryKey<Root> = unsafe { cdk_rsx_store::MemoryKey::new() };
fn source() -> Principal { Principal::from_slice(&[1]) }
fn archive() -> Principal { Principal::from_slice(&[2]) }
struct Harness { actor: cdk_rsx_store::Actor<Root>, reader: Rc<Reader> }
impl Harness {
    fn new(start: Start) -> Self {
        let store = cdk_rsx_common::hylix::initialize(cdk_rsx_store::Store::default(), [0xb1; 32]).unwrap();
        let actor = store.install(&KEY, |cx| {
            let root = cx.create(&KEY, ())?;
            root.reference().children(cx, &KEY)?.reader.attach(cx,
                memory::new(cx, source(), 7, start).unwrap())?;
            Ok(root)
        }).unwrap();
        let reader = bind(&actor);
        Self { actor, reader }
    }
    fn begin(&self) -> Poll {
        self.actor.with(|cx, _| Ok(self.reader.view(cx).begin().unwrap())).unwrap()
    }
    fn apply<E>(&self, poll: Poll, read: impl FnOnce(&[u64], u64) -> ReadResult<E>)
        -> core::result::Result<Applied<E>, Error> {
        self.actor.with(|cx, _| Ok(self.reader.view(cx).apply(poll, read).unwrap())).unwrap()
    }
    fn cursor(&self) -> Cursor {
        self.actor.read(|cx, _| Ok(self.reader.view(cx).cursor().unwrap())).unwrap()
    }
}
fn bind(actor: &cdk_rsx_store::Actor<Root>) -> Rc<Reader> {
    actor.read(|cx, root| Ok(Reader::bind(cx,
        root.children(cx, &KEY)?.reader.reference(cx)?.unwrap(),
        source(), 7, Limits::default()).unwrap())).unwrap()
}
fn blocks(count: u64) -> Vec<wire::ServiceBlock> {
    let mut parent = None;
    (0..count).map(|id| {
        let block = Block { payload: block::encode(&id).unwrap(), phash: parent };
        parent = Some(block.hash());
        wire::ServiceBlock { id: id.into(), block }
    }).collect()
}
fn response(blocks: Vec<wire::ServiceBlock>, redirects: Vec<wire::ArchivedBlocks>) -> wire::GetBlocksResponse {
    Ok(wire::GetBlocksResult { chain: 7, log_length: 4u8.into(), blocks, archived_blocks: redirects })
}
fn redirect(target: Principal, start: u64, length: u64) -> wire::ArchivedBlocks {
    wire::ArchivedBlocks { chain: 7, args: vec![wire::TransactionRange { start: start.into(), length: length.into() }],
        callback: wire::GetBlocksFn::new(target, "get_blocks".into()) }
}

#[test]
fn partial_application_persists_exact_prefix_hash_and_source_binding() {
    let h = Harness::new(Start::At(0));
    let expected = blocks(4);
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    assert_eq!(request.callback().principal, source());
    poll.accept(request, response(expected.clone(), vec![])).unwrap();
    let applied = h.apply(poll, |actions, first| {
        assert_eq!(first, 0);
        assert_eq!(actions, [0, 1, 2, 3]);
        ReadResult::Err { accepted: 2, error: "pause" }
    }).unwrap();
    assert_eq!(applied.next, 2);
    assert_eq!(applied.error, Some("pause"));
    assert_eq!(h.cursor().hash, Some(expected[1].block.hash()));
    let store = h.actor.store().clone();
    drop(h);
    let actor = store.open(&KEY).unwrap();
    let reader = bind(&actor);
    actor.read(|cx, root| {
        let module = root.children(cx, &KEY)?.reader.reference(cx)?.unwrap();
        assert!(Reader::bind(cx, module, archive(), 7, Limits::default()).is_err());
        assert!(Reader::bind(cx, module, source(), 8, Limits::default()).is_err());
        assert_eq!(reader.view(cx).cursor().unwrap().next, 2);
        Ok(())
    }).unwrap();
    let h = Harness { actor, reader };
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    assert_eq!(request.range().start, 2);
    poll.accept(request, response(expected[2..].to_vec(), vec![])).unwrap();
    assert_eq!(h.apply::<()>(poll, |actions, first| {
        assert_eq!(first, 2);
        assert_eq!(actions, [2, 3]);
        ReadResult::Ok(2)
    }).unwrap().next, 4);
}

#[test]
fn nested_archive_redirects_partial_replies_and_reordered_callbacks() {
    let h = Harness::new(Start::At(0));
    let expected = blocks(4);
    let mut poll = h.begin();
    let source_request = poll.next_request().unwrap();
    poll.accept(source_request, response(vec![expected[3].clone()],
        vec![redirect(archive(), 0, 2), redirect(Principal::from_slice(&[3]), 2, 1)])).unwrap();
    let first = poll.next_request().unwrap();
    let second = poll.next_request().unwrap();
    // Out-of-order transport completion does not change replay ordering.
    poll.accept(second, response(vec![expected[2].clone()], vec![])).unwrap();
    poll.accept(first, response(vec![], vec![redirect(Principal::from_slice(&[4]), 0, 2)])).unwrap();
    let nested = poll.next_request().unwrap();
    assert_eq!(nested.callback().principal, Principal::from_slice(&[4]));
    poll.accept(nested, response(vec![expected[0].clone()], vec![])).unwrap();
    let seen = RefCell::new(Vec::new());
    assert_eq!(h.apply::<()>(poll, |actions, _| {
        seen.borrow_mut().extend_from_slice(actions);
        ReadResult::Ok(actions.len() as u32)
    }).unwrap().next, 1);
    assert_eq!(*seen.borrow(), vec![0]);
    // A gap at ID 1 prevented applying the later local/archive blocks.
    assert_eq!(h.cursor().hash, Some(expected[0].block.hash()));
}

#[test]
fn malformed_payload_or_parent_never_invokes_application() {
    for broken_parent in [false, true] {
        let h = Harness::new(Start::At(0));
        let mut expected = blocks(4);
        if broken_parent { expected[2].block.phash = Some([8; 32]); }
        else { expected[3].block.payload = vec![255]; }
        let mut poll = h.begin();
        let request = poll.next_request().unwrap();
        poll.accept(request, response(expected, vec![])).unwrap();
        let result = h.apply::<()>(poll, |_, _| panic!("invalid batch applied"));
        assert!(matches!(result, Err(Error::ParentMismatch(2) | Error::InvalidPayload { id: 3, .. })));
        assert_eq!(h.cursor().next, 0);
    }
}

#[test]
fn conflicting_duplicates_wrong_chain_and_foreign_request_are_rejected() {
    let h = Harness::new(Start::At(0));
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    let mut foreign = h.begin();
    let foreign_request = foreign.next_request().unwrap();
    assert_eq!(poll.accept(foreign_request.clone(), response(vec![], vec![])), Err(Error::InvalidRange));
    let mut duplicate = blocks(1);
    duplicate.push(wire::ServiceBlock { id: 0u8.into(), block: Block { payload: vec![9], phash: None } });
    assert_eq!(poll.accept(request, response(duplicate, vec![])), Err(Error::ConflictingBlock(0)));
    assert_eq!(h.apply::<()>(poll, |_, _| panic!()), Err(Error::ConflictingBlock(0)));
    let mut wrong = response(vec![], vec![]).unwrap();
    wrong.chain = 6;
    assert_eq!(foreign.accept(foreign_request, Ok(wrong)), Err(Error::WrongChain));
}

#[test]
fn superseded_polls_cannot_apply_even_when_the_newer_poll_defers() {
    let h = Harness::new(Start::At(0));
    let mut old = h.begin();
    let mut current = h.begin();
    for poll in [&mut old, &mut current] {
        let request = poll.next_request().unwrap();
        poll.accept(request, response(blocks(4), vec![])).unwrap();
    }
    assert_eq!(h.apply::<()>(old, |_, _| panic!("stale callback")), Err(Error::StalePoll));
    assert_eq!(h.apply::<()>(current, |_, _| ReadResult::Ok(0)).unwrap().next, 0);
    assert_eq!(h.cursor().hash, None);
}

#[test]
fn start_last_uses_the_last_block_and_deferred_cursor_survives_restart() {
    let h = Harness::new(Start::Last);
    let mut poll = h.begin();
    let probe = poll.next_request().unwrap();
    assert_eq!(probe.range().length, 0);
    poll.accept(probe, response(vec![], vec![])).unwrap();
    let request = poll.next_request().unwrap();
    assert_eq!(request.range().start, 3);
    poll.accept(request, response(blocks(4)[3..].to_vec(), vec![])).unwrap();
    assert_eq!(h.apply::<()>(poll, |actions, first| {
        assert_eq!(actions, [3]);
        assert_eq!(first, 3);
        ReadResult::Ok(0)
    }).unwrap().next, 3);
    assert!(h.cursor().initialized);
    assert_eq!(h.cursor().hash, None);
}

#[test]
fn failed_or_undrained_requests_do_not_apply_any_actions() {
    let h = Harness::new(Start::At(0));
    let mut poll = h.begin();
    let _request = poll.next_request().unwrap();
    assert_eq!(h.apply::<()>(poll, |_, _| panic!()), Err(Error::OutstandingRequests));
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    poll.fail(request).unwrap();
    assert_eq!(h.apply::<()>(poll, |_, _| panic!()), Err(Error::FailedRequest));
    assert_eq!(h.cursor().next, 0);
}

#[test]
fn unavailable_later_archive_does_not_block_an_earlier_verified_prefix() {
    let h = Harness::new(Start::At(0));
    let expected = blocks(4);
    let mut poll = h.begin();
    let root = poll.next_request().unwrap();
    poll.accept(root, response(expected[..2].to_vec(), vec![redirect(archive(), 2, 2)])).unwrap();
    let archive = poll.next_request().unwrap();
    poll.fail(archive).unwrap();
    assert_eq!(h.apply::<()>(poll, |actions, first| {
        assert_eq!(first, 0);
        assert_eq!(actions, [0, 1]);
        ReadResult::Ok(2)
    }).unwrap().next, 2);
}

#[test]
#[should_panic]
fn acknowledgement_beyond_the_supplied_prefix_traps() {
    let h = Harness::new(Start::At(0));
    let mut poll = h.begin();
    let request = poll.next_request().unwrap();
    poll.accept(request, response(blocks(4), vec![])).unwrap();
    let _ = h.apply::<()>(poll, |_, _| ReadResult::Ok(5));
}
