#[kani::proof]
#[kani::unwind(4)]
fn fused_affine_entry_remove_borrows_then_disposes_one_owner(){
 let old:u8=kani::any();let neighbor:u8=kani::any();let allow:bool=kani::any();
 let (mut rows,mut context)=fixture(old,neighbor);let old_ptr=address(rows.get(&0).unwrap());let neighbor_ptr=address(rows.get(&1).unwrap());let called=Cell::new(0);
 let output=Row::remove_with(&mut rows,0,&mut context,|current,_|{
  called.set(called.get()+1);assert!(current.payload.byte==old&&address(current)==old_ptr&&drops()==[0,0,0],
   "exact source removal callback holds the still-live complete old Box");
  if allow{Ok(9u8)}else{Err(Error::Resource)}
 });
 assert!(called.get()==1&&output==if allow{Ok(9)}else{Err(Error::Resource)},"exact source removal preflight runs once and preserves its result");
 assert!(rows.contains_key(&0)==!allow&&rows.len()==if allow{1}else{2},"exact source Entry removes primary ownership only after callback approval");
 assert!(address(rows.get(&1).unwrap())==neighbor_ptr&&rows.get(&1).unwrap().payload.byte==neighbor,
  "exact source removal frames the independently owned neighbor");
 assert!(drops()==if allow{[1,0,0]}else{[0,0,0]},"exact source removal disposes its old owner once only on approval");
 drop(rows);assert!(drops()==[1,1,0],"natural final cleanup disposes remaining owners without double retirement");
 kani::cover!(allow&&old==255,"exact source owning remove approves and disposes exactly one Box");
 kani::cover!(!allow&&neighbor==255,"exact source owning remove refusal preserves both Boxes until cleanup");
}
