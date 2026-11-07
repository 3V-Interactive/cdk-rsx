// Borrowed recoding allocates a fresh target owner. It does not move a field
// out of the decoded source snapshot or grant it an owning token.
fn joined_recode(value:u8,parent_exists:bool)->bool{
 let mut image=Image::new();let exterior=Box::new(73u8);
 let old_retired=using(&mut image,||{let old_retired=ownership::scope(|owners|{
  ROW_VISITS.with(|n|n.set(0));
  let resources=Resources::default();let mut context=Context::new(&resources);
  let mut rows=StableRows{entries:OwnerMap::new()};
  Row::put(&mut rows,0,fresh(owners,17),&mut context);
  let old=rows.entries.first.as_ref().unwrap().edge;
  let source=rebuild(rows,&mut context,Limits{rows:2,edges:6,bytes:0}).unwrap();
  assert!(exact_indexes(&source,17),"REBUILD_OWNER_SOURCE_INDEXES_EXACT");
  let mut mapper=Recode(|snapshot:&Row,sink:&mut Sink<'_,'_>|{
   assert!(snapshot.edge==old&&byte(snapshot)==17&&*exterior==73,"REBUILD_OWNER_SOURCE_LIVE_DURING_CALLBACK");
   let input=fresh(owners,value);let incoming=input.edge;
   sink.store(input)?;
   assert!(with_storage(|s|Ok(s.len(old)==Ok(1)&&s.len(incoming)==Ok(1))).unwrap(),"REBUILD_OWNER_SOURCE_AND_TARGET_LIVE_AFTER_PUBLICATION");
   assert!(context::fixture_loans()==1,"REBUILD_OWNER_ACTUAL_INPUT_TOKEN_RELEASED");Ok(())
  });
  let target=mapper.run(source,&mut context,Limits{rows:2,edges:6,bytes:0}).unwrap();
  let old_retired=with_storage(|s|Ok(s.len(old).is_err())).unwrap();
  assert!(old_retired&&target.rows.entries.first.as_ref().unwrap().edge.offset()==2,"REBUILD_OWNER_SOURCE_RETIRED_TARGET_IDENTITY_PRESERVED");
  let target=Reindex.run(target,&mut context,Limits{rows:2,edges:6,bytes:0}).unwrap();
  assert!(exact_indexes(&target,value),"REBUILD_OWNER_REINDEX_EXACT_NEW_PROJECTIONS");
  let all=Handles{tables:[[parent_exists;N];3],lookups:std::cell::Cell::new(0)};
  let mut budget=ValidationBudget{rows:0,edges:0,limits:Limits{rows:2,edges:6,bytes:0}};
  let result=validate_table(&target,&all,&Read,&mut context,&mut budget);
  assert!(result==if parent_exists{Ok(())}else{Err(AppError::MissingParent{table:2})},"REBUILD_OWNER_DEFERRED_FOREIGN_RESULT_EXACT");
  assert!(budget.rows==1&&budget.edges==2&&all.lookups.get()==1&&ROW_VISITS.with(|n|n.get())==4,"REBUILD_OWNER_EXACT_TRAVERSAL_AND_COMPILED_FOREIGN_BUDGET");
  assert!(byte(target.rows.entries.first.as_ref().unwrap())==value&&exact_indexes(&target,value)&&*exterior==73,"REBUILD_OWNER_VALIDATION_FRAMES_ACTUAL_TARGET_AND_EXTERIOR");
  assert!(context::fixture_loans()==1,"REBUILD_OWNER_REBUILD_VALIDATION_DO_NOT_MANUFACTURE_OWNERS");
  Row::retire_rows(target.rows,&mut context).unwrap();old_retired
 });assert!(check_no_loans().is_ok(),"REBUILD_OWNER_BRAND_CLEANUP_COMPLETE");Ok(old_retired)}).unwrap();
 assert!(image.a.is_none()&&image.b.is_none()&&image.c.is_none()&&image.retired==[1,1,0]&&image.finishes==1,"REBUILD_OWNER_TWO_FRESH_RESOURCES_RETIRED_ONCE");
 assert!(*exterior==73&&context_id().is_err(),"REBUILD_OWNER_EXTERIOR_AND_PROVIDER_RESET");
 old_retired
}
