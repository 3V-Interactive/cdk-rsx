//! Compile-time native admission is stronger than a manual NyxusData marker.
use cdk_rsx_collections_minima::graph::{
    DeltaGraph, FrozenGraph, PackedGraph, PagedGraph,
    algorithms::{BfsCursor, IntersectionCursor},
};
use cdk_rsx_memory_abi::{Physical, physical};
const _: Physical = physical::<PackedGraph>();
const _: Physical = physical::<PagedGraph>();
const _: Physical = physical::<DeltaGraph>();
const _: Physical = physical::<FrozenGraph>();
const _: Physical = physical::<BfsCursor>();
const _: Physical = physical::<IntersectionCursor>();
#[test]
fn rooted_graph_carriers_have_explicit_admitted_physical_representations() {
    // The assertions execute at compile time, before a fixture can be installed.
}
