#[kani::proof]
#[kani::unwind(4)]
fn actual_emitted_empty_brand_keeps_pending_and_source_loans(){
 let word:u8=kani::any();let mut provider=Provider::new(word);
 using(&mut provider,||{ownership::scope(|o|{
  let empty=Empty::from_owned_fields(o,EmptyFields::default());
  assert!(context::fixture_loans()==2,"actual empty owner has lexical brand plus target loan");
  let fields=Empty::split_owned(empty);
  assert!(context::fixture_loans()==1,"actual zero-field split drops source token while retaining the emitted lifetime brand");
  drop(Empty::from_owned_fields(o,fields));
  assert!(context::fixture_loans()==1,"actual empty target disposal releases only its own token");
 });assert!(check_no_loans().is_ok(),"actual empty lexical cleanup reaches the normal completion fence");Ok(())}).unwrap();
 assert!(provider.finishes==1&&provider.discards.get()==0&&context_id().is_err(),"actual empty generated owner completes once with natural TLS cleanup");
 kani::cover!(word==255,"branded zero-field emitted split and rebuild reach natural frame completion");
}
