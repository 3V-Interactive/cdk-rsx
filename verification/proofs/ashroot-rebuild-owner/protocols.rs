// Actual stable ownership handoff to complete rebuild/validation. The caller
// constructs the owning carrier; it does not prove a preceding Recode history.
fn joined_rebuild(value:u8,parent_exists:bool,exterior_byte:u8)->bool{
 let mut image=Image::new();let exterior=Box::new(exterior_byte);
 let displaced_retired=using(&mut image,||{let displaced_retired=ownership::scope(|owners|{
  ROW_VISITS.with(|n|n.set(0));
  let resources=Resources::default();let mut context=Context::new(&resources);
  let mut rows=StableRows{entries:OwnerMap::new()};
  Row::put(&mut rows,0,fresh(owners,17),&mut context);
  let old=rows.entries.first.as_ref().unwrap().edge;
  let input=fresh(owners,value);let incoming=input.edge;
  Row::edit_with(&mut rows,0,WriteMode::Replace,&mut context,move|snapshot,_|{
   assert!(snapshot.unwrap().edge==old&&byte(snapshot.unwrap())==17&&byte(&input)==value,"REBUILD_OWNER_PREFLIGHT_OLD_AND_ACTUAL_INPUT_LIVE");
   Ok((input,()))
  }).unwrap();
  let displaced_retired=with_storage(|s|Ok(s.len(old).is_err())).unwrap();
  assert!(displaced_retired&&rows.entries.first.as_ref().unwrap().edge==incoming,"REBUILD_OWNER_ACTUAL_HANDOFF_RETIRES_ONLY_DISPLACED");
  assert!(context::fixture_loans()==1,"REBUILD_OWNER_ACTUAL_HANDOFF_RELEASES_INPUT_TOKEN");
  let target=rebuild(rows,&mut context,Limits{rows:2,edges:6,bytes:0}).unwrap();
  assert!(target.rows.entries.first.as_ref().unwrap().edge==incoming&&exact_indexes(&target,value),"REBUILD_OWNER_OWNING_CARRIER_AND_REBUILT_INDEXES_EXACT");
  let all=Handles{tables:[[parent_exists;N];3],lookups:std::cell::Cell::new(0)};
  let mut budget=ValidationBudget{rows:0,edges:0,limits:Limits{rows:2,edges:6,bytes:0}};
  let result=validate_table(&target,&all,&Read,&mut context,&mut budget);
  assert!(result==if parent_exists{Ok(())}else{Err(AppError::MissingParent{table:2})},"REBUILD_OWNER_DEFERRED_FOREIGN_RESULT_EXACT");
  assert!(budget.rows==1&&budget.edges==2&&all.lookups.get()==1&&ROW_VISITS.with(|n|n.get())==2,"REBUILD_OWNER_EXACT_TRAVERSAL_AND_COMPILED_FOREIGN_BUDGET");
  assert!(byte(target.rows.entries.first.as_ref().unwrap())==value&&exact_indexes(&target,value)&&*exterior==exterior_byte,"REBUILD_OWNER_VALIDATION_FRAMES_ACTUAL_TARGET_AND_EXTERIOR");
  assert!(context::fixture_loans()==1,"REBUILD_OWNER_REBUILD_VALIDATION_DO_NOT_MANUFACTURE_OWNERS");
  Row::retire_rows(target.rows,&mut context).unwrap();displaced_retired
 });assert!(check_no_loans().is_ok(),"REBUILD_OWNER_BRAND_CLEANUP_COMPLETE");Ok(displaced_retired)}).unwrap();
 assert!(image.a.is_none()&&image.b.is_none()&&image.c.is_none()&&image.retired==[1,1,0]&&image.finishes==1,"REBUILD_OWNER_TWO_FRESH_RESOURCES_RETIRED_ONCE");
 assert!(*exterior==exterior_byte&&context_id().is_err(),"REBUILD_OWNER_EXTERIOR_AND_PROVIDER_RESET");
 displaced_retired
}
