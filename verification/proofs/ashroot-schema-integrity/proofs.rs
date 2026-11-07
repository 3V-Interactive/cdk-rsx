use super::*;
#[kani::proof] #[kani::unwind(4)]
fn actual_rebuild_exact_traversal() {
 let rows:Rows=kani::any();let before=rows;let limit:usize=kani::any();let mut ctx=context();
 let result=rebuild(rows,&mut ctx,Limits{rows:limit,edges:usize::MAX,bytes:usize::MAX});
 let accepted=valid_unique(&before)&&Row::len(&before)<=limit;
 assert!(result.is_ok()==accepted,"REBUILD_EXACT_ACCEPTANCE");
 if let Ok(state)=result {
  assert!(state.rows==before,"REBUILD_EXACT_PRIMARY_FRAME");
  assert!(exact_indexes(&state),"REBUILD_ALL_INDEXES_EXACT_PROJECTIONS");
  for id in 0..N {assert!(ctx.hits[id]==if before[id].is_some(){1}else{0},"REBUILD_EACH_PRIMARY_EXACTLY_ONCE");}
 }
 kani::cover!(result.is_ok()&&Row::len(&before)==N,"REBUILD_FULL_THREE_ROW_TARGET_REACHABLE");
 kani::cover!(result==Err(Error::Unique{index:0}),"REBUILD_UNIQUE_REFUSAL_REACHABLE");
 kani::cover!(result==Err(Error::InvalidKey),"REBUILD_VALIDATION_REFUSAL_REACHABLE");
 kani::cover!(result==Err(Error::Limit),"REBUILD_LIMIT_REFUSAL_REACHABLE");
}
#[kani::proof] #[kani::unwind(4)]
fn exact_lower_traversal_and_refusal() {
 let rows:Rows=kani::any();let mut ctx=context();let fail:Option<u8>=kani::any();ctx.fail_visit=fail;
 let mut callbacks=[0u8;N];
 let result=Row::visit_rows(&rows,(Unbounded,Unbounded),None,Row::len(&rows),&mut ctx,|id,_,_|{callbacks[id as usize]+=1;Ok(())});
 let mut refused=false;let mut count=0;
 for id in 0..N {
  let expected=rows[id].is_some()&&!refused&&fail!=Some(id as u8);
  if rows[id].is_some()&&fail==Some(id as u8){refused=true;}
  assert!(callbacks[id]==if expected{1}else{0},"TRAVERSAL_EXACT_PREFIX_NO_DUPLICATES");
  assert!(ctx.hits[id]==callbacks[id],"TRAVERSAL_CONTEXT_CALLBACK_HANDOFF");
  count+=callbacks[id] as usize;
 }
 assert!(result==if refused{Err(Error::Resource)}else{Ok(count)},"TRAVERSAL_EXACT_RESULT_OR_REFUSAL");
 kani::cover!(result==Err(Error::Resource)&&count>0,"TRAVERSAL_PARTIAL_REFUSAL_REACHABLE");
}
#[kani::proof] #[kani::unwind(4)]
fn actual_rebuild_then_deferred_validation() {
 let rows:Rows=kani::any();let all=Handles{tables:kani::any()};let mut ctx=context();
 let built=rebuild(rows,&mut ctx,Limits{rows:N,edges:6,bytes:0});
 if let Ok(state)=built {
  ctx.hits=[0;N];let before=state;let mut budget=ValidationBudget{rows:0,edges:0,limits:Limits{rows:N,edges:2*N,bytes:0}};
  let result=validate_table(&state,&all,&Read,&mut ctx,&mut budget);
  assert!(result.is_ok()==references_exist(&rows,&all),"DEFERRED_FK_EXACT_COMPLETE_TARGET_ACCEPTANCE");
  assert!(state==before,"VALIDATION_PRIMARY_AND_REBUILT_INDEX_FRAME");
  assert!(budget.rows==Row::len(&rows)&&budget.edges==2*Row::len(&rows),"VALIDATION_COMPILED_FOREIGN_BUDGET");
  if result.is_ok(){for id in 0..N{assert!(ctx.hits[id]==if rows[id].is_some(){1}else{0},"VALIDATION_EACH_PRIMARY_EXACTLY_ONCE");}}
  kani::cover!(result==Err(Error::MissingParent{table:2}),"MISSING_LATE_COUNTRY_PARENT_REACHABLE");
  kani::cover!(result==Err(Error::MissingParent{table:0}),"MISSING_REORDERED_ORGANIZATION_PARENT_REACHABLE");
  kani::cover!(result.is_ok()&&ctx.lookups==6,"VALIDATION_ALL_SIX_REFERENCES_REACHABLE");
 }
}
#[kani::proof] #[kani::unwind(4)]
fn actual_late_target_construction_and_lookup_refusal() {
 let row=Row{score:Some(239),country:Some(2),organization:Some(0),valid:true};
 let mut ctx=context();let state=rebuild([None,Some(row),None],&mut ctx,Limits{rows:3,edges:6,bytes:0}).unwrap();
 let empty=Handles{tables:[[false;N];3]};let mut budget=ValidationBudget{rows:0,edges:0,limits:Limits{rows:3,edges:6,bytes:0}};
 assert!(validate_table(&state,&empty,&Read,&mut ctx,&mut budget)==Err(Error::MissingParent{table:2}),"REBUILD_DEFERS_FOREIGN_UNTIL_COMPLETE_TARGET");
 let mut complete=empty;complete.tables[2][2]=true;complete.tables[0][0]=true;
 let mut budget=ValidationBudget{rows:0,edges:0,limits:Limits{rows:3,edges:6,bytes:0}};
 assert!(validate_table(&state,&complete,&Read,&mut ctx,&mut budget)==Ok(()),"LATE_REORDERED_TARGET_PARENTS_ACCEPTED");
 ctx.fail_lookup=true;let mut budget=ValidationBudget{rows:0,edges:0,limits:Limits{rows:3,edges:6,bytes:0}};
 assert!(validate_table(&state,&complete,&Read,&mut ctx,&mut budget)==Err(Error::Resource),"LOOKUP_REFUSAL_PROPAGATES_UNCHANGED");
 assert!(exact_indexes(&state),"LOOKUP_REFUSAL_PRESERVES_REBUILT_INDEXES");
 kani::cover!(complete.tables[0][0]&&complete.tables[2][2],"REORDERED_LATE_TABLE_CONSTRUCTION_REACHABLE");
}
#[kani::proof] #[kani::unwind(4)]
fn actual_compiled_reverse_dispatch() {
 let rows:Rows=kani::any();let mut ctx=context();let built=rebuild(rows,&mut ctx,Limits{rows:3,edges:6,bytes:0});
 if let Ok(state)=built {
  let table:usize=kani::any();let key:u8=kani::any();let mut edges=Edges::new();
  let parent=EmptyState{indexes:()};let handles=(&parent,(&state,(&parent,())));
  let result=Children::incoming(&handles,&Read,RowId{table,key},&mut|edge|edges.push(edge));
  assert!(result==Ok(()),"COMPILED_REVERSE_DISPATCH_COMPLETES");
  let mut position=0;
  for id in 0..N {
   let matched=rows[id].is_some_and(|r|if table==2{r.country==Some(key)}else if table==0{r.organization==Some(key)}else{false});
   if matched {
    let expected=Dependent{row:RowId{table:TABLE,key:id as u8},index:if table==2{1}else{2},rule:if table==2{DeleteRule::Cascade}else{DeleteRule::Restrict}};
    assert!(edges.entries[position]==Some(expected),"COMPILED_REVERSE_EXACT_ROW_INDEX_RULE");position+=1;
   }
  }
  assert!(edges.count==position,"COMPILED_REVERSE_COMPLETE_NO_EXTRA_OR_MISSING_EDGES");
  for slot in position..N{assert!(edges.entries[slot].is_none(),"COMPILED_REVERSE_EXTERIOR_FRAME");}
  let mut called=0;let refused=Children::incoming(&handles,&Read,RowId{table,key},&mut|_|{called+=1;Err(Error::Limit)});
  assert!(refused==if position==0{Ok(())}else{Err(Error::Limit)},"COMPILED_REVERSE_VISITOR_REFUSAL_PROPAGATES");
  assert!(called==if position==0{0}else{1},"COMPILED_REVERSE_STOPS_AT_FIRST_VISITOR_REFUSAL");
  kani::cover!(table==2&&position==N,"NONHEAD_CASCADE_ALL_DEPENDENTS_REACHABLE");
  kani::cover!(table==0&&position==N,"TAIL_RESTRICT_ALL_DEPENDENTS_REACHABLE");
 }
}
