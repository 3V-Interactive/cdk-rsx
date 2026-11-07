#[kani::proof]
#[kani::unwind(4)]
fn negative_affine_approved_replacement_keeps_displaced_owner_live(){
 let (mut rows,mut context)=fixture(7,9);let input=row(2,11);
 Row::edit_with(&mut rows,0,WriteMode::Replace,&mut context,|_,_|Ok((input,()))).unwrap();
 assert!(rows.get(&0).unwrap().payload.byte==11&&drops()==[1,0,0],"exact source replacement completed before the disposal counterexample");
 let displaced_count=drops()[0];
 drop(rows);
 assert!(drops()==[1,1,1],"negative owning caller still executes exact natural cleanup");
 kani::cover!(true,"exact source owning replacement reaches the designated displaced-owner false claim");
 assert!(displaced_count==0,"NEGATIVE_CONTROL_DISPLACED_OWNER_NOT_DISPOSED");
}
