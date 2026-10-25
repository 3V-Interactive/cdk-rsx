use cdk_rsx_store::{Codec,codec::ContractHash,module::ModuleRef};
use const_sha_root_fixture::root::memory::current::Memory;
const ROOT:[u8;32]=<Memory as Codec>::CONTRACT;
const OBJECT:[u8;32]=<Memory as Codec>::OBJECT_CONTRACT;
const MODULE:[u8;32]=<ModuleRef<Memory> as Codec>::CONTRACT;
const MODULE_OBJECT:[u8;32]=<ModuleRef<Memory> as Codec>::OBJECT_CONTRACT;
const FRAMED:[u8;32]=ContractHash::codec("probe\0domain",7,8192,Some(3)).bytes(b"\0\x01\xff").child([0xa7;32]).u64(0x1020304050607080).finish();
const NONE:[u8;32]=ContractHash::codec("probe\0domain",7,8192,None).bytes(b"").finish();
const ABC:[u8;32]=sha2_const_stable::Sha256::new().update(b"abc").finalize();
fn show(name:&str,value:&[u8]){print!("{name} ");for b in value{print!("{b:02x}");}println!();}
fn main(){show("root",&ROOT);show("object",&OBJECT);show("module",&MODULE);show("module_object",&MODULE_OBJECT);show("framed",&FRAMED);show("none",&NONE);show("abc",&ABC);show("did",const_sha_root_fixture::root::candid().expect("native Candid descriptor").as_bytes());println!("graph_limits {} {}",cdk_rsx_store::codec::graph::MAX_GRAPH_DEPTH,cdk_rsx_store::codec::graph::MAX_GRAPH_VISITS);}
