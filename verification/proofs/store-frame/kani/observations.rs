// Component callers use the real Context/Active/Loan types and complete actual
// methods. Eventual Context/FrameRecords/Core destruction is excluded explicitly.
pub(super) fn frame_controls(store: &Store, other: &Store) {
    let cx = Context::new(store, true);
    let candidate = Context::new(other, false);
    assert!(cx.read_only() && !candidate.read_only(), "actual Context construction fixes read and write modes");
    assert!(cx.loans.get() == 0 && cx.no_loans().is_ok(), "actual Context construction starts at zero loans");
    assert!(cx.records.fixture_empty() && candidate.records.fixture_empty(), "actual Context construction owns empty real FrameRecords");
    let active = Active::enter(&cx).unwrap();
    assert!(ACTIVE.get() == (&cx as *const Context<'_>).cast(), "actual Active stores this live Context pointer");
    assert!(Active::enter(&candidate).err() == Some(Error::ActiveScope), "actual Active excludes candidate from another Core globally");
    let scope = ReadScope { cx: &cx, marker: PhantomData };
    let first = loan(&scope);
    let second = loan(&scope);
    assert!(cx.loans.get() == 2 && cx.no_loans() == Err(Error::Borrowed), "actual Loan tokens block no-loans fence with exact count");
    drop(first);
    assert!(cx.loans.get() == 1 && cx.no_loans() == Err(Error::Borrowed), "actual first Loan drop preserves remaining live loan");
    drop(second);
    assert!(cx.loans.get() == 0 && cx.no_loans().is_ok(), "actual final Loan drop opens no-loans fence");
    kani::cover!(ACTIVE.get() == (&cx as *const Context<'_>).cast(), "reachable actual active Context after balanced loans");
    drop(active);
    assert!(ACTIVE.get().is_null(), "actual Active drop restores global quiescence");
    let next = Active::enter(&candidate).unwrap();
    assert!(ACTIVE.get() == (&candidate as *const Context<'_>).cast(), "actual neighbor Context can enter after prior Active drop");
    kani::cover!(!candidate.read_only(), "reachable actual neighbor write Context");
    drop(next);
    assert_quiescent();
    std::mem::forget(cx); std::mem::forget(candidate);
}
pub(super) fn nested_refusal(store: &Store, other: &Store) -> Result<()> {
    let cx = Context::new(store, true);
    let candidate = Context::new(other, false);
    let active = Active::enter(&cx)?;
    let result = Active::enter(&candidate).map(|_| ());
    drop(active);
    std::mem::forget(cx); std::mem::forget(candidate);
    result
}
pub(super) fn forgotten_fence(store: &Store) -> Result<()> {
    let cx = Context::new(store, false);
    let active = Active::enter(&cx)?;
    let scope = Scope { cx: &cx, marker: PhantomData };
    std::mem::forget(loan(&scope));
    let result = cx.no_loans();
    drop(active);
    std::mem::forget(cx);
    result
}
pub(super) fn retained_resolve(store: &Store, reference: ModuleRef<M>) -> Result<usize> {
    let cx = Context::new(store, true);
    let active = Active::enter(&cx)?;
    let result = cx.resolve(reference);
    drop(active);
    std::mem::forget(cx);
    result
}
