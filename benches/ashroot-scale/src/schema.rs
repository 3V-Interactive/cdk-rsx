//! Pure interpreting rules shared by the fixture's static declarations.
use crate::rows::Model;
use cdk_rsx_ashroot::*;
pub const RULES_POLICY:[u8;32]=cdk_rsx_memory_abi::semantic_contract("ashroot-scale-rules-v1",&[],&[crate::config::POLICY,cdk_rsx_source_policy::source_policy!("schema.rs","rows.rs","generated_rows.rs")]);
macro_rules! projection {
    ($name:ident,$position:ty,$key:ty,$body:expr) => {
        pub struct $name;
        impl<S:TableSpec> Projection<S> for $name where S::Row:Model {
            type Key=$key;
            type Position=$position;
            const POLICY:[u8;32]=RULES_POLICY;
            fn project(row:&S::Row)->Result<Option<Self::Key>> { ($body)(row) }
        }
    };
}
projection!(Score,I0,u64,|row:&S::Row|Ok(Some(row.score())));
projection!(Name,I1,<S::Row as Model>::Name,|row:&S::Row|Ok(Some(row.name())));
projection!(Country,I2,u32,|row:&S::Row|Ok(Some(row.country())));
projection!(Composite,I3,(u32,u64),|row:&S::Row|Ok(Some((row.country(),row.score()))));
projection!(MaybeScore,I4,u64,|row:&S::Row|Ok(row.active().then_some(row.score())));
projection!(External,I5,u128,|row:&S::Row|Ok(Some(u128::from(row.seed())*65537)));
projection!(FlagCountry,I6,(bool,u32),|row:&S::Row|Ok(Some((row.active(),row.country()))));
projection!(Nested,I7,((u32,u64),u64),|row:&S::Row|Ok(Some(((row.country(),row.score()),row.seed()))));
#[cfg(feature="indexes0")]type ParentPosition=I0;
#[cfg(feature="indexes4")]type ParentPosition=I4;
#[cfg(feature="indexes8")]type ParentPosition=Next<I7>;
pub struct Parent;
impl<S:TableSpec<Key=u64>>Projection<S>for Parent where S::Row:Model{
    type Key=u64;type Position=ParentPosition;const POLICY:[u8;32]=RULES_POLICY;
    fn project(row:&S::Row)->Result<Option<u64>>{Ok(row.parent())}
}
// SAFETY: Model rows are Copy/resource-free. Both paths invoke the same pure
// setter, clearing only their canonical bool+u64 nullable-reference fields.
unsafe impl<S:TableSpec<Key=u64>>NullableProjection<S>for Parent where S::Row:Model{
    fn preview<R>(row:&S::Row,read:impl FnOnce(&S::Row)->Result<R>)->Result<R>{let mut next=*row;next.set_parent(None);read(&next)}
    fn clear(row:&mut S::Row){row.set_parent(None)}
}
pub mod v1 { use super::*; include!("generated_schema.rs"); }
#[cfg(feature="v2")]
pub mod v2 { use super::*; include!("generated_schema_v2.rs"); include!("generated_migration.rs"); }
#[cfg(not(feature="v2"))]pub use v1::*;
#[cfg(feature="v2")]pub use v2::*;
