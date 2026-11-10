//! Source generation; no future physical row is admitted through this schema.
use super::super::{rows::Data, schema::*};
use crate::model::{self, Id, Row};
use cdk_rsx_ashroot::*;
pub const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "overhead-checked-v1",
    &[],
    &[
        super::super::schema::POLICY,
        cdk_rsx_source_policy::source_policy!("v1.rs"),
    ],
);
declare_table!(ReindexRows, P12, Row, cdk_rsx_ashroot::list![Ordered<Score0>]);
declare_table!(RecodeRows, P13, Row, FourIndexes);
declare_table!(ConsumeRows, P14, Row, FourIndexes);
declare_table!(RemovedRows, P15, Row, cdk_rsx_ashroot::list![Ordered<Score0>]);
declare_table!(
    ChildRows,
    P16,
    Row,
    cdk_rsx_ashroot::list![Foreign<Owner0,ReindexRows,Restrict>]
);
#[cfg(not(feature = "minima"))]
declare_table!(OwnedRows, P17, super::super::rows::OwnedV1, FourIndexes);
pub struct Spec;
impl DatabaseSpec for Spec {
    type Key = Id;
    #[cfg(not(feature = "minima"))]
    type Tables = cdk_rsx_ashroot::list![
        Zero,
        One,
        Four,
        UniqueRows,
        Sparse,
        Parents,
        CascadeRows,
        RestrictRows,
        NullableRows,
        Cycle,
        Composite,
        CustomRows,
        ReindexRows,
        RecodeRows,
        ConsumeRows,
        RemovedRows,
        ChildRows,
        OwnedRows
    ];
    #[cfg(feature = "minima")]
    type Tables = cdk_rsx_ashroot::list![
        Zero,
        One,
        Four,
        UniqueRows,
        Sparse,
        Parents,
        CascadeRows,
        RestrictRows,
        NullableRows,
        Cycle,
        Composite,
        CustomRows,
        ReindexRows,
        RecodeRows,
        ConsumeRows,
        RemovedRows,
        ChildRows
    ];
    const POLICY: [u8; 32] = POLICY;
}
pub type Memory = cdk_rsx_ashroot::Memory<Spec>;
