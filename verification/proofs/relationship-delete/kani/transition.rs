#[kani::proof]
#[kani::unwind(4)]
fn actual_second_null_intent_preserves_frontier_union(){
 let key:u8=kani::any();let row=id(1,key);let edge=Dependent{row,index:1,rule:DeleteRule::SetNull};
 let graph=Snapshot{key,links:[Some(Dependent{row,index:0,rule:DeleteRule::SetNull}),Some(edge),None],reads:std::cell::Cell::new(0),fail:false};
 let mut state=initial(key,false);let before=state.bytes;
 let result=selected_incoming(&graph,edge,&mut state,ample());
 assert!(result==Ok(())&&state.refusal.is_none(),"actual distinct SetNull callback completes without a refusal");
 assert!(state.rows==[id(0,key)]&&state.visited.len()==1&&state.visited.contains(&id(0,key)),"actual SetNull preserves the deletion frontier and visited identity");
 assert!(state.affected==2&&state.null_rows.len()==1&&state.null_rows.contains(&row),"actual second field intent preserves the visited union nullable affected-row count");
 assert!(state.edges==2&&state.bytes==before+2*core::mem::size_of::<Nullify<u8>>(),"actual distinct field charges one edge and two logical intent records without another row charge");
 assert!(graph.reads.get()==0,"actual known nullable row needs no new presence read");
 let edits=selected_filter(state.nullifies,&state.visited);
 assert!(edits==[Nullify{row,index:0},Nullify{row,index:1}],"actual BTreeSet finalization yields one complete sorted two-index survivor group");
 kani::cover!(key==255,"equal maximum primary bytes in distinct tables reach the sorted grouped-intent boundary");
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_later_cascade_filters_nulls_without_refunding_work(){
 let key:u8=kani::any();let row=id(1,key);let edge=Dependent{row,index:2,rule:DeleteRule::Cascade};
 let graph=Snapshot{key,links:[Some(Dependent{row,index:0,rule:DeleteRule::SetNull}),Some(Dependent{row,index:1,rule:DeleteRule::SetNull}),Some(edge)],reads:std::cell::Cell::new(0),fail:false};
 let mut state=initial(key,true);let before=state.bytes;
 let result=selected_incoming(&graph,edge,&mut state,ample());
 assert!(result==Ok(())&&state.refusal.is_none(),"actual Cascade of an already nullable row completes admission");
 assert!(state.rows==[id(0,key),row]&&state.visited.len()==2&&state.visited.contains(&row),"actual Cascade appends exactly one new frontier row and its full table-key identity");
 assert!(state.affected==2&&state.null_rows.len()==1,"actual Cascade never double-counts the already affected nullable row");
 assert!(state.edges==3&&state.bytes==before+2*core::mem::size_of::<RowId<u8>>(),"actual Cascade charges its deletion work in addition to prior nullable work");
 assert!(graph.reads.get()==0,"actual known nullable Cascade target uses the supplied prior presence fact");
 let bytes=state.bytes;let edits=selected_filter(state.nullifies,&state.visited);
 assert!(edits.is_empty()&&bytes==176,"actual final filter removes every now-deleted nullable intent without refunding logical planning bytes");
 kani::cover!(key==255,"later Cascade reaches null-intent elimination with all logical work retained");
}
