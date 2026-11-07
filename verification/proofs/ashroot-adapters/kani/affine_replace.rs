#[kani::proof]
#[kani::unwind(4)]
fn fused_affine_entry_replaces_owned_box_after_approval(){
 let old:u8=kani::any();let neighbor:u8=kani::any();let new:u8=kani::any();let upsert:bool=kani::any();
 let (mut rows,mut context)=fixture(old,neighbor);let neighbor_ptr=address(rows.get(&1).unwrap());
 let input=row(2,new);let new_ptr=address(&input);let called=Cell::new(0);
 let output=Row::edit_with(&mut rows,0,if upsert{WriteMode::Upsert}else{WriteMode::Replace},&mut context,|current,_|{
  called.set(called.get()+1);
  assert!(current.unwrap().payload.byte==old&&drops()==[0,0,0],"exact source occupied Entry lends old owner before any disposal or installation");
  Ok((input,17u8))
 });
 assert!(output==Ok(17)&&called.get()==1,"exact source fused adapter calls successful preparation once and preserves its output");
 assert!(rows.len()==2&&rows.get(&0).unwrap().payload.byte==new&&address(rows.get(&0).unwrap())==new_ptr,
  "exact source Entry installs the exact input Box without cloning its allocation");
 assert!(address(rows.get(&1).unwrap())==neighbor_ptr&&rows.get(&1).unwrap().payload.byte==neighbor,
  "exact source owning replacement preserves the independent neighbor allocation and byte");
 assert!(drops()==[1,0,0],"exact source occupied Entry disposes displaced Box exactly once after approval");
 drop(rows);
 assert!(drops()==[1,1,1],"natural Entry-seam cleanup disposes only the final input and neighbor owners once");
 kani::cover!(!upsert&&old==0&&new==255&&neighbor==77,"distinct old new and neighbor bytes reach exact source owning replacement and cleanup");
 kani::cover!(upsert&&old==255&&new==0,"upsert present reaches the same exact owning replacement and disposal");
}
