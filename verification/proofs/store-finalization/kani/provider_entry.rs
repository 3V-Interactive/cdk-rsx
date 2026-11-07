// Explicit supplied entry seam. The caller's exclusive Storage loan remains
// borrowed by Entry until actual Reset ends. This does not prove enter/using.
pub(crate) struct SuppliedEntry<'a> {
    _reset: Reset,
    _owner: std::marker::PhantomData<&'a mut dyn Storage>,
}
pub(crate) fn supplied_entry(storage: &mut dyn Storage) -> SuppliedEntry<'_> {
    let pointer: *mut (dyn Storage + 'static) =
        unsafe { std::mem::transmute(storage as *mut dyn Storage) };
    PROVIDER_ACTIVE.with(|slot| {
        assert!(slot.borrow().is_none(), "supplied provider entry starts without another live provider");
        *slot.borrow_mut() = Some(Active::Write(pointer));
    });
    assert!(EPOCH.get() == 0 && LOANS.get() == 0 && !QUARANTINED.get(), "supplied provider entry starts quiescent and unpoisoned");
    EPOCH.set(1);
    SuppliedEntry { _reset: Reset, _owner: std::marker::PhantomData }
}
