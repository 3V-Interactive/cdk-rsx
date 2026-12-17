const KEY: MemoryKey<M> = unsafe { MemoryKey::new() };

fn directory() -> Store {
    let mut directory = PhysicalDirectory::empty(57);
    directory.slots.reserve_exact(1);
    Store {
        directory: RefCell::new(directory),
    }
}

// Observable handoff between a completed retirement and a new allocation.
fn vacant(store: &Store, slab: &transient::Witness, old: ModuleRef<M>) -> bool {
    let expected = Identity {
        namespace: 57,
        slot: 0,
        generation: 1,
    };
    slab.available()
        && old.identity == expected
        && old.binding_epoch == 1
        && old.pointer == slab.base() + 48
        && store.directory(|d| {
            d.namespace == 57
                && d.next_generation == 1
                && d.free_head == 1
                && d.root_slot == 0
                && d.root_generation == 0
                && d.slots.len() == 1
                && d.slots[0].generation == 1
                && d.slots[0].binding_epoch == 1
                && d.slots[0].pointer == 0
                && d.slots[0].parent == Identity::NONE
                && d.slots[0].semantic == M::CONTRACT
                && d.slots[0].physical == M::physical_contract()
                && d.slots[0].state == VACANT
        })
}

fn first_lifetime(cx: &scope::Context<'_>, slab: &transient::Witness, value: u64) -> ModuleRef<M> {
    let access = cx.access();
    let old = access.create(&KEY, value).unwrap().reference();
    assert!(
        old.pointer == slab.base() + 48
            && old.identity.slot == 0
            && slab.state() == (2, 2, u16::MAX)
            && slab.untouched(),
        "a bump allocation publishes the typed cell next to the live sentinel"
    );
    assert!(
        *old.read(&access, &KEY).unwrap() == value,
        "the first registered cell reads its own payload"
    );
    cx.retire_last();
    assert!(
        matches!(old.read(&access, &KEY), Err(Error::Stale))
            && cx.quiescent()
            && cx
                .store
                .directory(|d| d.free_head == 1 && d.slots[0].state == VACANT),
        "retiring the old cell invalidates its directory entry before reissue"
    );
    old
}

#[kani::proof]
#[kani::unwind(4)]
fn same_address() {
    transient::with_span(true, |slab| {
        let after = kani::any::<u64>();
        let store = directory();
        store.directory(|d| {
            d.next_generation = 1;
            d.free_head = 1;
            d.slots.push(Slot {
                generation: 1,
                pointer: 0,
                binding_epoch: 1,
                semantic: M::CONTRACT,
                physical: M::physical_contract(),
                parent: Identity::NONE,
                state: VACANT,
            });
        });
        let old = ModuleRef::<M> {
            identity: Identity {
                namespace: 57,
                slot: 0,
                generation: 1,
            },
            pointer: slab.base() + 48,
            binding_epoch: 1,
            marker: PhantomData,
        };
        let cx = scope::Context::write_frame(&store);
        assert!(
            cx.quiescent() && vacant(&store, slab, old),
            "reissue starts at the same vacant directory and slab state"
        );
        let s = cx.access();
        let installed = s.create(&KEY, after).unwrap().reference();
        let current = selected_bind::<M>(
            store.slot(installed.identity),
            installed.identity,
            |range| slab.base() <= range.start && range.end <= slab.base() + 256,
        )
        .unwrap();
        assert!(
            current.identity.slot == old.identity.slot
                && current.identity.generation == 2
                && old.identity.generation == 1
                && current.binding_epoch == old.binding_epoch
                && current.pointer == old.pointer
                && installed.pointer == old.pointer
                && slab.state() == (2, 2, u16::MAX),
            "free-list reuse keeps the same address slot and epoch but advances generation"
        );
        let mut writer = current.write(&s, &KEY).unwrap();
        assert!(*writer == after, "replacement cell owns the new value");
        let stale = matches!(old.read(&s, &KEY), Err(Error::Stale))
            && matches!(old.write(&s, &KEY), Err(Error::Stale));
        *writer = !after;
        drop(writer);
        assert!(
            *current.read(&s, &KEY).unwrap() == !after && slab.untouched(),
            "fresh writes preserve the live neighbor"
        );
        cx.retire_last();
        assert!(
            cx.quiescent()
                && slab.state() == (1, 2, 1)
                && slab.untouched()
                && matches!(current.read(&s, &KEY), Err(Error::Stale)),
            "both owners retire with no outstanding loans"
        );
        kani::cover!(after == 0, "zero payload reaches address reuse");
        kani::cover!(after == u64::MAX, "maximum payload reaches address reuse");
        assert!(
            stale,
            "old generation is stale before touching the busy replacement"
        );
    })
}

#[kani::proof]
#[kani::unwind(4)]
fn released_slot() {
    transient::with_span(false, |slab| {
        let store = directory();
        let cx = scope::Context::write_frame(&store);
        let before = kani::any::<u64>();
        let old = first_lifetime(&cx, slab, before);
        // Observe the list head before requesting another allocation.
        kani::cover!(before == u64::MAX, "maximum payload reaches retirement");
        assert!(
            vacant(&store, slab, old),
            "free-list head names the retired physical slot"
        );
    })
}

// Both Contexts use the same Store and span. The old handle comes from the
// first create and the directory and free list stay live between frames.
#[kani::proof]
#[kani::unwind(4)]
fn joined() {
    transient::with_span(false, |slab| {
        let before = kani::any::<u64>();
        let after = kani::any::<u64>();
        let store = directory();
        let old = {
            let frame = scope::Context::write_frame(&store);
            let scope = frame.access();
            let old = scope.create(&KEY, before).unwrap().reference();
            assert!(
                *old.read(&scope, &KEY).unwrap() == before && slab.untouched(),
                "old owner and adjacent sentinel read back before release"
            );
            frame.retire_last();
            assert!(
                frame.quiescent() && vacant(&store, slab, old),
                "old cell publishes its vacant state in the original span"
            );
            old
        };
        let cx = scope::Context::write_frame(&store);
        let scope = cx.access();
        let current = scope.create(&KEY, after).unwrap().reference();
        assert!(
            current.pointer == old.pointer
                && current.identity.slot == old.identity.slot
                && current.identity.namespace == old.identity.namespace
                && current.binding_epoch == old.binding_epoch
                && slab.state() == (2, 2, u16::MAX),
            "reissue reuses the exact slot and address"
        );
        let mut writer = current.write(&scope, &KEY).unwrap();
        assert!(*writer == after, "reissued cell owns its replacement payload");
        let read = matches!(old.read(&scope, &KEY), Err(Error::Stale));
        let write = matches!(old.write(&scope, &KEY), Err(Error::Stale));
        *writer = !after;
        drop(writer);
        assert!(
            *current.read(&scope, &KEY).unwrap() == !after && slab.untouched(),
            "second owner keeps its own write and the live neighbor"
        );
        cx.retire_last();
        assert!(
            cx.quiescent() && slab.available(),
            "reissued cell returns to the same slab with no live loans"
        );
        kani::cover!(before == after, "equal payloads reach the second retirement");
        kani::cover!(before != after, "distinct payloads reach the second retirement");
        assert!(
            read && write && current.identity.generation == 2,
            "reissue advances generation and rejects stale access while the replacement is busy"
        );
    })
}
