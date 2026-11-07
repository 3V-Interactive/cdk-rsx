thread_local! {
    static KEY_DROPS:Cell<[u8;2]>=const{Cell::new([0;2])};
    static CELL_DROPS:Cell<[u8;4]>=const{Cell::new([0;4])};
}
struct Resource { tag:usize, value:u8 }
impl Drop for Resource { fn drop(&mut self) { let mut d=KEY_DROPS.get();d[self.tag]+=1;KEY_DROPS.set(d); } }
struct Key { order:u8, payload:Box<Resource> }
impl std::borrow::Borrow<u8> for Key { fn borrow(&self)->&u8 { &self.order } }
impl PartialEq for Key { fn eq(&self,other:&Self)->bool { self.order==other.order } }
impl Eq for Key {}
impl PartialOrd for Key { fn partial_cmp(&self,other:&Self)->Option<std::cmp::Ordering> { Some(self.cmp(other)) } }
impl Ord for Key { fn cmp(&self,other:&Self)->std::cmp::Ordering { self.order.cmp(&other.order) } }
unsafe impl NyxusData for Key { const __NYXUS_POLICY:[u8;32]=[3;32]; }
struct Datum {tag:usize,value:u8}
impl Drop for Datum { fn drop(&mut self) {let mut d=CELL_DROPS.get();d[self.tag]+=1;CELL_DROPS.set(d);} }
unsafe impl NyxusData for Datum {const __NYXUS_POLICY:[u8;32]=[4;32];}
struct Parent;
struct Leaf;
module_children! {struct ParentLinks {mapped:ChildMap<Key,Leaf>,sibling:ChildSlot<Leaf>}}
unsafe impl ModuleMemory for Parent {type Data=Datum;type Children=ParentLinks;const CONTRACT:[u8;32]=[5;32];fn physical_contract()->[u8;32]{[6;32]}}
unsafe impl ModuleMemory for Leaf {type Data=Datum;type Children=();const CONTRACT:[u8;32]=[7;32];fn physical_contract()->[u8;32]{[8;32]}}
struct Scene {
    parent:*mut PhysicalModule<Parent>, children:[*mut PhysicalModule<Leaf>;3],
    owner:Identity, ids:[Identity;3], key_pointers:[*const Resource;2], count:usize,
}
impl Scene {
    fn new(store:&Store,value:u8,count:usize)->Self {
        let parent=Box::new_in(PhysicalModule::<Parent>{data:RefCell::new(Datum{tag:0,value}),children:ParentLinks::default()},Nyxus);
        let (parent,_)=Box::into_raw_with_allocator(parent);
        let owner=store.insert::<Parent>(parent.expose_provenance()).unwrap();
        store.update(owner,|s|s.state=backend::ROOT).unwrap();store.set_root(owner);
        unsafe{(*parent).children.bind_owner(owner).unwrap();}
        let mut children=[std::ptr::null_mut();3];let mut ids=[Identity::NONE;3];
        for i in 0..count+1 {
            let cell=Box::new_in(PhysicalModule::<Leaf>{data:RefCell::new(Datum{tag:i+1,value:73+i as u8}),children:()},Nyxus);
            let (pointer,_)=Box::into_raw_with_allocator(cell);
            children[i]=pointer;ids[i]=store.insert::<Leaf>(pointer.expose_provenance()).unwrap();
            store.update(ids[i],|s|{s.state=backend::ATTACHED;s.parent=owner;}).unwrap();
        }
        let mut key_pointers=[std::ptr::null();2];
        unsafe{(*parent).children.sibling.fixture_seed(ids[count]);}
        for i in 0..count {let payload=Box::new(Resource{tag:i,value:41+i as u8});key_pointers[i]=&*payload;
            unsafe{(*parent).children.mapped.fixture_seed(Key{order:i as u8,payload},ids[i]);}}
        Self{parent,children,owner,ids,key_pointers,count}
    }
    fn map(&self)->&ChildMap<Key,Leaf> {unsafe{&(*self.parent).children.mapped}}
    fn check_payloads(&self,value:u8) {assert!(unsafe{(*self.parent).data.borrow().value}==value,"parent typed payload is framed");
        for i in 0..self.count+1 {assert!(unsafe{(*self.children[i]).data.borrow().value}==73+i as u8,"all original child typed payloads remain live");}
        assert!(CELL_DROPS.get()==[0;4],"no cell owner is retired at the detach boundary");}
}
fn take(value:u8)->Key {
    let (directory,store)=backend::fixture_store(31,4);
    let scene=Scene::new(&store,value,1);
    let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    let key=cx.fixture_transition(|scope|{
        let (key,child)=scene.map().take_first(scope)?.unwrap();
        assert!(key.order==0 && child.reference().identity==scene.ids[0],"pop_first returns the exact first child and owning key");
        assert!(&*key.payload as *const Resource==scene.key_pointers[0] && key.payload.value==41 && KEY_DROPS.get()==[0;2],"returned key retains its original Box allocation");
        assert!(scene.map().is_empty(),"remaining map suffix is unchanged");
        assert!(store.slot(scene.ids[0])?.parent.is_none() && store.slot(scene.ids[0])?.state==backend::DETACHED && cx.fixture_pending(scene.ids[0])==1,"popped child transfers exactly once from directory parent to pending");
        for i in 1..scene.count+1 {assert!(store.slot(scene.ids[i])?.parent==scene.owner && store.slot(scene.ids[i])?.state==backend::ATTACHED && cx.fixture_pending(scene.ids[i])==0,"unremoved children and exterior sibling retain their parent and no pending owner");}
        scene.check_payloads(value);Ok(key)
    }).unwrap();
    scope::assert_quiescent();std::mem::forget(store);std::mem::forget(directory);key
}
fn clear(value:u8,limit:usize)->usize {
    let (directory,store)=backend::fixture_store(31,4);let scene=Scene::new(&store,value,2);
    let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    let count=cx.fixture_transition(|scope|{
        let count=scene.map().clear(scope,limit)?;let expected=limit.min(2);
        assert!(count==expected && scene.map().len()==2-expected,"bounded clear removes exactly the ordered prefix");
        assert!(cx.fixture_pending_len()==expected,"one pending owner is enrolled for every removed map entry");
        for i in 0..2 {let removed=i<expected;let slot=store.slot(scene.ids[i])?;
            assert!(cx.fixture_pending(scene.ids[i])==usize::from(removed) && (if removed {slot.parent.is_none() && slot.state==backend::DETACHED} else {slot.parent==scene.owner && slot.state==backend::ATTACHED}),"directory and pending partition agrees with exact prefix removal");
            assert!(scene.map().fixture_contains_order(i as u8)==!removed && KEY_DROPS.get()[i]==u8::from(removed),"owning key drops exactly when its prefix entry is removed");
            if !removed {assert!(unsafe{(*scene.key_pointers[i]).value}==41+i as u8,"unremoved owning key payload is framed");}}
        assert!(store.slot(scene.ids[2])?.parent==scene.owner && store.slot(scene.ids[2])?.state==backend::ATTACHED && cx.fixture_pending(scene.ids[2])==0,"exterior sibling ownership is framed");
        scene.check_payloads(value);Ok(count)
    }).unwrap();scope::assert_quiescent();std::mem::forget(store);std::mem::forget(directory);count
}
