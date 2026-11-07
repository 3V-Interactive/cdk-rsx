#[kani::proof]
#[kani::unwind(4)]
fn actual_emitted_split_rebuild_retires_each_fresh_edge(){
 let a:u8=kani::any();let b:u8=kani::any();let mut image=Image::new();
 using(&mut image,||{ownership::scope(|o|{
  let pair=Pair::from_owned_fields(o,PairFields{a:fresh(o,a),b:fresh(o,b)});
  assert!(context::fixture_loans()==2,"actual emitted rebuild leaves only lexical brand and complete target token");
  let ids=(pair.a.block,pair.b.block);
  assert!(ids.0.offset()!=ids.1.offset() && (byte(&pair.a),byte(&pair.b))==(a,b),"actual emitted target holds two distinct fresh initialized edges");
  let fields=Pair::split_owned(pair);
  assert!(context::fixture_loans()==3,"actual emitted split transfers source protection into both field tokens");
  let pair=Pair::from_owned_fields(o,fields);
  assert!((pair.a.block,pair.b.block)==ids && (byte(&pair.a),byte(&pair.b))==(a,b),"actual emitted roundtrip preserves each complete owning descriptor and byte");
  drop(pair);
  assert!(context::fixture_loans()==1 && with_storage(|s|Ok(s.len(ids.0).is_err()&&s.len(ids.1).is_err())).unwrap(),"actual emitted retirement ends each fresh allocation before lexical brand cleanup");
 });assert!(check_no_loans().is_ok(),"actual emitted owners leave no outstanding loan before normal completion");Ok(())}).unwrap();
 assert!(image.a.is_none()&&image.b.is_none()&&image.created==2&&image.retired==2&&image.finishes==1,"actual emitted natural cleanup releases both physical Box allocations exactly once");
 assert!(context_id().is_err()&&with_storage(|_|Ok(())).is_err(),"actual emitted caller naturally clears TLS and epoch");
 kani::cover!(a==255&&b==0,"unequal extreme bytes reach actual emitted owning split rebuild and natural cleanup");
}
