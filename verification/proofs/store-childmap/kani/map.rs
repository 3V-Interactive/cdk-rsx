impl<K:NyxusData+Ord,M:ModuleMemory> ChildMap<K,M> {
    pub(crate) fn fixture_seed(&self,key:K,id:Identity) { assert!(self.entries.borrow_mut().insert(key,id).is_none()); }
    pub(crate) fn fixture_shared<R>(&self,f:impl FnOnce()->R)->R { let loan=self.entries.borrow();let result=f();drop(loan);result }
    pub(crate) fn fixture_contains(&self,key:&K)->bool { self.entries.borrow().contains_key(key) }
}
impl ChildMap<Key,Leaf> {pub(crate) fn fixture_contains_order(&self,order:u8)->bool {self.entries.borrow().contains_key(&order)}}
