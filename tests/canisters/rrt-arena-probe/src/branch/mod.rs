pub mod memory;
use crate::leaf::{self, Version as LeafVersion};
use cdk_rsx_store::{Access, Detached, ModuleMemory, ModuleRef, Result, Scope, Upgrade};
pub trait Version: ModuleMemory {
    fn create<'s>(cx: &Scope<'s>, seed: u64) -> Result<Detached<'s, Self>>;
    fn value(cx: &impl Access, memory: ModuleRef<Self>) -> Result<u64>;
    fn attach_nested<'s>(
        cx: &Scope<'s>,
        memory: ModuleRef<Self>,
        child: Detached<'s, Self>,
    ) -> Result<()>;
}
macro_rules! operations {
    ($v:ident $(,$extra:ident=$initial:expr)?) => {
        impl Version for memory::$v::Memory {
            fn create<'s>(cx:&Scope<'s>,seed:u64)->Result<Detached<'s,Self>> {
                let branch=cx.create(&memory::$v::KEY,memory::$v::State{value:seed $(,$extra:$initial)?})?;
                let child=leaf::memory::$v::Memory::create(cx,seed+1)?;
                branch.reference().children(cx,&memory::$v::KEY)?.leaf.attach(cx,child)?; Ok(branch)
            }
            fn value(cx:&impl Access,memory:ModuleRef<Self>)->Result<u64> {
                let child=memory.children(cx,&memory::$v::KEY)?.leaf.reference(cx)?.unwrap();
                Ok(memory.read(cx,&memory::$v::KEY)?.value+leaf::memory::$v::Memory::snapshot(cx,child)?.value)
            }
            fn attach_nested<'s>(cx:&Scope<'s>,memory:ModuleRef<Self>,child:Detached<'s,Self>)->Result<()> {
                memory.children(cx,&memory::$v::KEY)?.nested.attach(cx,child)?; Ok(())
            }
        }
    };
}
operations!(v1);
operations!(v2, added = 800);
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
                added: 800,
            })
        },
        |up, old, new| {
            if let Some(child) = old.leaf.take(up.scope())? {
                new.leaf.attach(up.scope(), leaf::upgrade(up, child)?)?;
            }
            if let Some(child) = old.nested.take(up.scope())? {
                new.nested.attach(up.scope(), upgrade(up, child)?)?;
            }
            Ok(())
        },
    )
}
