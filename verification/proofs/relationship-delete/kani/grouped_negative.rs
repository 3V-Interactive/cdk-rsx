fn same_row(a:Option<Row>,b:Option<Row>)->bool{match(a,b){(None,None)=>true,(Some(a),Some(b))=>a.a==b.a&&a.b==b.b&&a.a_set==b.a_set&&a.b_set==b.b_set&&a.base==b.base&&a.payload==b.payload&&a.require_pair==b.require_pair,_=>false}}
#[kani::proof]
#[kani::unwind(4)]
fn negative_intent_count_equals_nullified_rows(){
 let payloads:[u8;N]=kani::any();let db=initial_group(payloads);let before=*db.handles.state.borrow();
 let survivor=before.rows[1].unwrap();let mut partial=survivor;partial.a_set=false;
 assert!(validate(&partial)==Err(Error::InvalidKey),"one nullable clear is an invalid intermediate candidate for this pure validator");
 assert!(Score::project(&partial)==Ok(Some(1)),"one nullable clear would transiently collide with the unaffected unique neighbor");
 let plan=planner::fixture(vec![RowId{table:TABLE,key:0}],vec![Nullify{row:RowId{table:TABLE,key:1},index:0},Nullify{row:RowId{table:TABLE,key:1},index:1}],144);
 let mut gate=RootData{poisoned:false};let scope=Scope(PhantomData);let context=Context(PhantomData);
 let result=db.selected_delete(&scope,plan,&mut gate,context,Limits{rows:3,edges:8,bytes:4096});
 assert!(matches!(result,Ok(outcome) if outcome.deleted==1&&outcome.nullified==1),"actual grouped deletion reports one deleted row and one surviving nullified row");
 let after=*db.handles.state.borrow();let mut expected=survivor;expected.a_set=false;expected.b_set=false;
 assert!(after.rows[0].is_none()&&same_row(after.rows[1],Some(expected))&&same_row(after.rows[2],before.rows[2]),"actual apply-new clears both survivor fields together and preserves the complete neighbor row");
 assert!(entries_are(&after.indexes.0,[None,None,None])&&entries_are(&after.indexes.1.0,[None,None,None]),"actual grouped final state removes exactly the two foreign-reference index entries");
 assert!(entries_are(&after.indexes.1.1.0,[None,Some(0),Some(1)]),"actual final unique state reuses the deleted owner key and preserves the untouched neighbor key");
 assert!(!gate.poisoned&&gate.healthy()==Ok(()),"actual grouped normal completion finishes the same existing native gate");
 kani::cover!(payloads==[255,17,0],"negative intent-row count reaches the complete successful grouped trace");
 assert!(matches!(result,Ok(outcome) if outcome.nullified==2),"NEGATIVE_GROUPED_INTENTS_COUNT_AS_NULLIFIED_ROWS");
}
