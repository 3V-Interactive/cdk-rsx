//! Prepared graph oracle. Construction is outside the planner API timer and
//! remains included in whole-call/frame measurements for both implementations.
use crate::{api::Request, model::Id};
use cdk_rsx_ashroot::{
    DeleteRule, Result, RowId,
    planner::{Dependent, Graph},
};
use std::collections::{BTreeMap, BTreeSet};
pub struct GraphInput {
    rows: BTreeSet<Id>,
    incoming: BTreeMap<Id, Vec<(Id, usize)>>,
    pub rule: DeleteRule,
}
impl GraphInput {
    pub fn new(request: &Request) -> Self {
        let mut graph = Self {
            rows: BTreeSet::new(),
            incoming: BTreeMap::new(),
            rule: match request.filter {
                1 => DeleteRule::Restrict,
                2 => DeleteRule::SetNull,
                _ => DeleteRule::Cascade,
            },
        };
        for (id, row) in &request.rows {
            graph.rows.insert(Id(*id));
            if row.has_owner {
                graph
                    .incoming
                    .entry(Id(row.owner))
                    .or_default()
                    .push((Id(*id), 0));
            }
            if row.has_car {
                graph
                    .incoming
                    .entry(Id(row.car))
                    .or_default()
                    .push((Id(*id), 1));
            }
        }
        graph
    }
    pub fn exists(&self, id: Id) -> bool {
        self.rows.contains(&id)
    }
    pub fn incoming(&self, id: Id) -> &[(Id, usize)] {
        self.incoming.get(&id).map_or(&[], Vec::as_slice)
    }
}
impl Graph<Id> for GraphInput {
    fn exists(&self, row: RowId<Id>) -> Result<bool> {
        Ok(row.table == 0 && self.exists(row.key))
    }
    fn incoming(
        &self,
        row: RowId<Id>,
        mut visit: impl FnMut(Dependent<Id>) -> Result<()>,
    ) -> Result<()> {
        if row.table == 0 {
            for &(id, index) in self.incoming(row.key) {
                visit(Dependent {
                    row: RowId { table: 0, key: id },
                    index,
                    rule: if index == 0 {
                        self.rule
                    } else {
                        DeleteRule::Cascade
                    },
                })?;
            }
        }
        Ok(())
    }
}
