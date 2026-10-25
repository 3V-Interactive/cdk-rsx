use candid::Principal;
use pocket_ic::PocketIcBuilder;
fn main(){
 let pic=PocketIcBuilder::new().with_application_subnet().build();
 let cid=pic.create_canister();pic.add_cycles(cid,1_000_000_000_000_000);
 let wasm=std::fs::read(std::env::var("ALLOCATOR_PROBE_WASM").unwrap_or_else(|_|"artifacts/probe.wasm".into())).unwrap();pic.install_canister(cid,wasm,vec![],None);
 println!("workload,size,trial,old_instructions,current_instructions,operations,checksum");
 for (kind,sizes,reps) in [(0,vec![8,16,32,64,512,2040],10000),(1,vec![16,64,512],100),(2,vec![8,64,512],100),(3,vec![2040],1000)] {
  for size in sizes {for trial in 1..=3 {
   let mut input=Vec::new();for value in [kind as u64,size as u64,reps as u64]{input.extend_from_slice(&value.to_le_bytes());}
   let mut results=Vec::new();for method in ["old","current"]{
    let bytes=pic.query_call(cid,Principal::anonymous(),method,input.clone()).unwrap();
    results.push((u64::from_le_bytes(bytes[..8].try_into().unwrap()),u64::from_le_bytes(bytes[8..16].try_into().unwrap()),u64::from_le_bytes(bytes[16..].try_into().unwrap())));
   }
   let expected:u64=match kind {
    0 | 3 => (0..reps).map(|i| (i as u8) as u64+((i as u8)^0x5a) as u64).sum(),
    1 => (0..reps).map(|r| (0..128).map(|i|((i+r) as u8) as u64).sum::<u64>()+(0..128).step_by(2).map(|i|((i+r) as u8) as u64).sum::<u64>()).sum(),
    2 => (0..reps).map(|r|(r as u8) as u64).sum::<u64>() * 9 * size as u64,
    _ => unreachable!(),
   };
   assert_eq!(results[0].1,expected);assert_eq!(results[1].1,expected);assert_eq!(results[0].2,results[1].2);
   println!("{kind},{size},{trial},{},{},{},{}",results[0].0,results[1].0,results[0].2,results[0].1);
  }}
 }
}
