#![allow(dead_code)]
extern crate self as map_bench_protocol;
pub mod api;
mod api_cases;
pub const HIGH:u64=1<<63;
pub fn key_of(n:u64)->u64 {n/2+if n.is_multiple_of(2){0}else{HIGH}}
pub fn ordinal(k:u64)->u64 {if k<HIGH{k*2}else{(k-HIGH)*2+1}}
fn main(){
 for kind in ["hash-map","hash-set","radix-map","bloom-filter"] {
  let mut names_at_first=None;
  for size in [100,1100,10000,100000] {
   let cases=api_cases::cases(kind,size,&[]);
   let mut names=std::collections::BTreeSet::new();
   for case in cases {
    assert!(names.insert(case.name));
    assert!(!case.methods.is_empty() && !case.steps.is_empty() && case.operations>0);
    if size==100 {println!("{}\t{}\t{}",kind,case.name,case.methods.join(","));}
   }
   if let Some(expected)=&names_at_first {assert_eq!(&names,expected);} else {names_at_first=Some(names);}
  }
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn catalogs(){main();}
 #[test]fn hash_pair_oracle_rejects_mismatch(){
  let case=api_cases::cases("hash-map",100,&[]).into_iter().find(|c|c.name=="iter_prefix32").unwrap();
  let mut out=api::Output::default();
  out.ids=(0u64..32).map(|k|k.to_le_bytes().to_vec()).collect();out.values=(0..32).map(Some).collect();
  case.steps[0].expected.check(&out,"valid subset");out.values[0]=Some(99);
  assert!(std::panic::catch_unwind(||case.steps[0].expected.check(&out,"invalid pair")).is_err());
 }
 #[test]fn hash_set_oracle_rejects_short_or_duplicate_page(){
  let case=api_cases::cases("hash-set",100,&[]).into_iter().find(|c|c.name=="iter_prefix32").unwrap();
  let mut out=api::Output::default();out.values=(0..32).map(Some).collect();
  case.steps[0].expected.check(&out,"valid subset");out.values.pop();
  assert!(std::panic::catch_unwind(||case.steps[0].expected.check(&out,"short")).is_err());
  out.values.push(Some(0));assert!(std::panic::catch_unwind(||case.steps[0].expected.check(&out,"duplicate")).is_err());
 }
}
