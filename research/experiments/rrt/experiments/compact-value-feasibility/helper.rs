#![feature(generic_const_exprs, specialization)]
#![allow(incomplete_features)]
use std::marker::PhantomData;

trait Native { type Slot: Copy; }
impl<T: Copy> Native for T { type Slot = Self; }
#[repr(C)]
#[derive(Clone, Copy)]
struct CellHandle { image: [u8;16], slot: u64, serial: u64 }
const fn selected_bytes<T: Native, const LIMIT: usize>() -> usize {
    if size_of::<T::Slot>() <= LIMIT { size_of::<T::Slot>() } else { size_of::<CellHandle>() }
}
trait Storage<T: Native, const LIMIT: usize> { type Bytes: Copy; }
impl<T: Native, const LIMIT: usize> Storage<T,LIMIT> for () {
    default type Bytes = CellHandle;
}
impl<T: Native, const LIMIT: usize> Storage<T,LIMIT> for ()
where [(); selected_bytes::<T,LIMIT>()]:
{
    type Bytes = [u8; selected_bytes::<T,LIMIT>()];
}
struct Compact<T: Native, const LIMIT: usize> {
    bytes: <() as Storage<T,LIMIT>>::Bytes,
    marker: PhantomData<fn() -> T>,
}
impl<T:Native,const LIMIT:usize> Copy for Compact<T,LIMIT> {}
impl<T:Native,const LIMIT:usize> Clone for Compact<T,LIMIT> { fn clone(&self)->Self{*self} }
struct GenericHead<T:Native> { payload: Compact<T,384>, counter:u64 }
fn generic_size<T:Native>() -> usize { size_of::<GenericHead<T>>() }
fn generic_copy<T:Native>(value:Compact<T,384>) -> Compact<T,384> { value }
#[repr(align(524288))]
#[derive(Clone,Copy)]
struct HugeAlignment([u8;1]);
fn check<T:Native>(name:&str,wanted:usize) {
    let actual=size_of::<Compact<T,384>>();
    assert_eq!(actual,wanted,"{name}");
    println!("{name},{},{actual},{},{}",size_of::<T::Slot>(),align_of::<Compact<T,384>>(),generic_size::<T>());
}
fn main() {
    println!("case,slot_bytes,compact_bytes,compact_align,generic_head_bytes");
    check::<u64>("tiny",8);
    check::<[u64;38]>("medium",304);
    check::<[u64;128]>("fallback",32);
    check::<[u8;1_048_512]>("max_fallback",32);
    check::<HugeAlignment>("aligned_fallback",32);
    check::<()>("empty",0);
}
