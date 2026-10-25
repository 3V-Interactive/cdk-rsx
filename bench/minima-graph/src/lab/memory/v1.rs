use cdk_rsx_collections::nyxus::{Box, NyxusData};
use cdk_rsx_collections_minima::{
    Root,
    graph::{
        algorithms::BfsCursor, csr::FrozenGraph, delta::DeltaGraph, pages::PagedGraph,
        pma::PackedGraph,
    },
};
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(in crate::lab) root: Root,
    pub(in crate::lab) frozen: Option<Box<FrozenGraph>>,
    pub(in crate::lab) packed: Option<Box<PackedGraph>>,
    pub(in crate::lab) paged: Option<Box<PagedGraph>>,
    pub(in crate::lab) delta: Option<Box<DeltaGraph>>,
    pub(in crate::lab) bfs: Option<Box<BfsCursor>>,
    pub(in crate::lab) kind: u8,
}
#[cdk_rsx_store::memory(owner=crate::lab, dependencies=[
    cdk_rsx_engine_minima::MINIMA_POLICY,
    cdk_rsx_collections_minima::COLLECTIONS_POLICY,
    FrozenGraph::CONTRACT, PackedGraph::CONTRACT, PagedGraph::CONTRACT, DeltaGraph::CONTRACT, BfsCursor::CONTRACT,
    crate::lab::LAB_POLICY,
])]
pub struct Memory;

// Compile the complete cursor field graphs, including the intersection carrier
// that is transient in this fixture. NyxusData alone does not prove ABI tags.
const _: cdk_rsx_store::__private::Physical = cdk_rsx_store::__private::physical::<BfsCursor>();
const _: cdk_rsx_store::__private::Physical = cdk_rsx_store::__private::physical::<
    cdk_rsx_collections_minima::graph::algorithms::IntersectionCursor,
>();
