// Finite public SDK lifecycle witness. Native test module tags are not ABI
// certificates; the actual Arena, Store, guards, frame finish and Drop execute.
use cdk_rsx_store::{hylix,MemoryKey,ModuleMemory,Store,Error};
use cdk_rsx_engine_hylix::Arena;
use cdk_rsx_platform::memory::VecMemory;
struct Module;
unsafe impl ModuleMemory for Module {
    type Data=hylix::Record<u64>;type Children=();const CONTRACT:[u8;32]=[23;32];
    fn physical_contract()->[u8;32]{[31;32]}
}
unsafe impl hylix::ModuleMemory for Module {type HylixData=u64;}
const KEY:MemoryKey<Module>=unsafe{MemoryKey::new()};
fn main(){
    let value:u64=std::env::args().nth(1).unwrap().parse().unwrap();
    let arena=Arena::format(VecMemory::new(),[41;32]).unwrap();
    let store=Store::default().with_hylix(arena).unwrap();
    let actor=store.install(&KEY,|scope|hylix::create(scope,&KEY,17)).unwrap();
    let error=actor.with(|scope,root|{
        let mut write=hylix::write(root,scope,&KEY)?;assert_eq!(*write,17);*write=value;
        assert!(matches!(hylix::read(root,scope,&KEY),Err(Error::Borrowed)));
        drop(write);Err::<(),_>(Error::WrongOwner)
    });
    assert!(matches!(error,Err(Error::WrongOwner)));
    actor.read(|scope,root|{
        let first=hylix::read(root,scope,&KEY)?;let second=hylix::read(root,scope,&KEY)?;
        assert_eq!(*first,value);assert_eq!(*second,value);
        assert_eq!(&*first as *const u64,&*second as *const u64);Ok(())
    }).unwrap();
    actor.with(|scope,root|{
        let read=hylix::read(root,scope,&KEY)?;
        assert!(matches!(hylix::write(root,scope,&KEY),Err(Error::Borrowed)));drop(read);
        let mut write=hylix::write(root,scope,&KEY)?;*write=value+1;drop(write);Ok(())
    }).unwrap();
    actor.read(|scope,root|{assert_eq!(*hylix::read(root,scope,&KEY)?,value+1);Ok(())}).unwrap();
    drop(actor);drop(store);
    println!("STORE_DIRTY_NATIVE_OK");
}
