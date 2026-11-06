#[kani::proof]
#[kani::unwind(3)]
fn actual_supplied_inline_generation_transition_and_retirement() {
    let raw: u32 = kani::any();
    kani::assume(raw != 0);
    let generation = NonZeroU32::new(raw).unwrap();
    let a: usize = kani::any();
    let b: usize = kani::any();
    let mut registry = high_generation_seed(generation, a, b);
    let old = MethodId { slot: 0, generation };
    let neighbor = MethodId { slot: 1, generation };
    let removed = registry.remove(old).unwrap();
    assert!(matches(Some(&removed), ContextKind::Update, a) && registry.live == 1 && registry.free_head == 2,
        "supplied inline removal returns context once with unchanged overflow frontier");
    assert!(registry.inline.generation == raw.checked_add(1).and_then(NonZeroU32::new)
        && registry.inline.context.is_none(), "full-width generation advances or retires exactly");
    let before = state(&registry);
    assert!(registry.get(old).is_none() && registry.get_mut(old).is_none() && registry.remove(old).is_none()
        && state(&registry) == before, "supplied old inline generation refuses without side effects");
    let replacement = registry.insert(context(ContextKind::Query, a));
    assert!(matches(registry.get(neighbor), ContextKind::Query, b) && matches(registry.get(replacement), ContextKind::Query, a)
        && registry.live == 2 && registry.get(old).is_none(), "arbitrary generation replacement preserves complete neighbor and stale refusal");
    if raw == u32::MAX {
        assert!(registry.inline.generation.is_none() && replacement.slot == 2 && replacement.generation == NonZeroU32::MIN
            && registry.free_head == 3 && registry.overflow.len() == 2, "exhausted inline retires permanently while insertion uses fresh overflow");
    } else {
        assert!(replacement.slot == 0 && replacement.generation.get() == raw + 1 && registry.free_head == 2
            && registry.overflow.len() == 1, "nonexhausted inline reuses same slot with distinct full-width generation");
    }
    kani::cover!(raw == u32::MAX && replacement.slot == 2, "maximum inline generation retirement reached");
    kani::cover!(raw < u32::MAX && replacement.slot == 0, "nonmaximum full-width inline reuse reached");
}

#[kani::proof]
#[kani::unwind(3)]
fn actual_supplied_overflow_generation_transition_and_retirement() {
    let raw: u32 = kani::any();
    kani::assume(raw != 0);
    let generation = NonZeroU32::new(raw).unwrap();
    let a: usize = kani::any();
    let b: usize = kani::any();
    let mut registry = high_generation_seed(generation, a, b);
    let old = MethodId { slot: 1, generation };
    let neighbor = MethodId { slot: 0, generation };
    let removed = registry.remove(old).unwrap();
    assert!(matches(Some(&removed), ContextKind::Query, b) && registry.live == 1
        && registry.overflow[0].context.is_none(), "supplied overflow removal returns the real context once");
    assert!(registry.overflow[0].generation == raw.checked_add(1).and_then(NonZeroU32::new),
        "overflow generation advances or retires at full u32 width");
    let before = state(&registry);
    assert!(registry.get(old).is_none() && registry.get_mut(old).is_none() && registry.remove(old).is_none()
        && state(&registry) == before, "supplied old overflow id refuses without changing any represented field");
    let replacement = registry.insert(context(ContextKind::Update, b));
    assert!(matches(registry.get(neighbor), ContextKind::Update, a) && matches(registry.get(replacement), ContextKind::Update, b)
        && registry.live == 2 && registry.get(old).is_none(), "overflow generation transition preserves inline neighbor and stale refusal");
    if raw == u32::MAX {
        assert!(registry.overflow[0].generation.is_none() && replacement.slot == 2 && replacement.generation == NonZeroU32::MIN
            && registry.free_head == 3 && registry.overflow[0].next_free == 2,
            "exhausted overflow is excluded from free chain and insertion allocates next slot");
    } else {
        assert!(replacement.slot == 1 && replacement.generation.get() == raw + 1 && registry.free_head == 2
            && registry.overflow.len() == 1 && registry.overflow[0].next_free == 2,
            "ordinary overflow generation is pushed and popped with exact previous frontier");
    }
    kani::cover!(raw == u32::MAX && replacement.slot == 2, "maximum overflow generation retirement reached");
    kani::cover!(raw < u32::MAX && replacement.slot == 1, "nonmaximum full-width overflow reuse reached");
}
