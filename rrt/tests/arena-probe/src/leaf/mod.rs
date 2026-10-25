//! Owner-private records. Parents use these operations, never a data key.
pub mod memory;
use cdk_rsx_collections::nyxus::{Rc, Vec};
use cdk_rsx_store::{Access, Detached, ModuleMemory, ModuleRef, Result, Scope, Upgrade};
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, cdk_rsx::WireType)]
pub struct Snapshot {
    pub value: u64,
    pub len: u64,
    pub checksum: u64,
    pub strong: u64,
    pub buffer: u64,
    pub added: u64,
}
pub trait Version: ModuleMemory {
    fn create<'s>(cx: &Scope<'s>, seed: u64) -> Result<Detached<'s, Self>>;
    fn snapshot(cx: &impl Access, memory: ModuleRef<Self>) -> Result<Snapshot>;
    fn alias(cx: &impl Access, memory: ModuleRef<Self>) -> Result<Rc<Vec<u8>>>;
    fn add(cx: &Scope<'_>, memory: ModuleRef<Self>, value: u64) -> Result<()>;
}
macro_rules! operations {
    ($v:ident,$added:expr $(,$extra:ident=$initial:expr)?) => {
        impl Version for memory::$v::Memory {
            fn create<'s>(cx:&Scope<'s>,seed:u64)->Result<Detached<'s,Self>> {
                let bytes=(0..2048).map(|n|(seed.wrapping_add(n)%251) as u8).collect::<Vec<_>>();
                cx.create(&memory::$v::KEY,memory::$v::State {value:seed,bytes:Rc::new(bytes) $(,$extra:$initial)?})
            }
            fn snapshot(cx:&impl Access,memory:ModuleRef<Self>)->Result<Snapshot> {
                let state=memory.read(cx,&memory::$v::KEY)?;
                Ok(Snapshot{value:state.value,len:state.bytes.len() as u64,
                    checksum:state.bytes.iter().fold(0u64,|a,b|a.wrapping_mul(31).wrapping_add(u64::from(*b))),
                    strong:Rc::strong_count(&state.bytes) as u64,buffer:state.bytes.as_ptr().addr() as u64,added:($added)(&state)})
            }
            fn alias(cx:&impl Access,memory:ModuleRef<Self>)->Result<Rc<Vec<u8>>> {
                Ok(memory.read(cx,&memory::$v::KEY)?.bytes.clone())
            }
            fn add(cx:&Scope<'_>,memory:ModuleRef<Self>,value:u64)->Result<()> {
                memory.write(cx,&memory::$v::KEY)?.value+=value; Ok(())
            }
        }
    };
}
operations!(v1, |_: &memory::v1::State| 0);
operations!(v2, |s: &memory::v2::State| s.added, added = 700);
pub fn upgrade<'s>(
    up: &Upgrade<'s>,
    old: Detached<'s, memory::v1::Memory>,
) -> Result<Detached<'s, memory::v2::Memory>> {
    up.convert(
        old,
        &memory::v1::KEY,
        &memory::v2::KEY,
        |_, old| {
            Ok(memory::v2::State {
                value: old.value,
                bytes: old.bytes,
                added: 700,
            })
        },
        |_, _, _| Ok(()),
    )
}
