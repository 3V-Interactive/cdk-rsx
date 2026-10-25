mod schema;
use binrw::BinRead;
use candid::{binary_parser::Header, de::{DecoderConfig, IDLDeserialize}};
use std::{alloc::{GlobalAlloc, Layout, System}, hint::black_box, io::Cursor, sync::atomic::{AtomicBool, AtomicUsize, Ordering}, time::Instant};
struct CountAlloc;
static COUNT: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for CountAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNT.load(Ordering::Relaxed) { ALLOCS.fetch_add(1, Ordering::Relaxed); BYTES.fetch_add(layout.size(), Ordering::Relaxed); }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if COUNT.load(Ordering::Relaxed) { ALLOCS.fetch_add(1, Ordering::Relaxed); BYTES.fetch_add(size, Ordering::Relaxed); }
        unsafe { System.realloc(ptr, layout, size) }
    }
}
#[global_allocator] static ALLOC: CountAlloc = CountAlloc;
fn measure(mut f: impl FnMut(), reps: usize) -> serde_json::Value {
    for _ in 0..10 { f(); }
    ALLOCS.store(0, Ordering::Relaxed); BYTES.store(0, Ordering::Relaxed); COUNT.store(true, Ordering::Relaxed);
    f(); COUNT.store(false, Ordering::Relaxed);
    let allocs = ALLOCS.load(Ordering::Relaxed); let bytes = BYTES.load(Ordering::Relaxed);
    let mut ns = Vec::new();
    for _ in 0..7 { let now = Instant::now(); for _ in 0..reps { f(); } ns.push(now.elapsed().as_nanos() as u64 / reps as u64); }
    ns.sort_unstable(); serde_json::json!({"median_ns":ns[3],"allocations_and_reallocations":allocs,"allocated_or_reallocated_bytes":bytes,"samples_ns":ns})
}
fn main() {
    let dir = std::env::args().nth(1).expect("input directory");
    let mut cases = Vec::new();
    let mut cfg = DecoderConfig::new(); cfg.set_decoding_quota(10_000_000).set_skipping_quota(10_000).set_full_error_message(false);
    for name in ["small", "repeated_records", "large_vector_blob"] {
        let bytes = std::fs::read(format!("{dir}/endpoint_001.{name}.args")).unwrap();
        let mut cursor=Cursor::new(bytes.as_slice()); let header = Header::read_le_args(&mut cursor,(None,)).unwrap();
        let header_len=cursor.position(); let (env,args)=header.to_types().unwrap();
        let parse_only=measure(|| { let mut cursor=Cursor::new(bytes.as_slice()); black_box(Header::read_le_args(&mut cursor,(None,)).unwrap()); },1000);
        let make_graph=measure(|| { black_box(header.to_types().unwrap()); },1000);
        let new_decoder=measure(|| { black_box(IDLDeserialize::new_with_config(black_box(&bytes),&cfg).unwrap()); },1000);
        let alternating_new_decoder=measure(|| { black_box(IDLDeserialize::new_with_config(b"DIDL\0\0",&cfg).unwrap()); black_box(IDLDeserialize::new_with_config(black_box(&bytes),&cfg).unwrap()); },1000);
        let decode=measure(|| { let mut d=IDLDeserialize::new_with_config(black_box(&bytes),&cfg).unwrap(); black_box(d.get_value::<schema::Envelope>().unwrap()); d.done().unwrap(); },1000);
        cases.push(serde_json::json!({"case":name,"input_bytes":bytes.len(),"header_bytes":header_len,"table_entries":env.0.len(),"arguments":args.len(),"parse_only":parse_only,"make_graph":make_graph,"new_decoder":new_decoder,"alternating_new_decoder":alternating_new_decoder,"decode":decode}));
    }
    println!("{}",serde_json::to_string_pretty(&serde_json::json!({"warning":"Native timing only, not IC instruction cost; expected Rust type environment remains warm; no encode between repeats","cases":cases})).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    use candid::{CandidType, types::{Type, TypeEnv, TypeInner}};
    use serde::Deserialize;
    fn cfg() -> DecoderConfig { let mut c=DecoderConfig::new(); c.set_decoding_quota(1_000_000).set_skipping_quota(1_000_000).set_full_error_message(false); c }
    fn quota<T: for<'de> Deserialize<'de> + CandidType>(bytes:&[u8]) -> Result<(usize,usize),String> {
        let c=cfg(); let mut d=IDLDeserialize::new_with_config(bytes,&c).map_err(|e|format!("{e:?}"))?;
        let _=d.get_value::<T>().map_err(|e|format!("{e:?}"))?; d.done().map_err(|e|format!("{e:?}"))?;
        let cost=d.get_config().compute_cost(&c); Ok((cost.decoding_quota.unwrap(),cost.skipping_quota.unwrap()))
    }
    #[test]
    fn same_header_different_values_and_quota() {
        let one=candid::encode_one(vec![1u64,2,3]).unwrap(); let two=candid::encode_one(vec![9u64,8]).unwrap();
        assert_eq!(candid::decode_one::<Vec<u64>>(&one).unwrap(),vec![1,2,3]);
        assert_eq!(candid::decode_one::<Vec<u64>>(&two).unwrap(),vec![9,8]);
        let cold=quota::<Vec<u64>>(&one).unwrap(); let warm=quota::<Vec<u64>>(&one).unwrap(); assert_eq!(cold,warm); assert_eq!(warm,(71,0));
    }
    #[test]
    fn hits_still_apply_strict_header_and_type_limits() {
        let bytes=candid::encode_one(vec![1u64,2,3]).unwrap();
        let mut input=Cursor::new(bytes.as_slice()); let _=Header::read_le_args(&mut input,(None,)).unwrap(); let len=input.position() as usize;
        assert_eq!(candid::decode_one::<Vec<u64>>(&bytes).unwrap(),vec![1,2,3]);
        let mut c=cfg();c.set_max_header_len(len-1); assert!(IDLDeserialize::new_with_config(&bytes,&c).is_err());
        let mut c=cfg();c.set_max_type_len(0); assert!(IDLDeserialize::new_with_config(&bytes,&c).is_err());
        let mut c=cfg();c.set_max_header_len(len).set_max_type_len(1);assert!(IDLDeserialize::new_with_config(&bytes,&c).is_ok());
    }
    #[test]
    fn hits_still_apply_header_quota_in_same_order() {
        let bytes=candid::encode_one(vec![1u64,2,3]).unwrap();
        let mut input=Cursor::new(bytes.as_slice()); let _=Header::read_le_args(&mut input,(None,)).unwrap(); let len=input.position() as usize;
        for _ in 0..2 { let mut c=cfg(); c.set_decoding_quota(4*len-1); assert!(IDLDeserialize::new_with_config(&bytes,&c).is_err()); }
        let mut c=cfg(); c.set_decoding_quota(4*len); let d=IDLDeserialize::new_with_config(&bytes,&c).unwrap(); assert_eq!(d.get_config().decoding_quota,Some(0));
    }
    #[test]
    fn malformed_and_truncated_values_cannot_reuse_prior_success() {
        let good=candid::encode_one(vec![true,false]).unwrap(); assert_eq!(candid::decode_one::<Vec<bool>>(&good).unwrap(),vec![true,false]);
        let mut bad=good.clone(); *bad.last_mut().unwrap()=2;
        for _ in 0..2 { assert!(candid::decode_one::<Vec<bool>>(&bad).is_err()); assert!(candid::decode_one::<Vec<bool>>(&good[..good.len()-1]).is_err()); }
        let mut trailing=good.clone(); trailing.push(0); assert!(candid::decode_one::<Vec<bool>>(&trailing).is_err());
        assert_eq!(candid::decode_one::<Vec<bool>>(&good).unwrap(),vec![true,false]);
    }
    #[test]
    fn argument_position_errors_done_and_backtracking_are_preserved() {
        let bytes=candid::encode_args((1u32,Some("bad".to_string()),vec![8u8])).unwrap();
        for _ in 0..2 { let mut d=IDLDeserialize::new(&bytes).unwrap(); assert_eq!(d.get_value::<u32>().unwrap(),1); assert_eq!(d.get_value::<Option<u64>>().unwrap(),None); assert_eq!(d.get_value::<Vec<u8>>().unwrap(),vec![8]); assert!(d.is_done()); d.done().unwrap(); }
        let mut d=IDLDeserialize::new(&bytes).unwrap(); assert!(d.get_value::<String>().is_err()); assert!(!d.is_done());
        let bytes=candid::encode_args((1u32,2u64)).unwrap(); for _ in 0..2 { let mut d=IDLDeserialize::new(&bytes).unwrap(); assert_eq!(d.get_value::<u32>().unwrap(),1); d.done().unwrap(); }
    }
    #[test]
    fn many_argument_types_use_immutable_types_and_per_decoder_cursor() {
        let mut bytes=b"DIDL\0".to_vec(); bytes.extend_from_slice(&[0xac,0x02]); bytes.resize(bytes.len()+300,0x7f);
        for _ in 0..2 { let mut a=IDLDeserialize::new(&bytes).unwrap(); let mut b=IDLDeserialize::new(&bytes).unwrap(); for _ in 0..300 { a.get_value::<()>().unwrap(); b.get_value::<()>().unwrap(); } assert!(a.is_done()&&b.is_done()); a.done().unwrap(); b.done().unwrap(); }
    }
    #[test]
    fn oversized_headers_remain_accepted_without_cache_admission() {
        let mut bytes=b"DIDL\0".to_vec(); bytes.extend_from_slice(&[0x88,0x27]); bytes.resize(bytes.len()+5000,0x7f);
        for _ in 0..2 { let mut d=IDLDeserialize::new(&bytes).unwrap(); d.done().unwrap(); }
        let mut c=cfg();c.set_max_header_len(4096); assert!(IDLDeserialize::new_with_config(&bytes,&c).is_err());
    }
    #[test]
    fn mutated_header_bytes_are_checked_and_independent_of_cached_graph() {
        let bytes=candid::encode_one(vec![1u64]).unwrap(); assert_eq!(candid::decode_one::<Vec<u64>>(&bytes).unwrap(),vec![1]);
        for i in 0..9.min(bytes.len()) { let mut changed=bytes.clone(); changed[i]^=0x80; let result=quota::<Vec<u64>>(&changed); assert!(result.is_err(),"mutation {i} unexpectedly parsed"); }
    }
    #[test]
    fn dynamic_expected_environment_cannot_mutate_cached_wire_table() {
        let bytes=candid::encode_one(vec![1u64,2]).unwrap();
        let mut first=TypeEnv::new(); first.0.insert("caller_alias".into(),TypeInner::Nat64.into());
        let mut second=TypeEnv::new(); second.0.insert("caller_alias".into(),TypeInner::Text.into());
        let expected:Type=TypeInner::Vec(TypeInner::Nat64.into()).into();
        let mut d=IDLDeserialize::new(&bytes).unwrap(); let _=d.get_value_with_type(&first,&expected).unwrap(); d.done().unwrap();
        let mut d=IDLDeserialize::new(&bytes).unwrap(); let _=d.get_value_with_type(&second,&expected).unwrap(); d.done().unwrap();
        assert_eq!(candid::decode_one::<Vec<u64>>(&bytes).unwrap(),vec![1,2]);
    }
    #[test]
    fn table_entry_admission_cap_is_not_a_new_decoder_limit() {
        let mut bytes=b"DIDL".to_vec(); bytes.extend_from_slice(&[0xac,0x02]);
        for _ in 0..300 { bytes.extend_from_slice(&[0x6e,0x7f]); } bytes.extend_from_slice(&[1,0,0]);
        for _ in 0..2 { assert_eq!(candid::decode_one::<Option<()>>(&bytes).unwrap(),None); }
        let mut c=cfg();c.set_max_type_len(256);assert!(IDLDeserialize::new_with_config(&bytes,&c).is_err());
        let mut c=cfg();c.set_max_type_len(300);assert!(IDLDeserialize::new_with_config(&bytes,&c).is_ok());
    }

}
