//! Statically selected integrity contract shared by both memory generations.
use super::rows::Data;
use crate::model::{self, Id, Row};
use cdk_rsx_ashroot::{index::Definition, *};
#[cfg(feature = "hylix")]
pub type Engine = cdk_rsx_ashroot::backend::Hylix;
#[cfg(feature = "minima")]
pub type Engine = cdk_rsx_ashroot::backend::Minima;
#[cfg(not(any(feature = "hylix", feature = "minima")))]
pub type Engine = cdk_rsx_ashroot::backend::Nyxus;
// Source-generation helpers, physical rows and ownership; target meaning is separate.
pub const POLICY: [u8; 32] =
    cdk_rsx_source_policy::source_policy!("schema.rs", "rows.rs", "../../model.rs");
cdk_rsx_ashroot::positions! {pub P0,P1,P2,P3,P4,P5,P6,P7,P8,P9,P10,P11,P12,P13,P14,P15,P16,P17,P18}
macro_rules! project {
    ($name:ident,$position:ty,$key:ty,$helper:ident) => {
        pub struct $name;
        impl<S: TableSpec> Projection<S> for $name
        where
            S::Row: Data,
        {
            type Key = $key;
            type Position = $position;
            const POLICY: [u8; 32] = POLICY;
            fn project(row: &S::Row) -> Result<Option<Self::Key>> {
                Ok(Some(model::$helper(row.base())))
            }
        }
    };
}
project!(Age0, P0, u64, age);
project!(Age1, P1, u64, age);
project!(Name0, P0, Text<24>, name);
project!(Name1, P1, Text<24>, name);
project!(Name2, P2, Text<24>, name);
project!(Country1, P1, u64, country);
project!(Country2, P2, u64, country);
project!(Score0, P0, u64, score);
project!(Score3, P3, u64, score);
project!(Composite0, P0, (u64, u64), composite);
project!(OwnerScore2, P2, (u64, u64), owner_score);
pub struct MaybeScore;
impl<S: TableSpec> Projection<S> for MaybeScore
where
    S::Row: Data,
{
    type Key = u64;
    type Position = P0;
    const POLICY: [u8; 32] = POLICY;
    fn project(row: &S::Row) -> Result<Option<u64>> {
        Ok(model::sparse(row.base()))
    }
}
macro_rules! reference {
    ($name:ident,$pos:ty,$helper:ident,$field:ident,$present:ident) => {
        pub struct $name;
        impl<S: TableSpec<Key = Id, Row = Row>> Projection<S> for $name {
            type Key = Id;
            type Position = $pos;
            const POLICY: [u8; 32] = POLICY;
            fn project(row: &Row) -> Result<Option<Id>> {
                Ok(model::$helper(row))
            }
        }
        // SAFETY: the Copy candidate and commit use exactly the same setter;
        // only this resource-free ID/presence pair changes.
        unsafe impl<S: TableSpec<Key = Id, Row = Row>> NullableProjection<S> for $name {
            fn preview<R>(row: &Row, read: impl FnOnce(&Row) -> Result<R>) -> Result<R> {
                let mut next = *row;
                <Self as NullableProjection<S>>::clear(&mut next);
                read(&next)
            }
            fn clear(row: &mut Row) {
                row.$field = 0;
                row.$present = false;
            }
        }
    };
}
reference!(Owner0, P0, owner, owner, has_owner);
reference!(Car1, P1, car, car, has_car);
macro_rules! declare_table {
    ($name:ident,$pos:ty,$row:ty,$indexes:ty)=>{
        cdk_rsx_ashroot::table!{unsafe pub $name{key:Id,row:$row,backend:Engine,position:$pos,indexes:$indexes,policy:POLICY,validate:|row|model::validate(Data::base(row))}}
    };
}
pub(crate) use declare_table;
pub type FourIndexes = cdk_rsx_ashroot::list![
    Ordered<Age0>,
    Ordered<Name1>,
    Ordered<Country2>,
    Descending<Score3>
];
declare_table!(Zero, P0, Row, cdk_rsx_ashroot::list![]);
declare_table!(One, P1, Row, cdk_rsx_ashroot::list![Descending<Score0>]);
declare_table!(Four, P2, Row, FourIndexes);
declare_table!(
    UniqueRows,
    P3,
    Row,
    cdk_rsx_ashroot::list![Unique<Name0>, Ordered<Age1>]
);
declare_table!(Sparse, P4, Row, cdk_rsx_ashroot::list![Ordered<MaybeScore>]);
declare_table!(Parents, P5, Row, cdk_rsx_ashroot::list![Ordered<Score0>]);
declare_table!(
    CascadeRows,
    P6,
    Row,
    cdk_rsx_ashroot::list![Foreign<Owner0,Parents,Cascade>,Foreign<Car1,Parents,Cascade>]
);
declare_table!(
    RestrictRows,
    P7,
    Row,
    cdk_rsx_ashroot::list![Foreign<Owner0,Parents,Restrict>]
);
declare_table!(
    NullableRows,
    P8,
    Row,
    cdk_rsx_ashroot::list![Foreign<Owner0,Parents,SetNull>,Foreign<Car1,Parents,SetNull>,Unique<OwnerScore2>]
);
declare_table!(
    Cycle,
    P9,
    Row,
    cdk_rsx_ashroot::list![Foreign<Owner0,Cycle,Cascade>,Foreign<Car1,Cycle,Cascade>]
);
declare_table!(Composite, P10, Row, cdk_rsx_ashroot::list![Ordered<Composite0>]);
declare_table!(CustomRows, P11, Row, cdk_rsx_ashroot::list![Count]);
pub struct Count;
pub struct CountView<'a> {
    total: &'a u64,
}
impl CountView<'_> {
    pub fn total(&self) -> u64 {
        *self.total
    }
}
// SAFETY: one scalar counts primary membership, with no owning edges or
// additional constraints. Reads are immutable; deltas exactly track membership.
unsafe impl Definition<CustomRows> for Count {
    type Storage = u64;
    type Delta = i8;
    type Position = P0;
    type Query<'a> = CountView<'a>;
    const POLICY: [u8; 32] = POLICY;
    fn new() -> u64 {
        0
    }
    fn prepare(
        _: &u64,
        _: Id,
        old: Option<&Row>,
        new: Option<&Row>,
        _: &mut impl FnMut(usize, Id) -> Result<bool>,
    ) -> Result<i8> {
        Ok(new.is_some() as i8 - old.is_some() as i8)
    }
    fn commit(storage: &mut u64, _: Id, delta: i8) {
        *storage = storage
            .checked_add_signed(delta as i64)
            .expect("count index overflow")
    }
    fn clear(storage: &mut u64) {
        *storage = 0
    }
    fn query(storage: &u64) -> CountView<'_> {
        CountView { total: storage }
    }
}
