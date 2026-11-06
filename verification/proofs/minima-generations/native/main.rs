use cdk_rsx_engine_minima::{Arena, Collection, CollectionId, Fixed, Storage};
use cdk_rsx_platform::memory::Memory;
use std::rc::Rc;
mod domain;
use domain::{Domain, Observer};
fn identity(id: CollectionId) -> (u64,u64) {
    let mut bytes=[0;24];id.encode(&mut bytes);
    (u64::from_le_bytes(bytes[8..16].try_into().unwrap()),u64::from_le_bytes(bytes[16..].try_into().unwrap()))
}
fn main() {
    if std::env::args().nth(1).as_deref()==Some("duplicate-view") {
        let arena=Arena::format(Domain::new(Rc::new(Observer::default()))).unwrap();
        let _first=arena.hylix_memory();let _second=arena.hylix_memory();unreachable!();
    }
    let observer=Rc::new(Observer::default());
    let mut arena=Arena::format(Domain::new(observer.clone())).unwrap();let root=arena.root();
    for _ in 0..3 { drop(Collection::new(&mut arena).unwrap()); }
    let owner=Collection::new(&mut arena).unwrap();let old_id=owner.identity();
    assert_eq!(identity(old_id),(0,4));
    let old=arena.allocate(old_id).unwrap();let offset=old.offset();let generation=old.generation();
    assert_eq!(generation,1);arena.write(old.borrow(),37,&[0xa5]).unwrap();
    drop(owner);assert!(arena.validate(old_id).is_err());assert_eq!(root.allocated_blocks(),1);
    let mut read=[0];assert!(arena.read(old.borrow(),37,&mut read).is_err());
    let next_owner=Collection::new(&mut arena).unwrap();let next_id=next_owner.identity();
    assert_eq!(identity(next_id),(0,5));
    let neighbor=arena.allocate(next_id).unwrap();assert_ne!(neighbor.offset(),offset);
    arena.write(neighbor.borrow(),37,&[0x71]).unwrap();
    drop(old);let reused=arena.allocate(next_id).unwrap();
    assert_eq!(reused.offset(),offset);assert_eq!(reused.generation(),generation+1);
    assert_ne!(reused.generation(),identity(next_id).1);
    arena.read(reused.borrow(),37,&mut read).unwrap();assert_eq!(read,[0]);
    arena.read(neighbor.borrow(),37,&mut read).unwrap();assert_eq!(read,[0x71]);
    assert_eq!(root.allocated_blocks(),2);
    drop(reused);drop(neighbor);drop(next_owner);assert_eq!(root.allocated_blocks(),0);
    drop(arena);assert_eq!(observer.drops.get(),1);
    println!("STABLE_AUTHORITY_NATIVE_OK");
}
