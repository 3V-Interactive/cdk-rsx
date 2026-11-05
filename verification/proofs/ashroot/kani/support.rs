// Finite owned graph. Each slot is an entire reverse entry; absent entries are
// absent from the modeled database. No interior mutation or application callback.
use crate::{DeleteRule, Error, Limits, Result, RowId};
use crate::planner::{self, Dependent, Graph, Plan};
fn row(id: usize) -> RowId<u8> { RowId { table: id / 2, key: (id % 2) as u8 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Edge { enabled: bool, parent: usize, child: usize, index: usize, rule: DeleteRule }
#[derive(Clone, Debug, PartialEq, Eq)]
struct OwnedGraph<const E: usize> { present: [bool; 4], edges: [Edge; E] }
impl<const E: usize> Graph<u8> for OwnedGraph<E> {
    fn exists(&self, value: RowId<u8>) -> Result<bool> {
        if value.table >= 2 || value.key >= 2 { return Ok(false); }
        Ok(self.present[value.table * 2 + value.key as usize])
    }
    fn incoming(&self, value: RowId<u8>, mut visit: impl FnMut(Dependent<u8>) -> Result<()>) -> Result<()> {
        for edge in self.edges {
            if edge.enabled && row(edge.parent) == value {
                visit(Dependent { row: row(edge.child), index: edge.index, rule: edge.rule })?;
            }
        }
        Ok(())
    }
}
fn edge(parent: usize, child: usize, index: usize, rule: DeleteRule) -> Edge { Edge { enabled: true, parent, child, index, rule } }
fn generous() -> Limits { Limits { rows: 8, edges: 16, bytes: 4096 } }
fn cycle() -> OwnedGraph<2> { OwnedGraph { present: [true; 4], edges: [edge(0,2,0,DeleteRule::Cascade),edge(2,0,0,DeleteRule::Cascade)] } }

fn row_charge() -> usize { 2 * core::mem::size_of::<RowId<u8>>() }
fn edit_charge(new_row: bool) -> usize {
    2 * core::mem::size_of::<planner::Nullify<u8>>()
        + if new_row { core::mem::size_of::<RowId<u8>>() } else { 0 }
}
fn transient() -> OwnedGraph<8> {
    use DeleteRule::*;
    OwnedGraph { present: [true; 4], edges: [
        edge(0,2,0,SetNull), edge(0,2,1,SetNull), edge(0,2,1,SetNull),
        edge(0,2,2,Cascade), edge(0,2,3,Cascade), edge(2,0,0,Cascade),
        edge(2,3,0,SetNull), edge(2,3,1,SetNull),
    ] }
}
fn transient_bytes() -> usize { 2 * row_charge() + 2 * edit_charge(true) + 2 * edit_charge(false) }
fn assert_unique(plan: &Plan<u8>) {
    for i in 0..plan.rows().len() {
        for j in 0..i { assert!(plan.rows()[i] != plan.rows()[j]); }
    }
    for i in 0..plan.nullifies().len() {
        assert!(!plan.rows().contains(&plan.nullifies()[i].row));
        for j in 0..i { assert!(plan.nullifies()[i] != plan.nullifies()[j]); }
    }
}
