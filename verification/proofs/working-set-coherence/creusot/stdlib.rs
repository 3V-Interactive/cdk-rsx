// Narrow explicit standard-library specification leaves. These are TCB laws,
// not a proof of hashbrown/Vec allocation, Cell, Rc, or any State outcome.
use super::*;
use std::{alloc::Allocator,borrow::Borrow,hash::{BuildHasher,Hash}};
trait OffsetKey: Eq + Hash + DeepModel<DeepModelTy=Int> {}
impl OffsetKey for u64 {}
extern_spec! {
    impl<K:OffsetKey,V,S:BuildHasher,A:Allocator> HashMap<K,V,S,A> {
        #[ensures(result.is_some() == self@.contains(key.deep_model()))]
        #[ensures(match result {
            None => (^self)@ == self@,
            Some(value) => *value == self@[key.deep_model()]
                && (^self)@ == self@.insert(key.deep_model(), ^value)
        })]
        fn get_mut<'a,Q: ?Sized + OffsetKey>(&'a mut self, key: &Q) -> Option<&'a mut V> where K: Borrow<Q>;
    }
    impl<T,A:Allocator> Vec<T,A> {
        #[requires(index@ < self@.len())]
        #[ensures(result == self@[index@])]
        #[ensures((^self)@.len() == self@.len() - 1)]
        #[ensures(forall<i> 0 <= i && i < (^self)@.len() ==>
            (^self)@[i] == if i == index@ { self@[self@.len()-1] } else { self@[i] })]
        fn swap_remove(&mut self,index:usize) -> T;
    }
}
