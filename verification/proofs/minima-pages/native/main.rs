use cdk_rsx_engine_minima::{Arena, Collection, CollectionId, Fixed, Storage, BLOCK_BYTES};
use cdk_rsx_platform::memory::Memory;
use std::rc::Rc;
mod domain;
use domain::{Domain,Observer};
fn owner_parts(id:CollectionId)->(u64,u64) {
    let mut bytes=[0;24];id.encode(&mut bytes);
    (u64::from_le_bytes(bytes[8..16].try_into().unwrap()),u64::from_le_bytes(bytes[16..24].try_into().unwrap()))
}
fn main() {
    let observed=Rc::new(Observer::default());
    let mut arena=Arena::format(Domain::new(observed.clone())).unwrap();
    if std::env::args().nth(1).as_deref()==Some("duplicate-view") {
        let _first=arena.hylix_memory();let _second=arena.hylix_memory();unreachable!();
    }
    let root=arena.root();
    let mut first=Collection::new(&mut arena).unwrap();
    let mut second=Collection::new(&mut arena).unwrap();
    let old=first.identity();
    let mut linear=arena.hylix_memory();linear.grow_to(BLOCK_BYTES).unwrap();
    linear.write(31,&[0x92]).unwrap();
    first.ensure_nodes(&mut arena,1).unwrap();second.ensure_nodes(&mut arena,1).unwrap();
    first.write_at(&mut arena,31,&[0xa5]).unwrap();second.write_at(&mut arena,31,&[0x71]).unwrap();
    let block=arena.allocate(old).unwrap();let offset=block.offset();let generation=block.generation();
    arena.write(block.borrow(),37,&[0xe3]).unwrap();
    first.truncate_nodes(&mut arena,0).unwrap();drop(first);
    assert!(arena.validate(old).is_err());
    let mut read=[0];assert!(arena.read(block.borrow(),37,&mut read).is_err());
    let mut next=Collection::new(&mut arena).unwrap();
    assert_eq!(owner_parts(next.identity()),(owner_parts(old).0,owner_parts(old).1+1));
    next.ensure_nodes(&mut arena,1).unwrap();next.read_at(&arena,31,&mut read).unwrap();assert_eq!(read,[0]);
    drop(block);
    let reused=arena.allocate(next.identity()).unwrap();
    assert_eq!(reused.offset(),offset);assert_eq!(reused.generation(),generation+1);
    arena.read(reused.borrow(),37,&mut read).unwrap();assert_eq!(read,[0]);
    second.read_at(&arena,31,&mut read).unwrap();assert_eq!(read,[0x71]);
    linear.read(31,&mut read).unwrap();assert_eq!(read,[0x92]);
    assert_eq!(root.allocated_blocks(),4);
    drop(reused);drop(next); // nonempty actual directory Drop
    second.read_at(&arena,31,&mut read).unwrap();assert_eq!(read,[0x71]);
    linear.read(31,&mut read).unwrap();assert_eq!(read,[0x92]);
    drop(second);assert_eq!(root.allocated_blocks(),1);
    drop(arena);assert_eq!(observed.drops.get(),0);
    linear.read(31,&mut read).unwrap();assert_eq!(read,[0x92]);
    drop(linear);assert_eq!(observed.drops.get(),1);
    println!("STABLE_AUTHORITY_NATIVE_OK");
}
