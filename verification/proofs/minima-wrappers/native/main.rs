use cdk_rsx_engine_minima::{Arena, BLOCK_BYTES};
use cdk_rsx_platform::memory::{Memory, MemoryResult as Result, VecMemory};
use std::{cell::Cell, rc::Rc};

struct Tracked {
    memory: VecMemory,
    drops: Rc<Cell<usize>>,
}
impl Drop for Tracked {
    fn drop(&mut self) { self.drops.set(self.drops.get()+1); }
}
unsafe impl Memory for Tracked {
    fn len(&self)->u64 { self.memory.len() }
    fn grow_to(&mut self,len:u64)->Result<()> { self.memory.grow_to(len) }
    fn read(&self,at:u64,out:&mut[u8])->Result<()> { self.memory.read(at,out) }
    fn write(&mut self,at:u64,input:&[u8])->Result<()> { self.memory.write(at,input) }
}
fn image(drops:&Rc<Cell<usize>>)->Tracked {
    Tracked {memory:VecMemory::new(),drops:Rc::clone(drops)}
}
fn main() {
    let drops=Rc::new(Cell::new(0));
    let arena=Arena::format(image(&drops)).unwrap();
    if std::env::args().nth(1).as_deref()==Some("duplicate-view") {
        let _first=arena.hylix_memory();
        let _second=arena.hylix_memory();
        unreachable!("duplicate Hylix view was admitted");
    }
    let root=arena.root();
    let mut linear=arena.hylix_memory();
    linear.grow_to(BLOCK_BYTES).unwrap();
    linear.write(73,&[91]).unwrap();
    for len in [0,1,4096,BLOCK_BYTES-1,BLOCK_BYTES] { linear.grow_to(len).unwrap(); }
    assert_eq!(linear.len(),BLOCK_BYTES);
    drop(linear);
    assert_eq!(drops.get(),0);
    let memory=arena.into_memory().unwrap();
    assert_eq!(drops.get(),0);
    let mut byte=[0];
    memory.read(BLOCK_BYTES+73,&mut byte).unwrap();
    assert_eq!(byte,[91]);
    // Source open's live-provider check confirms that into_memory released the
    // previous provider lease while transferring the same sole byte capability.
    let reopened=Arena::open(memory,root).unwrap();
    let linear=reopened.hylix_memory();
    linear.read(73,&mut byte).unwrap();
    assert_eq!(byte,[91]);
    assert!(reopened.into_memory().is_err());
    assert_eq!(drops.get(),0,"a live wrapper retains the physical backend");
    drop(linear);
    assert_eq!(drops.get(),1,"the final wrapper destroys the backend once");
    println!("MINIMA_WRAPPERS_NATIVE_PROVIDER_OK");
}
