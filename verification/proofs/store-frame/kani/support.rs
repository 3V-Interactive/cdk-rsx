const KEY: MemoryKey<M> = unsafe { MemoryKey::new() };
fn installed(value: u64) -> Actor<M> {
    Store::default().install(&KEY, |scope| scope.create(&KEY, value)).unwrap()
}
