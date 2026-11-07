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
