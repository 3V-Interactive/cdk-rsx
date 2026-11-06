use cdk_rsx_store::*;
struct Root;
const KEY: MemoryKey<Root> = unsafe { MemoryKey::new() };
unsafe impl ModuleMemory for Root {
    type Data=u64; type Children=(); const CONTRACT:[u8;32]=[1;32];
    fn physical_contract()->[u8;32] { [2;32] }
}
fn main() {
    let actor=Store::default().install(&KEY,|scope|scope.create(&KEY,1)).unwrap();
    actor.read(|scope, root| {
        let _write = root.write(scope, &KEY)?;
        Ok(())
    }).unwrap();
}
