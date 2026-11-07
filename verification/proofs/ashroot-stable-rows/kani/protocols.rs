fn replacement(value:u8)->bool{
 let mut image=Image::new();
 let snapshot_retired=using(&mut image,||{let snapshot_retired=ownership::scope(|owners|{
  let resources=Resources::default();let mut context=Context::new(&resources);
  let mut rows=StableRows{entries:OwnerMap::new()};
  Row::put(&mut rows,0,fresh(owners,17),&mut context);
  Row::put(&mut rows,1,fresh(owners,73),&mut context);
  let old=rows.entries.first.as_ref().unwrap().edge;let neighbor=rows.entries.neighbor.as_ref().unwrap().edge;
  Row::get(&rows,0,&mut context,|snapshot,_|{
   let snapshot=snapshot.unwrap();assert!(snapshot.edge.offset()==old.offset() && byte(snapshot)==17,"actual stable get lends the decoded old row with its original live payload");Ok(())
  }).unwrap();
  assert!(with_storage(|s|Ok(s.len(old)==Ok(1)&&s.len(neighbor)==Ok(1))).unwrap(),"ordinary decoded snapshot Drop retires neither stored owner nor neighbor");
  let snapshot_retired=with_storage(|s|Ok(s.len(old).is_err())).unwrap();
  let input=fresh(owners,value);let incoming=input.edge;
  let result=Row::edit_with(&mut rows,0,WriteMode::Replace,&mut context,move|old,_|{
   assert!(old.unwrap().scalar==17 && byte(&input)==value,"fallible preflight sees old snapshot and exact incoming owned payload");Ok((input,91u8))
  }).unwrap();
  assert!(result==91 && rows.entries.first.as_ref().unwrap().edge.offset()==incoming.offset() && byte(rows.entries.first.as_ref().unwrap())==value,"actual stable put installs that exact incoming owner");
  assert!(with_storage(|s|Ok(s.len(old).is_err()&&s.len(neighbor)==Ok(1))).unwrap() && byte(rows.entries.neighbor.as_ref().unwrap())==73,"actual displaced owner retires while independent neighbor survives");
  assert!(context::fixture_loans()==1,"actual put releases its consumed source token after publication and retirement");
  Row::remove(&mut rows,0,&mut context);Row::remove(&mut rows,1,&mut context);snapshot_retired
 });assert!(check_no_loans().is_ok(),"actual brand cleanup leaves no owner loan before frame completion");Ok(snapshot_retired)}).unwrap();
 assert!(image.a.is_none() && image.b.is_none() && image.c.is_none() && image.retired==[1;3] && image.finishes==1,"actual explicit removal retires all three fresh Box resources exactly once");
 assert!(context_id().is_err(),"actual provider Reset clears the epoch after stable adapter operations");
 snapshot_retired
}

fn refusal(value:u8,mode_refusal:bool){
 let mut image=Image::new();using(&mut image,||{ownership::scope(|owners|{
  let resources=Resources::default();let mut context=Context::new(&resources);let mut rows=StableRows{entries:OwnerMap::new()};
  Row::put(&mut rows,0,fresh(owners,17),&mut context);Row::put(&mut rows,1,fresh(owners,73),&mut context);
  let old=rows.entries.first.as_ref().unwrap().edge;let neighbor=rows.entries.neighbor.as_ref().unwrap().edge;
  let input=fresh(owners,value);let refused=input.edge;let calls=std::cell::Cell::new(0u8);let observed=&calls;
  let mode=if mode_refusal{WriteMode::Insert}else{WriteMode::Replace};
  let result:AppResult<u8>=Row::edit_with(&mut rows,0,mode,&mut context,move|old,_|{
   observed.set(observed.get()+1);assert!(old.unwrap().scalar==17 && input.scalar==value,"preflight refusal observes old snapshot and live owned input");Err(AppError::Resource)
  });
  assert!(result==Err(if mode_refusal{AppError::DuplicatePrimary}else{AppError::Resource}) && calls.get()==u8::from(!mode_refusal),"mode check precedes factory invocation and callback refusal propagates exactly");
  assert!(context::fixture_loans()==1 && with_storage(|s|Ok(s.len(refused).is_err()&&s.len(old)==Ok(1)&&s.len(neighbor)==Ok(1))).unwrap(),"refusal naturally retires only the uninstalled Owned and releases its real token");
  assert!(rows.entries.first.as_ref().unwrap().edge.offset()==old.offset() && byte(rows.entries.first.as_ref().unwrap())==17 && byte(rows.entries.neighbor.as_ref().unwrap())==73,"refusal frames both actual stored owners and payload bytes");
  Row::remove(&mut rows,0,&mut context);Row::remove(&mut rows,1,&mut context);
 });assert!(check_no_loans().is_ok(),"refusal cleanup leaves no outstanding brand or input token");Ok(())}).unwrap();
 assert!(image.a.is_none()&&image.b.is_none()&&image.c.is_none()&&image.retired==[1;3]&&image.finishes==1,"refusal and later explicit cleanup retire all three actual resources once");
}
fn removal(approve:bool){
 let mut image=Image::new();using(&mut image,||{ownership::scope(|owners|{
  let resources=Resources::default();let mut context=Context::new(&resources);let mut rows=StableRows{entries:OwnerMap::new()};
  Row::put(&mut rows,0,fresh(owners,17),&mut context);Row::put(&mut rows,1,fresh(owners,73),&mut context);
  let old=rows.entries.first.as_ref().unwrap().edge;let neighbor=rows.entries.neighbor.as_ref().unwrap().edge;
  let result=Row::remove_with(&mut rows,0,&mut context,|snapshot,_|{
   assert!(snapshot.edge.offset()==old.offset()&&byte(snapshot)==17,"remove preflight borrows an inert snapshot of the exact actual old row");
   if approve{Ok(91u8)}else{Err(AppError::Resource)}
  });
  assert!(result==if approve{Ok(91)}else{Err(AppError::Resource)},"remove returns exact callback output or refusal");
  assert!(rows.entries.first.is_none()==approve && with_storage(|s|Ok(s.len(old).is_err()==approve && s.len(neighbor)==Ok(1))).unwrap(),"approved removal retires the actual row once while refusal preserves it");
  assert!(byte(rows.entries.neighbor.as_ref().unwrap())==73&&context::fixture_loans()==1,"remove leaves its neighbor and lexical brand unchanged");
  if !approve{Row::remove(&mut rows,0,&mut context);}Row::remove(&mut rows,1,&mut context);
 });assert!(check_no_loans().is_ok(),"remove and brand cleanup leave no owner loan");Ok(())}).unwrap();
 assert!(image.a.is_none()&&image.b.is_none()&&image.c.is_none()&&image.retired==[1,1,0]&&image.finishes==1,"both actual removed rows retire exactly once through complete natural frame cleanup");
}
