pub mod catalog;
pub mod root;
pub const REVISION:u64=if cfg!(feature="revision-two") {2} else {1};
#[cdk_rsx::update]
fn seed(length:u32) {root::with(|c|c.seed(length));}
#[cdk_rsx::query]
fn info()->Vec<u64> {root::read(|c|c.info())}
#[cdk_rsx::update]
fn drain()->Vec<(u64,String)> {root::with(|c|c.drain())}
#[cdk_rsx::query]
fn stats()->Vec<u64> {
    let(s,r,t)=cdk_rsx::storage_statistics().unwrap();
    vec![s.live_resources,s.retired_resources,s.allocated_blocks,s.allocated_bytes,r.physical_bytes,r.logical_bytes,t.physical_bytes,t.logical_bytes]
}
