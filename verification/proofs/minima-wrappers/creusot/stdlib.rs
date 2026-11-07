// Explicit standard-library TCB, restricted to the private two-u64 Copy Page
// descriptor. Its numbers are not physical ownership permissions.
use super::*;
use std::alloc::Allocator;
trait Descriptor: Copy {}
impl Descriptor for Page {}
extern_spec! {
    impl<T,A:Allocator> Vec<T,A> {
        #[ensures(result@.len() == 0)]
        fn new_in(alloc:A) -> Self;
    }
    impl<T:Descriptor,A:Allocator> Vec<T,A> {
        #[ensures((^self)@ == self@.subsequence(0, if len@ < self@.len() {len@} else {self@.len()}))]
        fn truncate(&mut self,len:usize);
    }
    impl<T:Descriptor> [T] {
        #[ensures((^self)@.len() == self@.len())]
        #[ensures(forall<i> 0 <= i && i < self@.len() ==> (^self)@[i] == value)]
        fn fill(&mut self,value:T);
    }
}
