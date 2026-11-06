// Read-only observations into actual frame state; no fixture replaces a carrier.
pub(super) fn loans(access: &impl Access) -> usize { context(access).loans.get() }
pub(super) fn fence(access: &impl Access) -> Result<()> { context(access).no_loans() }
pub(super) fn active_matches(access: &impl Access) -> bool {
    ACTIVE.get() == (context(access) as *const Context<'_>).cast()
}
pub(super) fn forgotten_fence(store: &Store) -> Result<()> {
    // Deliberately stop before execute_write's fatal completion. The native
    // complement checks that completion really traps for this misuse.
    let cx = Context::new(store, false);
    let _active = Active::enter(&cx)?;
    let scope = Scope { cx: &cx, marker: PhantomData };
    std::mem::forget(loan(&scope));
    cx.no_loans()
}
pub(super) fn mode(access: &impl Access) -> bool { context(access).read_only() }
pub(super) fn admit_pending(scope: &Scope<'_>, pointer: *mut PhysicalModule<M>) -> ModuleRef<M> {
    // Caller supplies a uniquely owned initialized Box and transfers its exact
    // destructor permission. This is not a proof of Scope::create registration.
    let pointer = pointer.expose_provenance();
    let identity = scope.cx.store.directory(|d| fixture_insert(d, pointer, M::physical_contract())).unwrap();
    scope.cx.pending.borrow_mut().push(Pending { identity, destroy: release::<M> });
    ModuleRef { identity, pointer, binding_epoch: 1, marker: PhantomData }
}
pub(super) fn records_empty(access: &impl Access) -> bool {
    context(access).records.fixture_empty()
}
