use cdk_rsx_store::{Codec, Result};
struct Bad;
impl Codec for Bad {
    const SCHEMA: u64 = 123;
    const MAX_SIZE: usize = 1;
    const OBJECT_SIZE: Option<usize> = Some(1);
    const OBJECT_ALIGN: usize = 16;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> { out.push(0); Ok(()) }
    fn decode(_: &[u8]) -> Result<Self> { Ok(Self) }
}
mod v1 {
    #[derive(cdk_rsx_store::Persistent, cdk_rsx_store::MemoryContract)]
    struct Memory { child: cdk_rsx_store::collections::sequence::HistoryRing<super::Bad> }
}
fn main() {}
