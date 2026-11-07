#[kani::proof]
#[kani::unwind(2)]
fn negative_precommit_callback_cannot_use_target_specialization(){
 let value:u8=kani::any();let (directory,store)=backend::fixture_store(31);
 let cell=Box::new_in(PhysicalModule::<NewParent>{data:RefCell::new(NewData{
  payload:Box::new_in(Resource{tag:0,value},Nyxus),extra:0x0102030405060708}),children:ChildMap::default()},Nyxus);
 let (pointer,_)=Box::into_raw_with_allocator(cell);
 let id=store.insert::<NewParent>(pointer.expose_provenance()).unwrap();
 unsafe{(*pointer).children.bind_owner(id).unwrap();}
 store.update(id,|slot|{slot.state=backend::CONVERTING;slot.binding_epoch=2;}).unwrap();
 let old=ModuleRef::<OldParent>{identity:id,pointer:pointer.expose_provenance(),binding_epoch:1,marker:PhantomData};
 let cx=std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));cx.fixture_seed_pending(old);
 kani::cover!(value==255,"precommit old callback is reachable before checked target dispatch");
 // The only designated failure is the real checked_release equality guard.
 let _=cx.fixture_step_as::<NewParent>();
 std::mem::forget(store);std::mem::forget(directory);
}
