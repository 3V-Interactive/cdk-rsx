#[kani::proof]
#[kani::unwind(4)]
fn actual_stable_put_moves_input_and_retires_displaced_owner(){
 let value:u8=kani::any();let mut image=Image::new();
 using(&mut image,||{ownership::scope(|owners|{
  let resources=Resources::default();let mut context=Context::new(&resources);
  let mut rows=StableRows{entries:OwnerMap::new()};
  Row::put(&mut rows,0,fresh(owners,17),&mut context);
  Row::put(&mut rows,1,fresh(owners,73),&mut context);
  let old=rows.entries.first.as_ref().unwrap().edge;let neighbor=rows.entries.neighbor.as_ref().unwrap().edge;
  Row::get(&rows,0,&mut context,|snapshot,_|{
   let snapshot=snapshot.unwrap();assert!(snapshot.edge.offset()==old.offset() && byte(snapshot)==17,"actual stable get lends the decoded old row with its original live payload");Ok(())
  }).unwrap();
  assert!(with_storage(|s|Ok(s.len(old)==Ok(1)&&s.len(neighbor)==Ok(1))).unwrap(),"ordinary decoded snapshot Drop retires neither stored owner nor neighbor");
  let input=fresh(owners,value);let incoming=input.edge;
  let result=Row::edit_with(&mut rows,0,WriteMode::Replace,&mut context,move|old,_|{
   assert!(old.unwrap().scalar==17 && byte(&input)==value,"fallible preflight sees old snapshot and exact incoming owned payload");Ok((input,91u8))
  }).unwrap();
  assert!(result==91 && rows.entries.first.as_ref().unwrap().edge.offset()==incoming.offset() && byte(rows.entries.first.as_ref().unwrap())==value,"actual stable put installs that exact incoming owner");
  assert!(with_storage(|s|Ok(s.len(old).is_err()&&s.len(neighbor)==Ok(1))).unwrap() && byte(rows.entries.neighbor.as_ref().unwrap())==73,"actual displaced owner retires while independent neighbor survives");
  assert!(context::fixture_loans()==1,"actual put releases its consumed source token after publication and retirement");
  Row::remove(&mut rows,0,&mut context);Row::remove(&mut rows,1,&mut context);
 });assert!(check_no_loans().is_ok(),"actual brand cleanup leaves no owner loan before frame completion");Ok(())}).unwrap();
 assert!(image.a.is_none() && image.b.is_none() && image.c.is_none() && image.retired==[1;3] && image.finishes==1,"actual explicit removal retires all three fresh Box resources exactly once");
 assert!(context_id().is_err(),"actual provider Reset clears the epoch after stable adapter operations");
 kani::cover!(value==255,"maximum incoming owning row reaches exact stable replacement and cleanup");
}
