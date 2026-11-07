impl<K: NyxusData + Ord, M: ModuleMemory> ChildMap<K,M> {
    pub(crate) fn fixture_seed(&self,key:K,id:Identity) {
        let old=self.entries.borrow_mut().insert(key,id);
        assert!(old.is_none(), "supplied ChildMap prestate has one unique owning key");
    }
}
impl ChildMap<Key,Leaf> {
    pub(crate) fn fixture_first(&self)->Option<(usize,*const Resource,u8,Identity)> {
        self.entries.borrow().first_key_value().map(|(key,id)|
            (key as *const Key as usize,&*key.payload as *const Resource,key.order,*id))
    }
}
