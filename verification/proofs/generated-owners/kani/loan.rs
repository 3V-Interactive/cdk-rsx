#[kani::proof]
#[kani::unwind(4)]
fn actual_pending_owner_loan_survives_transfer_callback(){
 let value:u8=kani::any();let mut provider=Provider::new(value);
 let result=using(&mut provider,||{
  assert!(context_id().is_ok() && context::fixture_loans()==0,"actual provider entry establishes an empty current epoch");
  let result=ownership::scope(|owners|{
   assert!(context::fixture_loans()==1,"actual lexical Owners brand acquires its real ContextLoan");
   let owner=unsafe{owners.__produce(||{
    assert!(context::fixture_loans()==2,"actual pending target loan exists before Plain construction");Plain(value)
   })};
   let moved=unsafe{owner.__transfer(|raw,_|{
    assert!(context::fixture_loans()==2 && check_no_loans().is_err(),"actual source token stays live through transfer callback");raw.0
   })};
   assert!(context::fixture_loans()==1,"actual completed transfer releases only the source token");
   moved
  });
  assert!(context::fixture_loans()==0 && check_no_loans().is_ok(),"actual lexical cleanup leaves no loan before frame completion");
  Ok(result)
 }).unwrap();
 assert!(result==value && provider.word==value && provider.begins.get()==1 && provider.finishes==1
  && provider.discards.get()==0,"actual provider completes once after all Plain tokens end");
 assert!(context_id().is_err() && with_storage(|_|Ok(())).is_err(),"actual Reset clears epoch and provider TLS naturally");
 kani::cover!(value==255,"maximum Plain value reaches actual pending transfer and natural TLS cleanup");
}
