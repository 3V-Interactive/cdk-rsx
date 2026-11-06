#[kani::proof]
#[kani::unwind(5)]
fn actual_inline_constructor_mutation_and_stale_removal() {
    let first_value: usize = kani::any();
    let second_value: usize = kani::any();
    let mut registry = MethodRegistry::default();
    assert!(registry.is_empty() && registry.free_head == 1 && registry.overflow.capacity() == 0,
        "default has no live context or overflow allocation");
    let first = registry.insert(context(ContextKind::Update, first_value));
    assert!(first.slot == 0 && first.generation == NonZeroU32::MIN && registry.live == 1 && registry.free_head == 1,
        "first insertion uses inline generation one and preserves frontier");
    assert!(matches(registry.get(first), ContextKind::Update, first_value), "get retains actual empty update context");
    registry.get_mut(first).unwrap().handles = second_value;
    assert!(matches(registry.get(first), ContextKind::Update, second_value), "get_mut changes the selected live context");
    let removed = registry.remove(first).unwrap();
    assert!(matches(Some(&removed), ContextKind::Update, second_value) && registry.is_empty()
        && registry.inline.generation.unwrap().get() == 2 && registry.overflow.capacity() == 0,
        "remove returns the complete context once and advances inline generation without allocation");
    let before = state(&registry);
    assert!(registry.get(first).is_none() && registry.get_mut(first).is_none() && registry.remove(first).is_none(),
        "stale get get_mut and remove all refuse");
    assert!(state(&registry) == before, "stale removal preserves every represented field");
    assert!(registry.get(MethodId::null()).is_none() && registry.get_mut(MethodId::null()).is_none()
        && registry.remove(MethodId::null()).is_none() && MethodId::null().is_null(), "null id refuses without dereference");
    assert!(state(&registry) == before, "null removal preserves every represented field");
    let second = registry.insert(context(ContextKind::Query, first_value));
    assert!(second.slot == 0 && second.generation.get() == 2 && second != first && registry.live == 1
        && registry.overflow.capacity() == 0, "inline reuse changes identity and keeps zero overflow capacity");
    assert!(matches(registry.get(second), ContextKind::Query, first_value) && registry.get(first).is_none(),
        "reused identity resolves exactly the new real context");
    assert!(registry.remove(second).is_some() && registry.is_empty(), "last removal drains live count");
    kani::cover!(registry.is_empty() && second.slot == first.slot && second != first, "constructed inline reuse and final removal reached");
}
