// Construct owned typed metadata for the conditional method pilot. Global models
// only the Nyxus allocator parameter; no retention/allocator theorem is claimed.
fn fresh_root(domain: u64) -> Root {
    Root { inner: Rc::new_in(RootInner {
        domain, provider_live: Cell::new(true),
        authority: RefCell::new(Authority {
            slots: RetainedVec::new_in(Nyxus), free: 0,
            owners: RetainedVec::new_in(Nyxus), free_owners: 0,
            linear: RetainedVec::new_in(Nyxus),
        }),
    }, Nyxus) }
}
