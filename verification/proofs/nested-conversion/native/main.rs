// Finite native comparison of the unprojected actual converter and original
// dynamic Pending call. No formal or complete Store-frame theorem is inferred.
fn full_convert(value:u8,key:u8) {
 let (directory,store)=backend::fixture_store(31);
 let payload=Box::new_in(Resource{tag:0,value},Nyxus);
 let original=&*payload as *const Resource;
 let mut old=Box::new_in(PhysicalModule::<OldParent>{data:RefCell::new(OldData{payload}),children:ChildMap::default()},Nyxus);
 let address=(&mut *old as *mut PhysicalModule<OldParent>).expose_provenance();
 let id=store.insert::<OldParent>(address).unwrap();unsafe{old.children.bind_owner(id).unwrap();}
 let mut child=Box::new_in(PhysicalModule::<Leaf>{data:RefCell::new(LeafData{
  payload:Box::new_in(Resource{tag:1,value:73},Nyxus)}),children:()},Nyxus);
 let child_address=(&mut *child as *mut PhysicalModule<Leaf>).expose_provenance();
 let child_id=store.insert::<Leaf>(child_address).unwrap();
 store.update(child_id,|s|{s.state=backend::ATTACHED;s.parent=id;}).unwrap();
 old.children.fixture_seed(Key{order:key,payload:Box::new_in(Resource{tag:2,value:41},Nyxus)},child_id);
 let before=old.children.fixture_first().unwrap();
 let (old_pointer,_)=Box::into_raw_with_allocator(old);let (child_pointer,_)=Box::into_raw_with_allocator(child);
 let old=ModuleRef::<OldParent>{identity:id,pointer:address,binding_epoch:1,marker:PhantomData};
 let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));cx.fixture_seed_pending(old);
 const OLD_KEY:MemoryKey<OldParent>=unsafe{MemoryKey::new()};
 const NEW_KEY:MemoryKey<NewParent>=unsafe{MemoryKey::new()};
 cx.fixture_transition(|scope|{
  let next=scope.cx.fixture_convert_ref(old,false,&OLD_KEY,&NEW_KEY,
   |_,data|{let OldData{payload}=data;Ok(NewData{payload,extra:0x0102030405060708})},
   |upgrade,source,target|target.adopt_from(upgrade.scope(),source))?;
  assert!(cx.resolve(old)==Err(Error::Stale));
  assert!(next.identity==id && cx.fixture_pending_is::<NewParent>(id));
  {let data=next.read(scope,&NEW_KEY)?;assert!(data.payload.value==value && (&*data.payload as *const Resource)==original);}
  {let children=next.children(scope,&NEW_KEY)?;let after=children.fixture_first().unwrap();
   assert!(after==before && children.len()==1);}
  assert!(unsafe{(*child_pointer).data.borrow().payload.value}==73 && unsafe{(*before.1).value}==41);
  assert!(DROPS.get()==[0;4] && store.slot(child_id)?.parent==id);
  Ok(())
 }).unwrap();
 let _=old_pointer;scope::assert_quiescent();
 // The retained-directory model does not have native Core teardown. This
 // finite conversion comparison ends at its explicit pending-owner boundary.
 std::mem::forget(store);std::mem::forget(directory);
}
pub(crate) fn run(){
 let mode=std::env::args().nth(1).unwrap();
 let value:u8=std::env::args().nth(2).unwrap().parse().unwrap();
 let key:u8=std::env::args().nth(3).unwrap().parse().unwrap();
 match mode.as_str(){
  "convert"=>full_convert(value,key),
  "index"=>{move_index_only(key);},
  "retire"=>{retire_target(value);},
  _=>panic!("unknown native mode"),
 }
 println!("NESTED_CONVERSION_NATIVE_OK");
}
