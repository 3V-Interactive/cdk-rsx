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
