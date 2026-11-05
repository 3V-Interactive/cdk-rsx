// Finite owned graph. Each slot is an entire reverse entry; absent entries are
// absent from the modeled database. No interior mutation or application callback.
use crate::{DeleteRule, Error, Limits, Result, RowId};
use crate::planner::{self, Dependent, Graph, Plan};
fn row(id: usize) -> RowId<u8> { RowId { table: id / 2, key: (id % 2) as u8 } }
#[derive(Clone, Copy)]
struct Edge { parent: usize, child: usize, index: usize, rule: DeleteRule }
struct OwnedGraph<const E: usize> { present: [bool; 4], edges: [Edge; E] }
impl<const E: usize> Graph<u8> for OwnedGraph<E> {
    fn exists(&self, value: RowId<u8>) -> Result<bool> {
        if value.table >= 2 || value.key >= 2 { return Ok(false); }
        Ok(self.present[value.table * 2 + value.key as usize])
    }
    fn incoming(&self, value: RowId<u8>, mut visit: impl FnMut(Dependent<u8>) -> Result<()>) -> Result<()> {
        for edge in self.edges {
            if row(edge.parent) == value {
                visit(Dependent { row: row(edge.child), index: edge.index, rule: edge.rule })?;
            }
        }
        Ok(())
    }
}
fn edge(parent: usize, child: usize, index: usize, rule: DeleteRule) -> Edge { Edge { parent, child, index, rule } }
fn generous() -> Limits { Limits { rows: 8, edges: 16, bytes: 4096 } }
fn cycle() -> OwnedGraph<2> { OwnedGraph { present: [true; 4], edges: [edge(0,2,0,DeleteRule::Cascade),edge(2,0,0,DeleteRule::Cascade)] } }
