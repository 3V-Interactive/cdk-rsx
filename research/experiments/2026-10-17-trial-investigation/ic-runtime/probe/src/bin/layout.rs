use cdk_rsx_store::{Store, memory::{VecMemory, HybridMemory}, storage::{Read,Write}};
fn main() {
    println!("{{\"target\":\"native64\",\"purpose\":\"layout only; no IC instruction attribution\",\"backend_vec\":{},\"store_vec\":{},\"store_hybrid_vec\":{},\"read_frame\":{},\"write_frame\":{}}}",
        std::mem::size_of::<VecMemory>(),std::mem::size_of::<Store<VecMemory>>(),std::mem::size_of::<Store<HybridMemory<VecMemory,VecMemory>>>(),std::mem::size_of::<Read<VecMemory>>(),std::mem::size_of::<Write<VecMemory>>());
}
