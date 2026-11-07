#[kani::proof]
#[kani::unwind(4)]
fn fused_affine_entry_vacant_mode_and_install_transfer_one_box(){
 let new:u8=kani::any();let neighbor:u8=kani::any();let allow:bool=kani::any();let upsert:bool=kani::any();
 DROPS.set([0;3]);let mut rows=EntryImage{target:None,neighbor:Some(row(1,neighbor))};
 static RESOURCES:Resources=Resources{};let mut context=Context::new(&RESOURCES);
 let input=row(2,new);let input_ptr=address(&input);let neighbor_ptr=address(rows.get(&1).unwrap());let called=Cell::new(false);
 let output=Row::edit_with(&mut rows,0,if allow{if upsert{WriteMode::Upsert}else{WriteMode::Insert}}else{WriteMode::Replace},&mut context,|current,_|{
  called.set(true);assert!(current.is_none()&&drops()==[0,0,0],"exact vacant source preflight observes absence with no premature owner disposal");Ok((input,3u8))
 });
 assert!(output==if allow{Ok(3)}else{Err(Error::MissingRow)}&&called.get()==allow,"exact source missing-row refusal precedes owning factory invocation");
 assert!(rows.contains_key(&0)==allow&&rows.len()==if allow{2}else{1},"exact vacant source installation occurs only after approval");
 if allow{assert!(rows.get(&0).unwrap().payload.byte==new&&address(rows.get(&0).unwrap())==input_ptr,"exact vacant source installs the original complete Box owner");}
 assert!(address(rows.get(&1).unwrap())==neighbor_ptr&&rows.get(&1).unwrap().payload.byte==neighbor,"vacant source mode and installation preserve neighbor allocation");
 assert!(drops()==if allow{[0,0,0]}else{[0,0,1]},"unused owning factory capture is disposed once when missing-row mode rejects");
 drop(rows);assert!(drops()==[0,1,1],"natural Entry-seam cleanup disposes input and neighbor once with no invented old owner");
 kani::cover!(allow&&!upsert&&new==255,"vacant mode approval reaches exact owning installation");
 kani::cover!(!allow&&new==0,"missing mode refusal drops unused owning callback capture");
 kani::cover!(allow&&upsert&&new==0,"upsert absent reaches owning vacant installation");
}
