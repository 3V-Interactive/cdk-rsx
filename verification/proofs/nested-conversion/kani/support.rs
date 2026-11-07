thread_local! {static DROPS:Cell<[u8;4]>=const{Cell::new([0;4])};}
struct Resource {tag:usize,value:u8}
impl Drop for Resource {fn drop(&mut self){let mut d=DROPS.get();d[self.tag]+=1;DROPS.set(d);}}
struct Key {order:u8,payload:Box<Resource,Nyxus>}
impl PartialEq for Key {fn eq(&self,other:&Self)->bool{self.order==other.order}}
impl Eq for Key {}
impl PartialOrd for Key {fn partial_cmp(&self,other:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(other))}}
impl Ord for Key {fn cmp(&self,other:&Self)->std::cmp::Ordering{self.order.cmp(&other.order)}}
unsafe impl NyxusData for Key {const __NYXUS_POLICY:[u8;32]=[3;32];}
struct OldData {payload:Box<Resource,Nyxus>}
struct NewData {payload:Box<Resource,Nyxus>,extra:u64}
impl Drop for NewData {
 fn drop(&mut self){let mut d=DROPS.get();d[3]+=1;DROPS.set(d);}
}
struct LeafData {payload:Box<Resource,Nyxus>}
unsafe impl NyxusData for OldData {const __NYXUS_POLICY:[u8;32]=[4;32];}
unsafe impl NyxusData for NewData {const __NYXUS_POLICY:[u8;32]=[5;32];}
unsafe impl NyxusData for LeafData {const __NYXUS_POLICY:[u8;32]=[6;32];}
struct OldParent;
struct NewParent;
struct Leaf;
unsafe impl ModuleMemory for OldParent {
 type Data=OldData;type Children=ChildMap<Key,Leaf>;
 const CONTRACT:[u8;32]=[7;32];fn physical_contract()->[u8;32]{[8;32]}
}
unsafe impl ModuleMemory for NewParent {
 type Data=NewData;type Children=ChildMap<Key,Leaf>;
 const CONTRACT:[u8;32]=[9;32];fn physical_contract()->[u8;32]{[10;32]}
}
unsafe impl ModuleMemory for Leaf {
 type Data=LeafData;type Children=();
 const CONTRACT:[u8;32]=[11;32];fn physical_contract()->[u8;32]{[12;32]}
}
// This is a supplied kernel mid-conversion prestate, not a claimed execution
// of Context.convert's preceding data callback/construction phase. All owners
// below are real typed allocations; directory integers grant no observation.
struct Scene {
 source:ChildMap<Key,Leaf>,target:*mut PhysicalModule<NewParent>,leaf:*mut PhysicalModule<Leaf>,
 old:ModuleRef<OldParent>,child:ModuleRef<Leaf>,parent_payload:*const Resource,
}
impl Scene {
 fn new(store:&Store,value:u8,key:u8)->Self {
  let mut old=Box::new_in(PhysicalModule::<OldParent>{data:RefCell::new(OldData{
   payload:Box::new_in(Resource{tag:0,value},Nyxus)}),children:ChildMap::default()},Nyxus);
  let address=(&mut *old as *mut PhysicalModule<OldParent>).expose_provenance();
  let id=store.insert::<OldParent>(address).unwrap();
  unsafe{old.children.bind_owner(id).unwrap();}
  let mut leaf=Box::new_in(PhysicalModule::<Leaf>{data:RefCell::new(LeafData{
   payload:Box::new_in(Resource{tag:1,value:73},Nyxus)}),children:()},Nyxus);
  let leaf_address=(&mut *leaf as *mut PhysicalModule<Leaf>).expose_provenance();
  let child_id=store.insert::<Leaf>(leaf_address).unwrap();
  store.update(child_id,|s|{s.state=backend::ATTACHED;s.parent=id;}).unwrap();
  old.children.fixture_seed(Key{order:key,payload:Box::new_in(Resource{tag:2,value:41},Nyxus)},child_id);
  let (old_pointer,_)=Box::into_raw_with_allocator(old);
  let (leaf,_)=Box::into_raw_with_allocator(leaf);
  let old_reference=ModuleRef{identity:id,pointer:address,binding_epoch:1,marker:PhantomData};
  store.update(id,|s|{s.state=backend::CONVERTING;s.pointer=0;}).unwrap();
  let owned=unsafe{Box::from_raw_in(old_pointer,Nyxus)};
  let PhysicalCell{data,children:source}=*owned;
  let OldData{payload}=data.into_inner();
  let parent_payload=&*payload as *const Resource;
  let target=Box::new_in(PhysicalModule::<NewParent>{
   data:RefCell::new(NewData{payload,extra:0x0102030405060708}),children:ChildMap::default()},Nyxus);
  let (target,_)=Box::into_raw_with_allocator(target);
  unsafe{(*target).children.bind_owner(id).unwrap();}
  store.update(id,|s|{s.pointer=target.expose_provenance();s.binding_epoch=2;
   s.semantic=NewParent::CONTRACT;s.physical=NewParent::physical_contract();}).unwrap();
  Self{source,target,leaf,old:old_reference,
   child:ModuleRef{identity:child_id,pointer:leaf_address,binding_epoch:1,marker:PhantomData},parent_payload}
 }
 fn target(&self)->&ChildMap<Key,Leaf>{unsafe{&(*self.target).children}}
 fn target_value(&self)->u8{unsafe{(*self.target).data.borrow().payload.value}}
 fn child_value(&self)->u8{unsafe{(*self.leaf).data.borrow().payload.value}}
}
fn adopt_index(value:u8,key:u8)->(usize,usize) {
 let (directory,store)=backend::fixture_store(31);
 // The supplied conversion seam needs both actual parent and child slots.
 let scene=Scene::new(&store,value,key);
 let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
 cx.fixture_seed_pending(scene.old);
 let before=scene.source.fixture_first().unwrap();
 cx.fixture_transition(|scope|{
  scene.target().adopt_from(scope,&scene.source)?;
  let after=scene.target().fixture_first().unwrap();
  assert!(scene.source.is_empty() && scene.target().len()==1,"actual ChildMap adoption transfers the complete owning index");
  assert!(before.0==after.0 && before.1==after.1 && after.2==key && after.3==scene.child.identity,
   "actual index adoption preserves node key address and exact key payload owner");
  assert!(unsafe{(*before.1).value}==41 && scene.child_value()==73 && scene.target_value()==value,
   "actual original typed key child and target resources survive adoption");
  assert!(store.slot(scene.child.identity)?.parent==scene.old.identity && cx.fixture_pending(scene.child.identity)==0
   && cx.fixture_pending(scene.old.identity)==1,"whole-index adoption preserves child directory and parent pending partition");
  assert!(cx.resolve(scene.old)==Err(Error::Borrowed) && cx.resolve(scene.child).is_ok(),
   "target-published prestate rejects the old parent binding and retains the child binding");
  assert!(DROPS.get()==[0;4] && unsafe{(*scene.parent_payload).value}==value,
   "actual index move duplicates or retires no supplied payload owner");
  Ok(())
 }).unwrap();
 let after=scene.target().fixture_first().unwrap();
 let result=(before.0,after.0);
 drop(scene.source); // Empty actual source map naturally drops with no child callback.
 scope::assert_quiescent();
 // The target cell, child cell and actual borrowed Context remain owned by the
 // supplied intermediate conversion state. This component stops before commit.
 std::mem::forget(store);std::mem::forget(directory);
 result
}

// The complete owner/source-identity validation prefix is a supplied handoff.
// Actual RefCell loans, target-empty refusal and whole BTreeMap swap follow.
fn move_index_only(key:u8)->(usize,usize,u8) {
 let source=std::mem::ManuallyDrop::new(ChildMap::<Key,Leaf>::default());
 let target=std::mem::ManuallyDrop::new(ChildMap::<Key,Leaf>::default());
 let id=Identity{namespace:31,slot:0,generation:1};
 unsafe{source.bind_owner(id).unwrap();target.bind_owner(id).unwrap();}
 let child=Identity{namespace:31,slot:1,generation:2};
 source.fixture_seed(Key{order:key,payload:Box::new_in(Resource{tag:2,value:41},Nyxus)},child);
 let before=source.fixture_first().unwrap();
 let refused=source.fixture_with_shared_entries(||target.fixture_index_transition(&source));
 assert!(refused==Err(Error::Borrowed) && source.len()==1 && target.is_empty(),
  "actual source borrow refusal preserves both owning indexes");
 let refused=target.fixture_with_shared_entries(||target.fixture_index_transition(&source));
 assert!(refused==Err(Error::Borrowed) && source.len()==1 && target.is_empty(),
  "actual target borrow refusal preserves both owning indexes");
 target.fixture_index_transition(&source).unwrap();
 let after=target.fixture_first().unwrap();
 let repeated=target.fixture_index_transition(&source);
 assert!(repeated==Err(Error::WrongOwner) && source.is_empty() && target.len()==1,
  "actual nonempty target refuses a second whole-index transfer");
 assert!(source.is_empty() && target.len()==1 && after.2==key && after.3==child,
  "actual post-owner index transfer empties only its source");
 assert!(before.0==after.0 && before.1==after.1 && unsafe{(*before.1).value}==41,
  "actual owning key node and Box payload move without reallocation");
 drop(std::mem::ManuallyDrop::into_inner(source));
 assert!(DROPS.get()[2]==0 && unsafe{(*before.1).value}==41,
  "actual empty source destruction preserves the transferred owning key");
 // The real target index remains retained; child identity is opaque here.
 (before.0,after.0,DROPS.get()[2])
}

fn commit_target(value:u8,specialized:bool)->u8 {
 let (directory,store)=backend::fixture_store(31);
 let neighbor=Box::new(73u8);
 let payload=Box::new_in(Resource{tag:0,value},Nyxus);
 let original=&*payload as *const Resource;
 let cell=Box::new_in(PhysicalModule::<NewParent>{data:RefCell::new(NewData{
  payload,extra:0x0102030405060708}),children:ChildMap::default()},Nyxus);
 let (pointer,_)=Box::into_raw_with_allocator(cell);
 let id=store.insert::<NewParent>(pointer.expose_provenance()).unwrap();
 unsafe{(*pointer).children.bind_owner(id).unwrap();}
 let old_children=ChildMap::<Key,Leaf>::default();
 unsafe{old_children.bind_owner(id).unwrap();}
 store.update(id,|s|{s.state=backend::CONVERTING;s.binding_epoch=2;}).unwrap();
 // The preceding conversion phase has already consumed the old physical cell.
 // This saved binding is supplied; no old allocation is reconstructed from it.
 let old=ModuleRef::<OldParent>{identity:id,pointer:pointer.expose_provenance(),binding_epoch:1,marker:PhantomData};
 let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
 cx.fixture_seed_pending(old);
 let next=cx.fixture_transition(|scope|{
  assert!(scope.cx.fixture_pending_is::<OldParent>(id),"supplied precommit pending entry names the source destructor");
  let next=scope.cx.selected_children_commit::<OldParent,NewParent>(old,old_children,pointer,2,false)?;
  assert!(cx.resolve(old)==Err(Error::Stale) && cx.resolve(next)==Ok(pointer.expose_provenance()),
   "actual child-commit suffix refuses the old epoch and publishes its target binding");
  assert!(store.slot(id)?.state==backend::DETACHED && cx.fixture_pending(id)==1
   && cx.fixture_pending_is::<NewParent>(id),"actual child-commit suffix installs exactly one target pending destructor");
  assert!(unsafe{(*original).value}==value && unsafe{(*pointer).data.borrow().payload.value}==value
   && unsafe{(*pointer).data.borrow().extra}==0x0102030405060708 && DROPS.get()==[0;4],
   "actual original target payload and distinct target layout survive child commit");
  Ok(next)
 }).unwrap();
 assert!((if specialized{cx.fixture_step_as::<NewParent>()}else{cx.fixture_step()})==Ok(true),"actual pending iteration dispatches the committed target owner");
 assert!(cx.resolve(old)==Err(Error::Stale) && cx.resolve(next)==Err(Error::Stale)
  && cx.fixture_pending(id)==0,"actual target retirement consumes its identity and pending responsibility");
 assert!(DROPS.get()==[1,0,0,1] && *neighbor==73,
  "actual target type and original payload retire exactly once while the neighbor survives");
 assert!((if specialized{cx.fixture_step_as::<NewParent>()}else{cx.fixture_step()})==Ok(false),"actual pending step is empty after target retirement");
 drop(store);drop(directory);drop(neighbor);scope::assert_quiescent();
 DROPS.get()[3]
}

fn commit_phase(value:u8)->bool {
 let (directory,store)=backend::fixture_store(31);
 let neighbor=Box::new(73u8);
 let payload=Box::new_in(Resource{tag:0,value},Nyxus);
 let original=&*payload as *const Resource;
 let cell=Box::new_in(PhysicalModule::<NewParent>{data:RefCell::new(NewData{
  payload,extra:0x0102030405060708}),children:ChildMap::default()},Nyxus);
 let (pointer,_)=Box::into_raw_with_allocator(cell);
 let id=store.insert::<NewParent>(pointer.expose_provenance()).unwrap();
 unsafe{(*pointer).children.bind_owner(id).unwrap();}
 let old_children=ChildMap::<Key,Leaf>::default();
 unsafe{old_children.bind_owner(id).unwrap();}
 store.update(id,|s|{s.state=backend::CONVERTING;s.binding_epoch=2;}).unwrap();
 // The preceding conversion phase has already consumed the old physical cell.
 // This saved binding is supplied; no old allocation is reconstructed from it.
 let old=ModuleRef::<OldParent>{identity:id,pointer:pointer.expose_provenance(),binding_epoch:1,marker:PhantomData};
 let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
 cx.fixture_seed_pending(old);
 let next=cx.fixture_transition(|scope|{
  assert!(scope.cx.fixture_pending_is::<OldParent>(id),"supplied precommit pending entry names the source destructor");
  let next=scope.cx.selected_children_commit::<OldParent,NewParent>(old,old_children,pointer,2,false)?;
  assert!(cx.resolve(old)==Err(Error::Stale) && cx.resolve(next)==Ok(pointer.expose_provenance()),
   "actual child-commit suffix refuses the old epoch and publishes its target binding");
  assert!(store.slot(id)?.state==backend::DETACHED && cx.fixture_pending(id)==1
   && cx.fixture_pending_is::<NewParent>(id),"actual child-commit suffix installs exactly one target pending destructor");
  assert!(unsafe{(*original).value}==value && unsafe{(*pointer).data.borrow().payload.value}==value
   && unsafe{(*pointer).data.borrow().extra}==0x0102030405060708 && DROPS.get()==[0;4],
   "actual original target payload and distinct target layout survive child commit");
  Ok(next)
 }).unwrap();
 let installed=cx.fixture_pending_is::<NewParent>(id);
 assert!(cx.fixture_pending(id)==1 && installed && DROPS.get()==[0;4] && *neighbor==73,
  "actual child commit leaves one live target owner and its original neighbor");
 let _=next;
 scope::assert_quiescent();
 std::mem::forget(store);std::mem::forget(directory);drop(neighbor);
 installed
}

fn retire_target(value:u8)->u8 {
 let (directory,store)=backend::fixture_store(31);
 let neighbor=Box::new(73u8);
 let payload=Box::new_in(Resource{tag:0,value},Nyxus);
 let original=&*payload as *const Resource;
 let cell=Box::new_in(PhysicalModule::<NewParent>{data:RefCell::new(NewData{
  payload,extra:0x0102030405060708}),children:ChildMap::default()},Nyxus);
 let (pointer,_)=Box::into_raw_with_allocator(cell);
 let id=store.insert::<NewParent>(pointer.expose_provenance()).unwrap();
 unsafe{(*pointer).children.bind_owner(id).unwrap();}
 store.update(id,|s|s.binding_epoch=2).unwrap();
 let current=ModuleRef::<NewParent>{identity:id,pointer:pointer.expose_provenance(),binding_epoch:2,marker:PhantomData};
 let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
 cx.fixture_seed_pending(current);
 assert!(cx.fixture_pending(id)==1 && unsafe{(*original).value}==value && DROPS.get()==[0;4],
  "supplied pending consumer owns the initialized target payload before dispatch");
 assert!(cx.fixture_step_as::<NewParent>()==Ok(true),"checked pending step dispatches the exact real target owner");
 assert!(cx.resolve(current)==Err(Error::Stale) && cx.fixture_pending(id)==0,
  "checked target retirement consumes the actual bound identity and pending entry");
 assert!(DROPS.get()==[1,0,0,1] && *neighbor==73,
  "checked dispatch retires the original Box and target-specific type once and preserves neighbor");
 assert!(cx.fixture_step_as::<NewParent>()==Ok(false),"actual pending pop is empty after one target owner");
 std::mem::forget(store);std::mem::forget(directory);drop(neighbor);scope::assert_quiescent();
 DROPS.get()[3]
}
