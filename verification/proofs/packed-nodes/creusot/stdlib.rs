// Explicit standard-library TCB. These declarations do not prove Vec/slice internals, allocation, or compiled memmove.
use creusot_std::prelude::*;
use creusot_std::std::ops::RangeBoundsSpec;
use std::{ops::Bound,alloc::Allocator};
// Private and pinned: only bytes receive these Clone/memmove laws.
trait Byte: Copy {}
impl Byte for u8 {}
#[logic(open)]
fn start<R: RangeBoundsSpec<usize>>(r:R)->Int { pearlite! {match r.start_bound_logic() {Bound::Included(x)=>(*x)@,_=>-1}} }
#[logic(open)]
fn end<R: RangeBoundsSpec<usize>>(r:R)->Int { pearlite! {match r.end_bound_logic() {Bound::Excluded(x)=>(*x)@,_=>-1}} }
extern_spec! {
 impl<T:Byte,A:Allocator> std::vec::Vec<T,A> {
  #[ensures((^self)@.len()==len@)]
  #[ensures(forall<i> 0<=i && i<len@ ==> (^self)@[i]==if i<self@.len(){self@[i]}else{value})]
  fn resize(&mut self,len:usize,value:T);
  #[ensures((^self)@==self@.subsequence(0,if len@<self@.len(){len@}else{self@.len()}))]
  fn truncate(&mut self,len:usize);
 }
 impl<T:Byte> [T] {
  #[requires(0<=start(src) && start(src)<=end(src) && end(src)<=self@.len())]
  #[requires(dest@+end(src)-start(src)<=self@.len())]
  #[ensures((^self)@.len()==self@.len())]
  #[ensures(forall<i> 0<=i && i<self@.len() ==> (^self)@[i]==if dest@<=i && i<dest@+end(src)-start(src){self@[i-dest@+start(src)]}else{self@[i]})]
  fn copy_within<R:RangeBoundsSpec<usize>>(&mut self,src:R,dest:usize);
 }
 impl u16 {
  #[ensures(result[0]@==self@%256 && result[1]@==self@/256)]
  fn to_le_bytes(self)->[u8;2];
 }
}
