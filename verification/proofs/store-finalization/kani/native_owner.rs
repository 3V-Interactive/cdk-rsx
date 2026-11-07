// Two actual Global-owned module cells exercise the real retained directory,
// ticket, pending-destructor and typed Box retirement machinery.
thread_local! {
    static NATIVE_DROPS: Cell<u8> = const { Cell::new(0) };
    static EXTERIOR_DROPS: Cell<u8> = const { Cell::new(0) };
    static NATIVE_SCALAR: Cell<u8> = const { Cell::new(0) };
    static NATIVE_IN_STORE: Cell<bool> = const { Cell::new(false) };
}
struct NativeData { payload: Box<u8> }
impl Drop for NativeData {
    fn drop(&mut self) {
        NATIVE_DROPS.set(NATIVE_DROPS.get() + 1);
        NATIVE_SCALAR.set(*self.payload);
        NATIVE_IN_STORE.set(scope::with_current(|_| ()).is_some());
    }
}
struct ExteriorData { payload: Box<u8> }
impl Drop for ExteriorData {
    fn drop(&mut self) { EXTERIOR_DROPS.set(EXTERIOR_DROPS.get() + 1); }
}
struct ExteriorModule;
unsafe impl NyxusData for ExteriorData { const __NYXUS_POLICY: [u8;32] = [2;32]; }
unsafe impl ModuleMemory for ExteriorModule {
    type Data = ExteriorData;
    type Children = ();
    const CONTRACT: [u8;32] = [2;32];
    fn physical_contract() -> [u8;32] { [12;32] }
}
const EXTERIOR_KEY: MemoryKey<ExteriorModule> = unsafe { MemoryKey::new() };
struct NativeModule;
unsafe impl NyxusData for NativeData { const __NYXUS_POLICY: [u8;32] = [1;32]; }
unsafe impl ModuleMemory for NativeModule {
    type Data = NativeData;
    type Children = ();
    const CONTRACT: [u8;32] = [1;32];
    fn physical_contract() -> [u8;32] { [11;32] }
}
const NATIVE_KEY: MemoryKey<NativeModule> = unsafe { MemoryKey::new() };
