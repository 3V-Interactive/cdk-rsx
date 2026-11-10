//! Structural schema coverage beyond both former tuple arity limits.
#![feature(rustc_attrs)]
#![allow(internal_features)]
#![recursion_limit = "512"]
use cdk_rsx_ashroot::{
    Cascade, Database, Error, Foreign, Limits, Ordered, Position, Projection, Result, TableSpec,
    Unique,
    backend::{Nyxus, Resources},
};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_store::{Actor, Store};

const POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "ashroot-scalable-schema-test-v1",
    &[include_str!("scalable.rs")],
);
const fn numbered_policy(number: usize) -> [u8; 32] {
    let bytes = number.to_le_bytes();
    let mut configuration = [0; 32];
    let mut i = 0;
    while i < bytes.len() {
        configuration[i] = bytes[i];
        i += 1;
    }
    cdk_rsx_memory_abi::semantic_contract("numbered-schema", &[], &[POLICY, configuration])
}
cdk_rsx_ashroot::positions! {P0,P1,P2,P3,P4,P5,P6,P7,P8,P9,P10,P11,P12,P13,P14,P15,P16,P17,P18,P19,P20,P21,P22,P23,P24}
trait NumberPosition<const N: usize> {
    type Position: Position;
}
struct Positions;
macro_rules! position_map{($($n:literal=>$position:ty),+)=>{$(impl NumberPosition<$n> for Positions{type Position=$position;})+};}
position_map!(0=>P0,1=>P1,2=>P2,3=>P3,4=>P4,5=>P5,6=>P6,7=>P7,8=>P8,9=>P9,10=>P10,11=>P11,12=>P12,13=>P13,14=>P14,15=>P15,16=>P16,17=>P17,18=>P18,19=>P19,20=>P20,21=>P21,22=>P22,23=>P23);

#[derive(NyxusData)]
struct Row {
    value: u64,
}
struct Wide;
struct By<const N: usize>;
struct ToLast;
impl<const N: usize> Projection<Wide> for By<N>
where
    Positions: NumberPosition<N>,
{
    type Key = u64;
    type Position = <Positions as NumberPosition<N>>::Position;
    const POLICY: [u8; 32] = numbered_policy(N);
    fn project(row: &Row) -> Result<Option<u64>> {
        Ok(Some(
            row.value.checked_add(N as u64).ok_or(Error::InvalidKey)?,
        ))
    }
}
impl Projection<Wide> for ToLast {
    type Key = u64;
    type Position = P24;
    const POLICY: [u8; 32] = POLICY;
    fn project(_: &Row) -> Result<Option<u64>> {
        Ok(Some(7))
    }
}
unsafe impl TableSpec for Wide {
    type Key = u64;
    type Row = Row;
    type Backend = Nyxus;
    type Position = P0;
    type Indexes = cdk_rsx_ashroot::list![Ordered<By<0>>,Ordered<By<1>>,Ordered<By<2>>,Ordered<By<3>>,
        Ordered<By<4>>,Ordered<By<5>>,Ordered<By<6>>,Ordered<By<7>>,Ordered<By<8>>,Ordered<By<9>>,
        Ordered<By<10>>,Ordered<By<11>>,Ordered<By<12>>,Ordered<By<13>>,Ordered<By<14>>,Ordered<By<15>>,
        Ordered<By<16>>,Ordered<By<17>>,Ordered<By<18>>,Ordered<By<19>>,Ordered<By<20>>,Ordered<By<21>>,
        Ordered<By<22>>,Unique<By<23>>,Foreign<ToLast,T16,Cascade>];
    const POLICY: [u8; 32] = numbered_policy(100);
}
struct Numbered<const N: usize>;
unsafe impl<const N: usize> TableSpec for Numbered<N>
where
    Positions: NumberPosition<N>,
{
    type Key = u64;
    type Row = Row;
    type Backend = Nyxus;
    type Position = <Positions as NumberPosition<N>>::Position;
    type Indexes = cdk_rsx_ashroot::list![];
    const POLICY: [u8; 32] = numbered_policy(N);
}
type T1 = Numbered<1>;
type T2 = Numbered<2>;
type T3 = Numbered<3>;
type T4 = Numbered<4>;
type T5 = Numbered<5>;
type T6 = Numbered<6>;
type T7 = Numbered<7>;
type T8 = Numbered<8>;
type T9 = Numbered<9>;
type T10 = Numbered<10>;
type T11 = Numbered<11>;
type T12 = Numbered<12>;
type T13 = Numbered<13>;
type T14 = Numbered<14>;
type T15 = Numbered<15>;
type T16 = Numbered<16>;
cdk_rsx_ashroot::database! {Large{key:u64,tables:[Wide,T1,T2,T3,T4,T5,T6,T7,T8,T9,T10,T11,T12,T13,T14,T15,T16],policy:POLICY}}
cdk_rsx_ashroot::database! {Empty{key:u64,tables:[],policy:POLICY}}

mod root {
    use super::*;
    cdk_rsx_store::module_memory! {
        owner=crate::root,data=(),dependencies=[POLICY];
        pub(crate) struct Memory;
        pub struct Children{large:cdk_rsx_ashroot::Memory<Large>,empty:cdk_rsx_ashroot::Memory<Empty>}
    }
    pub fn install() -> (Actor<Memory>, Database<Large>, Database<Empty>) {
        let actor = Store::default()
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, ())?;
                let reference = root.reference();
                let children = reference.children(scope, &KEY)?;
                children.large.attach(
                    scope,
                    Database::<Large>::create(scope, &Resources::default()).unwrap(),
                )?;
                children.empty.attach(
                    scope,
                    Database::<Empty>::create(scope, &Resources::default()).unwrap(),
                )?;
                drop(children);
                Ok(root)
            })
            .unwrap();
        let (large, empty) = actor
            .read(|scope, root| {
                let children = root.children(scope, &KEY)?;
                Ok((
                    Database::bind(
                        scope,
                        children.large.reference(scope)?.unwrap(),
                        Resources::default(),
                    )
                    .unwrap(),
                    Database::bind(
                        scope,
                        children.empty.reference(scope)?.unwrap(),
                        Resources::default(),
                    )
                    .unwrap(),
                ))
            })
            .unwrap();
        (actor, large, empty)
    }
}

#[test]
fn seventeen_table_catalog_and_twenty_five_indexes_have_no_tuple_arity_dependency() {
    let () = const {
        <cdk_rsx_ashroot::list![
            Wide, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, T15, T16
        ] as cdk_rsx_ashroot::__private::Tables<Large>>::CHECK
    };
    const CATALOG: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<root::Memory>();
    // App root, two closed databases, and seventeen distinct table memories.
    assert_eq!(CATALOG.module_count(), 20);
    let (actor, db, empty) = root::install();
    macro_rules! ordinary_tables{($($table:ty),+)=>{$(
        actor.with(|scope,_|Ok(db.insert::<$table>(scope,7,Row{value:70}))).unwrap().unwrap();
        assert_eq!(actor.read(|scope,_|Ok(db.read::<$table,_>(scope,|table|table.with_row(7,|row|row.unwrap().value)))).unwrap().unwrap(),70);
        actor.with(|scope,_|Ok(db.replace::<$table>(scope,7,Row{value:71}))).unwrap().unwrap();
    )+};}
    ordinary_tables!(
        T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, T15, T16
    );
    actor
        .with(|scope, _| Ok(db.insert::<Wide>(scope, 1, Row { value: 10 })))
        .unwrap()
        .unwrap();
    actor
        .with(|scope, _| Ok(db.insert::<Wide>(scope, 2, Row { value: 20 })))
        .unwrap()
        .unwrap();
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.replace::<Wide>(scope, 1, Row { value: 20 })))
            .unwrap(),
        Err(Error::Unique { index: 23 })
    );
    actor
        .with(|scope, _| Ok(db.replace::<Wide>(scope, 1, Row { value: 30 })))
        .unwrap()
        .unwrap();
    actor
        .read(|scope, _| {
            Ok(db.read::<Wide, _>(scope, |table| {
                macro_rules! indexes{($($n:literal),+)=>{$(
            assert_eq!(table.index::<By<$n>>().len(),2);
            assert_eq!(table.index::<By<$n>>().first(30+$n),Some(1));
            assert_eq!(table.index::<By<$n>>().first(20+$n),Some(2));
        )+};}
                indexes!(
                    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
                    22, 23
                );
                assert_eq!(table.index::<ToLast>().len(), 2);
                assert_eq!(table.index::<ToLast>().first(7), Some(1));
                assert_eq!(table.with_row(1, |row| row.unwrap().value)?, 30);
                Ok(())
            }))
        })
        .unwrap()
        .unwrap();
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.remove::<Wide>(scope, 1, Limits::default())))
            .unwrap(),
        Ok(1)
    );
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.remove::<T16>(scope, 7, Limits::default())))
            .unwrap(),
        Ok(2)
    );
    assert_eq!(
        actor
            .with(|scope, _| Ok(db.clear_all(scope, Limits::default())))
            .unwrap(),
        Ok(15)
    );
    assert_eq!(
        actor
            .with(|scope, _| Ok(empty.clear_all(scope, Limits::default())))
            .unwrap(),
        Ok(0)
    );
    assert_eq!(
        actor
            .with(|scope, _| Ok(empty.clear_all(
                scope,
                Limits {
                    rows: 0,
                    edges: 0,
                    bytes: 0
                }
            )))
            .unwrap(),
        Err(Error::Limit)
    );
}
