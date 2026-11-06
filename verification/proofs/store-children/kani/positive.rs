#[kani::proof]
#[kani::unwind(36)]
fn actual_created_root_binds_both_actual_child_fields() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        let ticket = create(scope, 0, value);
        let root = ticket.reference();
        scope.cx.make_root(ticket)?;
        assert!(store.root() == root.identity && store.slot(root.identity)?.state == backend::ROOT,
            "actual create and make_root publish one root");
        assert!(scope.cx.fixture_pending(root.identity) == 0, "published root leaves pending retirement");
        let fields = root.children(scope, &KEY)?;
        assert!(fields.child.fixture_owner() == root.identity && fields.sibling.fixture_owner() == root.identity,
            "actual generated group binds both fields to this root");
        assert!(fields.child.fixture_identity().is_none() && fields.sibling.fixture_identity().is_none(),
            "new root starts with two empty owning fields");
        assert!(root.read(scope, &KEY)?.scalar == value, "created root preserves its value");
        kani::cover!(value == 255 && store.root() == root.identity, "maximum-value root construction reachable");
        Ok(())
    }).unwrap();
    assert!(DROPS.get() == [0; 6] && live_range_count() == 2, "actual root and directory remain owned");
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_global_observer_refuses_wrong_and_retired_ranges() {
    let owner = Box::new_in(73u64, Nyxus);
    let start = (&*owner as *const u64).expose_provenance();
    let end = start + std::mem::size_of::<u64>();
    assert!(cdk_rsx_engine_nyxus::contains(start..end), "real allocation supplies exact containment");
    assert!(!cdk_rsx_engine_nyxus::contains(start..end + 1), "observer rejects extent outside actual owner");
    assert!(*owner == 73 && live_range_count() == 1, "observing containment preserves the owner");
    kani::cover!(cdk_rsx_engine_nyxus::contains(start..end), "real observed allocation is reachable");
    drop(owner);
    assert!(!cdk_rsx_engine_nyxus::contains(start..end) && live_range_count() == 0,
        "released allocation cannot supply containment");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_created_orphan_retires_once_despite_returned_error() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let identity = Cell::new(Identity::NONE);
    let result: Result<()> = fixture_write(&store, |scope| {
        let ticket = create(scope, 0, value);
        identity.set(ticket.reference().identity);
        assert!(scope.cx.fixture_pending(ticket.reference().identity) == 1,
            "actual created orphan enters pending retirement once");
        assert!(ticket.reference().read(scope, &KEY)?.scalar == value,
            "created orphan preserves its specified value");
        std::mem::forget(ticket);
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "ordinary error is retained after pending prefix");
    assert!(matches!(store.slot(identity.get()), Err(Error::Stale)), "retired orphan has no live directory entry");
    assert!(DROPS.get() == [1, 0, 0, 0, 0, 0], "created typed orphan destroys exactly once");
    kani::cover!(value == 255 && DROPS.get()[0] == 1, "maximum-value orphan retirement is reachable");
    drop(store);
    drop(directory);
    assert!(live_range_count() == 0, "orphan and directory allocations are returned");
    scope::assert_quiescent();
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_replacement_preserves_supplied_tree_and_pending() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 6);
    let tree = SuppliedTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        let ticket = create(scope, 4, 91);
        let successor = ticket.reference();
        let old = tree.root.fields().child.attach(scope, ticket)?.unwrap();
        assert!(old.reference().identity == tree.child.identity(), "replacement returns exact old child ticket");
        assert!(tree.root.fields().child.fixture_identity() == successor.identity,
            "actual field names the replacement child");
        let current = store.slot(successor.identity)?;
        let displaced = store.slot(tree.child.identity())?;
        assert!(current.state == backend::ATTACHED && current.parent == tree.root.identity(),
            "replacement directory edge names root");
        assert!(displaced.state == backend::DETACHED && displaced.parent.is_none(),
            "displaced directory edge is detached");
        assert!(cx.fixture_pending(successor.identity) == 0 && cx.fixture_pending(tree.child.identity()) == 1,
            "replacement transfers exact pending responsibility");
        assert!(store.slot(tree.grandchild.identity())?.parent == tree.child.identity()
            && tree.child.fields().child.fixture_identity() == tree.grandchild.identity(),
            "displaced subtree retains its grandchild");
        assert!(tree.root.fields().sibling.fixture_identity() == tree.sibling.identity()
            && store.slot(tree.sibling.identity())?.parent == tree.root.identity(), "unrelated sibling edge is framed");
        assert!(tree.root.scalar() == value && tree.sibling.scalar() == 73 && tree.grandchild.scalar() == 41,
            "replacement preserves parent sibling and grandchild payloads");
        assert!(DROPS.get() == [0; 6], "replacement retires no live cell");
        kani::cover!(value == 255 && cx.fixture_pending_len() == 1, "maximum-value replacement is reachable");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_take_preserves_supplied_tree_and_pending() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        let child = tree.root.fields().child.take(scope)?.unwrap();
        assert!(child.reference().identity == tree.child.identity(), "take returns exact owned child ticket");
        assert!(tree.root.fields().child.fixture_identity().is_none(), "take clears the actual owning field");
        let slot = store.slot(tree.child.identity())?;
        assert!(slot.state == backend::DETACHED && slot.parent.is_none() && cx.fixture_pending(tree.child.identity()) == 1,
            "take publishes exact detached pending owner");
        assert!(tree.root.fields().child.take(scope)?.is_none() && cx.fixture_pending_len() == 1,
            "repeated empty take adds no pending owner");
        assert!(tree.child.fields().child.fixture_identity() == tree.grandchild.identity()
            && store.slot(tree.grandchild.identity())?.parent == tree.child.identity(), "take preserves detached subtree");
        assert!(tree.root.fields().sibling.fixture_identity() == tree.sibling.identity()
            && tree.root.scalar() == value && tree.sibling.scalar() == 73, "take preserves sibling and payloads");
        assert!(DROPS.get() == [0; 6], "take retires no cell before pending drain");
        kani::cover!(value == 255 && slot.state == backend::DETACHED, "maximum-value take is reachable");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_cycle_and_wrong_owner_refuse_before_publication() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    let other = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    supplied_detached_child(&cx, &tree);
    cx.fixture_transition(|scope| {
        let refused = cx.fixture_try_detach::<Node>(tree.grandchild.identity(), tree.sibling.identity());
        assert!(matches!(refused, Err(Error::WrongOwner)), "wrong owner refuses before detachment");
        assert!(store.slot(tree.sibling.identity())?.parent == tree.root.identity(),
            "wrong-owner refusal preserves sibling directory edge");
        let ancestor = scope.cx.fixture_ticket(tree.child.reference);
        let refused = tree.grandchild.fields().child.attach(scope, ancestor);
        assert!(matches!(refused, Err(Error::Cycle)), "actual ancestor walk rejects a descendant cycle");
        assert!(tree.grandchild.fields().child.fixture_identity().is_none()
            && store.slot(tree.child.identity())?.state == backend::DETACHED,
            "cycle refusal publishes no new owning edge");
        assert!(cx.fixture_pending(tree.child.identity()) == 1
            && store.slot(tree.grandchild.identity())?.parent == tree.child.identity(),
            "cycle refusal preserves the preexisting detached subtree");
        let candidate = scope.cx.fixture_ticket(tree.child.reference);
        let refused = other.fixture_try_attach(tree.root.identity(), candidate);
        assert!(refused == Err(Error::WrongOwner), "different actual Context refuses a foreign ticket first");
        assert!(cx.fixture_pending_len() == 1 && other.fixture_pending_len() == 0,
            "wrong-context refusal preserves source pending responsibility");
        assert!(tree.root.scalar() == value && tree.sibling.scalar() == 73 && DROPS.get() == [0; 6],
            "refusals preserve live payloads and destruction counts");
        kani::cover!(value == 255 && cx.fixture_pending_len() == 1, "all ownership refusals are reachable");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_attach_preserves_supplied_tree_and_pending() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    supplied_detached_child(&cx, &tree);
    cx.fixture_transition(|scope| {
        let ticket = scope.cx.fixture_ticket(tree.child.reference);
        assert!(tree.root.fields().child.attach(scope, ticket)?.is_none(), "empty field accepts one detached owner");
        assert!(tree.root.fields().child.fixture_identity() == tree.child.identity(), "attached field names exact child");
        let slot = store.slot(tree.child.identity())?;
        assert!(slot.state == backend::ATTACHED && slot.parent == tree.root.identity(),
            "actual directory names exact attached parent");
        assert!(cx.fixture_pending_len() == 0, "attached owner leaves pending retirement exactly once");
        assert!(tree.child.fields().child.fixture_identity() == tree.grandchild.identity()
            && store.slot(tree.grandchild.identity())?.parent == tree.child.identity(), "attachment preserves child subtree");
        assert!(tree.root.fields().sibling.fixture_identity() == tree.sibling.identity()
            && tree.root.scalar() == value && tree.sibling.scalar() == 73 && tree.grandchild.scalar() == 41,
            "attachment frames parent sibling and grandchild values");
        assert!(DROPS.get() == [0; 6], "attachment destroys no live owner");
        kani::cover!(value == 255 && slot.state == backend::ATTACHED, "maximum-value attachment is reachable");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_clear_preserves_supplied_subtree_and_sibling() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        tree.root.fields().child.clear(scope)?;
        let slot = store.slot(tree.child.identity())?;
        assert!(tree.root.fields().child.fixture_identity().is_none(), "clear empties the actual owning field");
        assert!(slot.state == backend::DETACHED && slot.parent.is_none() && cx.fixture_pending(tree.child.identity()) == 1,
            "clear retains exact detached pending responsibility");
        assert!(tree.child.fields().child.fixture_identity() == tree.grandchild.identity()
            && store.slot(tree.grandchild.identity())?.parent == tree.child.identity(), "clear preserves pending child subtree");
        assert!(tree.root.fields().sibling.fixture_identity() == tree.sibling.identity()
            && tree.root.scalar() == value && tree.sibling.scalar() == 73 && DROPS.get() == [0; 6],
            "clear preserves sibling payload and live owner counts");
        kani::cover!(value == 255 && slot.state == backend::DETACHED, "maximum-value clear is reachable");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}
