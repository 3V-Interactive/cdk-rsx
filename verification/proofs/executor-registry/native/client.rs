pub(crate) fn run() {
    let mut registry = MethodRegistry::default();
    for round in 0..128usize {
        let mut ids = Vec::new();
        for index in 0..17usize {
            ids.push(registry.insert(context(ContextKind::Update, round * 100 + index)));
        }
        for (index, id) in ids.iter().enumerate() {
            assert!(matches(registry.get(*id), ContextKind::Update, round * 100 + index));
            registry.get_mut(*id).unwrap().handles += 1;
        }
        for (index, id) in ids.into_iter().enumerate().rev() {
            let removed = registry.remove(id).unwrap();
            assert!(matches(Some(&removed), ContextKind::Update, round * 100 + index + 1));
            assert!(registry.get(id).is_none() && registry.get_mut(id).is_none() && registry.remove(id).is_none());
        }
        assert!(registry.is_empty());
    }
    for raw in [1, 2, u32::MAX - 1, u32::MAX] {
        for index in [0, 1] {
            let generation = NonZeroU32::new(raw).unwrap();
            let mut registry = high_generation_seed(generation, 111, 222);
            let old = MethodId { slot: index, generation };
            registry.remove(old).unwrap();
            let replacement = registry.insert(context(ContextKind::Query, 333));
            assert_ne!(old, replacement);
            assert!(registry.get(old).is_none() && registry.remove(old).is_none());
            assert_eq!(replacement.slot, if raw == u32::MAX { 2 } else { index });
            assert!(matches(registry.get(replacement), ContextKind::Query, 333));
        }
    }
    println!("EXECUTOR_REGISTRY_NATIVE_OK");
}
