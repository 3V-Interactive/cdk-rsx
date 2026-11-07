fn same_row(a:Option<Row>,b:Option<Row>)->bool{match(a,b){(None,None)=>true,(Some(a),Some(b))=>a.a==b.a&&a.b==b.b&&a.a_set==b.a_set&&a.b_set==b.b_set&&a.base==b.base&&a.payload==b.payload&&a.require_pair==b.require_pair,_=>false}}
fn same_state(a:State,b:State)->bool{same_row(a.rows[0],b.rows[0])&&same_row(a.rows[1],b.rows[1])&&same_row(a.rows[2],b.rows[2])&&entries_are(&a.indexes.0,b.indexes.0.entries)&&entries_are(&a.indexes.1.0,b.indexes.1.0.entries)&&entries_are(&a.indexes.1.1.0,b.indexes.1.1.0.entries)}
#[kani::proof]
#[kani::unwind(4)]
fn actual_unaffected_unique_refuses_before_group_commit(){
 let payloads:[u8;N]=kani::any();let db=initial_group(payloads);
 {let mut state=db.handles.state.borrow_mut();state.rows[0].as_mut().unwrap().base=2;state.rows[2].as_mut().unwrap().base=0;state.indexes.1.1.0.entries=[Some(2),Some(3),Some(0)];}
 let before=*db.handles.state.borrow();
 let plan=planner::fixture(vec![RowId{table:TABLE,key:0}],vec![Nullify{row:RowId{table:TABLE,key:1},index:0},Nullify{row:RowId{table:TABLE,key:1},index:1}],144);
 let mut gate=RootData{poisoned:false};let scope=Scope(PhantomData);
 let result=db.selected_delete(&scope,plan,&mut gate,Context(PhantomData),Limits{rows:3,edges:8,bytes:4096});
 assert!(matches!(result,Err(Error::Unique{index:2})),"actual grouped preflight rejects a final key owned by an unaffected row");
 assert!(same_state(*db.handles.state.borrow(),before),"actual grouped unique refusal leaves all primary rows and index entries unchanged");
 assert!(!gate.poisoned&&gate.healthy()==Ok(()),"actual grouped unique refusal occurs before the existing native gate begins");
 kani::cover!(payloads==[255,17,0],"unaffected-owner refusal is reachable with all symbolic row payloads retained");
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_cross_candidate_unique_refuses_before_group_commit(){
 let payloads:[u8;N]=kani::any();let db=initial_group(payloads);
 {let mut state=db.handles.state.borrow_mut();state.rows[0].as_mut().unwrap().base=3;state.rows[1].as_mut().unwrap().b_set=false;state.rows[1].as_mut().unwrap().require_pair=false;state.rows[2].as_mut().unwrap().b_set=true;state.rows[2].as_mut().unwrap().base=0;state.indexes.1.0.entries=[None,None,Some(0)];state.indexes.1.1.0.entries=[Some(3),Some(2),Some(1)];}
 let before=*db.handles.state.borrow();
 let plan=planner::fixture(vec![RowId{table:TABLE,key:0}],vec![Nullify{row:RowId{table:TABLE,key:1},index:0},Nullify{row:RowId{table:TABLE,key:2},index:1}],160);
 let mut gate=RootData{poisoned:false};let scope=Scope(PhantomData);
 let result=db.selected_delete(&scope,plan,&mut gate,Context(PhantomData),Limits{rows:3,edges:8,bytes:4096});
 assert!(matches!(result,Err(Error::Unique{index:2})),"actual global batch validation rejects two newly prepared candidates with the same unique key");
 assert!(same_state(*db.handles.state.borrow(),before),"actual cross-candidate refusal leaves complete primary and index state unchanged");
 assert!(!gate.poisoned&&gate.healthy()==Ok(()),"actual cross-candidate validation completes before the native gate begins");
 kani::cover!(payloads==[0,17,255],"global new-key collision is reachable despite both separate candidate preparations succeeding");
}
