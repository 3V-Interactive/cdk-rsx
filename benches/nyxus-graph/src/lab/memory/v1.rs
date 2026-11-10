use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_graph_nyxus::NyxusGraph;
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::lab) graph: NyxusGraph,
}
const POLICY: [u8; 32] = if cfg!(feature = "reject-contract") {
    [0xff; 32]
} else {
    NyxusGraph::CONTRACT
};
#[cdk_rsx_store::memory(owner=crate::lab, dependencies=[POLICY])]
pub struct Memory;
const _: cdk_rsx_store::__private::Physical = cdk_rsx_store::__private::physical::<NyxusGraph>();
