#[kani::proof]
#[kani::unwind(4)]
fn fused_affine_entry_refusal_preserves_rows_and_disposes_captured_input(){
 let old:u8=kani::any();let neighbor:u8=kani::any();let new:u8=kani::any();let mode_reject:bool=kani::any();
 let (mut rows,mut context)=fixture(old,neighbor);let old_ptr=address(rows.get(&0).unwrap());let neighbor_ptr=address(rows.get(&1).unwrap());
 let input=row(2,new);let called=Cell::new(0);
 let output:Result<u8>=Row::edit_with(&mut rows,0,if mode_reject{WriteMode::Insert}else{WriteMode::Replace},&mut context,|current,_|{
  called.set(called.get()+1);assert!(current.unwrap().payload.byte==old&&drops()==[0,0,0],"exact source fallible preparation sees the existing owner before mutation");
  drop(input);Err(Error::Resource)
 });
 assert!(output==Err(if mode_reject{Error::DuplicatePrimary}else{Error::Resource})&&called.get()==u8::from(!mode_reject),
  "exact source mode refusal precedes preparation and callback refusal preserves its exact error");
 assert!(rows.len()==2&&address(rows.get(&0).unwrap())==old_ptr&&rows.get(&0).unwrap().payload.byte==old,
  "exact source Entry rejection preserves old allocation identity and arbitrary byte");
 assert!(address(rows.get(&1).unwrap())==neighbor_ptr&&rows.get(&1).unwrap().payload.byte==neighbor,
  "exact source Entry rejection frames neighbor ownership");
 assert!(drops()==[0,0,1],"exact source rejected callback or unused FnOnce capture disposes input exactly once");
 drop(rows);assert!(drops()==[1,1,1],"natural rejected Entry-seam cleanup returns each remaining owner once");
 kani::cover!(mode_reject&&new==255,"mode rejects before invoking its owning callback capture");
 kani::cover!(!mode_reject&&new==0,"fallible owning prepare rejects before installation");
}
