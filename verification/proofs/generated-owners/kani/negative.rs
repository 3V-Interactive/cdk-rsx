#[kani::proof]
#[kani::unwind(4)]
fn negative_ordinary_raw_drop_retires_neighbor(){
 let a:u8=kani::any();let b:u8=kani::any();let mut image=Image::new();
 let raw_retired=using(&mut image,||{let raw_retired=ownership::scope(|o|{
  let pair=Pair::from_owned_fields(o,PairFields{a:fresh(o,a),b:fresh(o,b)});
  let aid=pair.a.block;let bid=pair.b.block;
  let PairFields{a,b:survivor}=Pair::split_owned(pair);drop(a);
  assert!(context::fixture_loans()==2,"actual partial field Drop leaves lexical brand and surviving field token");
  assert!(with_storage(|s|Ok(s.len(aid).is_err()&&s.len(bid)==Ok(1))).unwrap(),"actual partial field retirement removes only its own allocation");
  assert!(survivor.block==bid&&byte(&survivor)==b,"actual surviving field retains its block identity and initialized byte");
  let snapshot=Edge{block:survivor.block};drop(snapshot);
  let raw_retired=with_storage(|s|Ok(s.len(bid).is_err())).unwrap();
  drop(survivor);
  assert!(context::fixture_loans()==1,"actual surviving field cleanup releases its token once");
  raw_retired
 });assert!(check_no_loans().is_ok(),"actual partial caller reaches completion only after all field loans end");Ok(raw_retired)}).unwrap();
 assert!(image.a.is_none()&&image.b.is_none()&&image.retired==2&&image.finishes==1,"actual partial cleanup naturally releases both Boxes and completes once");
 kani::cover!(a==0&&b==255,"negative raw carrier disposal premise has a reachable unequal owning witness");
 assert!(raw_retired,"NEGATIVE_CONTROL_RAW_CARRIER_DROP_RETIRES_RESOURCE");
}
