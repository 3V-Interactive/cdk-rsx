// Same source-selected adapters and real tokens as the bounded proof. The
// failure case tests the actual Map::insert/must fatal boundary, not rollback.
fn main(){
 assert!(!replacement(255));refusal(0,false);refusal(255,true);removal(true);removal(false);
 std::thread::spawn(||{
  let mut image=Image::new();let approved=std::cell::Cell::new(false);let returned=std::cell::Cell::new(false);
  let old_hook=std::panic::take_hook();std::panic::set_hook(Box::new(|_|{}));
  let failure=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
   using(&mut image,||{ownership::scope(|owners|{
    let resources=Resources::default();let mut context=Context::new(&resources);let mut rows=StableRows{entries:OwnerMap::new()};
    Row::put(&mut rows,0,fresh(owners,17),&mut context);Row::put(&mut rows,1,fresh(owners,73),&mut context);
    let input=fresh(owners,255);rows.entries.fail_publish=true;let approved=&approved;
    let _=Row::edit_with(&mut rows,0,WriteMode::Replace,&mut context,move|old,_|{
     assert!(old.unwrap().scalar==17);approved.set(true);Ok((input,()))
    });returned.set(true);
   });Ok(())}).unwrap()
  }));
  std::panic::set_hook(old_hook);
  assert!(failure.as_ref().unwrap_err().downcast_ref::<Error>()==Some(&Error::Bounds));
  assert!(approved.get()&&!returned.get());
  assert!(image.created==3&&image.retired==[0;3]&&image.finishes==0);
  assert!(image.a.is_some()&&image.b.is_some()&&image.c.is_some());
  assert!(context_id().is_err());
  let entered=std::cell::Cell::new(false);
  let retried=using(&mut image,||{entered.set(true);Ok(())});
  assert!(retried==Err(Error::InvalidInput("Hylix context requires host rollback"))&&!entered.get());
 }).join().unwrap();
 println!("ASHROOT_STABLE_ROWS_NATIVE_PASS 5 finite ownership histories; post-approval failure fatal and quarantined");
}
