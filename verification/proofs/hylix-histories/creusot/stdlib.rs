// Narrow standard-library TCB. No Arena/State outcome is an axiom.
use creusot_std::std::option::OptionExt;
extern_spec! {
 impl<V> HashMap<u64,V> {
  #[ensures(forall<k:Int> !result@.contains(k))]
  fn new()->Self;
  #[ensures(match result {Some(v)=>self@.get(key@)==Some(*v),None=>self@.get(key@)==None})]
  fn get<'a>(&'a self,key:&u64)->Option<&'a V>;
  #[ensures((^self)@==self@.insert(key@,value))]
  #[ensures(result==self@.get(key@))]
  fn insert(&mut self,key:u64,value:V)->Option<V>;
 }
}
