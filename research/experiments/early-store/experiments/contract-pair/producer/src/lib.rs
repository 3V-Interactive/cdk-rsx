#![allow(long_running_const_eval)]
use cdk_rsx_store::codec::{ContractId, graph::{ContractGraph, ContractNode, Shape}};
use core::any::TypeId;
struct Dag<const N: usize>;
trait Graph { const GRAPH: ContractGraph; }
impl Graph for Dag<0> {
    const GRAPH: ContractGraph = ContractGraph::new(&ContractNode {
        anchor: None,
        value: Shape { local: [1;32], children: &[] },
        object: Shape { local: [2;32], children: &[] },
    });
}
macro_rules! dag {
    ($n:literal,$p:literal) => { impl Graph for Dag<$n> {
        const GRAPH: ContractGraph = ContractGraph::new(&ContractNode {
            anchor: Some(TypeId::of::<Self>()),
            value: Shape { local: [$n;32], children: &[Dag::<$p>::GRAPH.value(),Dag::<$p>::GRAPH.value()] },
            object: Shape { local: [$n;32], children: &[Dag::<$p>::GRAPH.object(),Dag::<$p>::GRAPH.value()] },
        });
    }};
}
dag!(1,0);
dag!(2,1);
dag!(3,2);
dag!(4,3);
dag!(5,4);
dag!(6,5);
dag!(7,6);
dag!(8,7);
dag!(9,8);
dag!(10,9);
pub struct Root<const N: usize>;
impl<const N: usize> Root<N> {
    const MODULE: ContractGraph = ContractGraph::new(&ContractNode {
        anchor: None,
        value: Shape { local: [41;32], children: &[Dag::<10>::GRAPH.object()] },
        object: Shape { local: [42;32], children: &[Dag::<10>::GRAPH.object()] },
    });
    const GRAPH: ContractGraph = ContractGraph::new(&ContractNode {
        anchor: Some(TypeId::of::<Self>()),
        value: Shape { local: [43;32], children: &[Self::MODULE.value(),Self::MODULE.value()] },
        object: Shape { local: [44;32], children: &[Self::MODULE.object(),Self::MODULE.object()] },
    });
    #[cfg(feature="hash-reuse")]
    const PAIR: (ContractId,ContractId) = Self::GRAPH.contract_pair();
    #[cfg(feature="hash-reuse")]
    pub const VALUE: ContractId = Self::PAIR.0;
    #[cfg(feature="hash-reuse")]
    pub const OBJECT: ContractId = Self::PAIR.1;
    #[cfg(not(feature="hash-reuse"))]
    pub const VALUE: ContractId = Self::GRAPH.contract();
    #[cfg(not(feature="hash-reuse"))]
    pub const OBJECT: ContractId = Self::GRAPH.object_contract();
}
#[cfg(feature="lazy-boundary")]
mod boundary {
use super::*;
// Value is a legal leaf. Only the object projection is intentionally invalid:
// an unanchored recursive object cannot close a backreference.
const BAD_GRAPH: ContractGraph = unsafe {ContractGraph::from_static(&raw const BAD_NODE)};
static BAD_NODE: ContractNode = ContractNode {
    anchor: None,
    value: Shape { local: [61;32], children: &[] },
    object: Shape { local: [62;32], children: &[BAD_GRAPH.object()] },
};
pub struct ValueOnly;
impl ValueOnly {
    #[cfg(feature="hash-reuse")]
    const PAIR: (ContractId,ContractId) = BAD_GRAPH.contract_pair();
    #[cfg(feature="hash-reuse")]
    pub const VALUE: ContractId = Self::PAIR.0;
    #[cfg(not(feature="hash-reuse"))]
    pub const VALUE: ContractId = BAD_GRAPH.contract();
}

}
#[cfg(feature="lazy-boundary")]
pub use boundary::ValueOnly;
