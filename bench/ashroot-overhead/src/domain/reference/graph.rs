//! Static incoming adjacency and direct two-phase relationship maintenance.
use super::{
    View, dispatch,
    memory::{self, Location},
    owning,
    storage::{self, Stored},
    tables::{self, Change, Spec, State},
};
use crate::{
    api::{self, op},
    model::{self, Id, Row},
};
use cdk_rsx_ashroot::{DeleteRule, Error, Limits, Result};
use cdk_rsx_store::{Access, Scope};
use std::collections::{BTreeMap, BTreeSet};
type Identity = (u8, Id);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Null {
    row: Identity,
    index: usize,
}
struct Plan {
    rows: Vec<Identity>,
    seen: BTreeSet<Identity>,
    nulls: Vec<Null>,
    bytes: usize,
}

impl<A: Access> View<'_, A> {
    fn incoming_table<S: Spec, R: Stored>(
        &self,
        parent: u8,
        key: Id,
        visit: &mut impl FnMut(usize, Id, DeleteRule) -> Result<()>,
    ) -> Result<()>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .read(self.access, |state: &State<R, S::Indexes>| {
                S::incoming(&state.indexes, parent, key, visit)
            })
    }
    fn incoming(
        &self,
        row: Identity,
        mut visit: impl FnMut(usize, Identity, DeleteRule) -> Result<()>,
    ) -> Result<()> {
        macro_rules! from {
            ($spec:ty,$table:expr) => {
                self.incoming_table::<$spec, Row>(row.0, row.1, &mut |index, id, rule| {
                    visit(index, ($table, id), rule)
                })?
            };
        }
        match row.0 {
            api::table::PARENTS => {
                from!(tables::Cascade, api::table::CASCADE);
                from!(tables::Restrict, api::table::RESTRICT);
                from!(tables::Nullable, api::table::NULLABLE);
            }
            api::table::CYCLE => from!(tables::Cycle, api::table::CYCLE),
            api::table::MIG_REINDEX => from!(tables::Migrate24, api::table::MIG_CHILD),
            _ => {}
        }
        Ok(())
    }
    fn plan(&self, roots: impl IntoIterator<Item = Identity>, limits: Limits) -> Result<Plan> {
        plan(
            roots,
            limits,
            |row| self.contains(row.0, row.1),
            |row, visit| self.incoming(row, |index, child, rule| visit(index, child, rule)),
        )
    }
}
fn plan(
    roots: impl IntoIterator<Item = Identity>,
    limits: Limits,
    mut exists: impl FnMut(Identity) -> Result<bool>,
    mut incoming: impl FnMut(
        Identity,
        &mut dyn FnMut(usize, Identity, DeleteRule) -> Result<()>,
    ) -> Result<()>,
) -> Result<Plan> {
    if limits.rows == 0 || limits.edges == 0 || limits.bytes == 0 {
        return Err(Error::Limit);
    }
    let mut plan = Plan {
        rows: Vec::new(),
        seen: BTreeSet::new(),
        nulls: Vec::new(),
        bytes: 0,
    };
    let mut nulls = BTreeSet::new();
    let mut null_rows = BTreeSet::new();
    let mut affected = 0usize;
    let mut roots_count = 0usize;
    for row in roots {
        roots_count = roots_count.checked_add(1).ok_or(Error::Limit)?;
        if roots_count > limits.rows {
            return Err(Error::Limit);
        }
        if plan.seen.contains(&row) {
            continue;
        }
        if !exists(row)? {
            return Err(Error::MissingRow);
        }
        admit(&mut plan, &null_rows, row, &mut affected, limits)?;
    }
    let mut cursor = 0;
    let mut edges = 0usize;
    while cursor < plan.rows.len() {
        let row = plan.rows[cursor];
        cursor += 1;
        incoming(row, &mut |index, child, rule| {
            edges = edges.checked_add(1).ok_or(Error::Limit)?;
            if edges > limits.edges {
                return Err(Error::Limit);
            }
            let deleted = plan.seen.contains(&child);
            if !deleted && !null_rows.contains(&child) && !exists(child)? {
                return Err(Error::Corrupt);
            }
            match rule {
                DeleteRule::Restrict => Err(Error::Restricted {
                    table: child.0 as usize,
                }),
                DeleteRule::Cascade if deleted => Ok(()),
                DeleteRule::Cascade => admit(&mut plan, &null_rows, child, &mut affected, limits),
                DeleteRule::SetNull if deleted => Ok(()),
                DeleteRule::SetNull => {
                    let edit = Null { row: child, index };
                    if nulls.contains(&edit) {
                        return Ok(());
                    }
                    let new = !null_rows.contains(&child);
                    if new && affected.checked_add(1).ok_or(Error::Limit)? > limits.rows {
                        return Err(Error::Limit);
                    }
                    let extra = 2 * core::mem::size_of::<Null>()
                        + if new {
                            core::mem::size_of::<Identity>()
                        } else {
                            0
                        };
                    charge(&mut plan.bytes, extra, limits)?;
                    if new {
                        null_rows.insert(child);
                        affected += 1;
                    }
                    nulls.insert(edit);
                    Ok(())
                }
            }
        })?;
    }
    plan.nulls = nulls
        .into_iter()
        .filter(|edit| !plan.seen.contains(&edit.row))
        .collect();
    Ok(plan)
}

fn charge(bytes: &mut usize, extra: usize, limits: Limits) -> Result<()> {
    *bytes = bytes.checked_add(extra).ok_or(Error::Limit)?;
    if *bytes > limits.bytes {
        Err(Error::Limit)
    } else {
        Ok(())
    }
}
fn admit(
    plan: &mut Plan,
    null_rows: &BTreeSet<Identity>,
    row: Identity,
    affected: &mut usize,
    limits: Limits,
) -> Result<()> {
    let new = !null_rows.contains(&row);
    if new && affected.checked_add(1).ok_or(Error::Limit)? > limits.rows {
        return Err(Error::Limit);
    }
    charge(
        &mut plan.bytes,
        2 * core::mem::size_of::<Identity>(),
        limits,
    )?;
    plan.seen.insert(row);
    plan.rows.push(row);
    if new {
        *affected += 1
    }
    Ok(())
}

struct LogicalChange {
    key: Id,
    delta: <tables::Nullable as Spec>::Delta,
    indices: Vec<usize>,
}
struct Patch {
    key: Id,
    row: Row,
    delta: <tables::Nullable as Spec>::Delta,
}
fn apply_old<K: cdk_rsx_ashroot::Key>(index: &mut storage::Index<K>, key: Id, delta: Change<K>) {
    if delta.old != delta.new
        && let Some(old) = delta.old
    {
        storage::index_remove(index, old, key)
    }
}
fn apply_new<K: cdk_rsx_ashroot::Key>(index: &mut storage::Index<K>, key: Id, delta: Change<K>) {
    if delta.old != delta.new
        && let Some(new) = delta.new
    {
        storage::index_insert(index, new, key)
    }
}
impl View<'_, Scope<'_>> {
    fn erase_table<S: Spec, R: Stored>(&self, key: Id) -> Result<()>
    where
        memory::current::Handles: Location<S, R>,
    {
        #[cfg(not(any(feature = "hylix", feature = "minima")))]
        {
            return self
                .bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    let entry = match state.rows.entry(key) {
                        std::collections::btree_map::Entry::Occupied(entry) => entry,
                        _ => return Err(Error::Corrupt),
                    };
                    let delta = S::prepare(
                        &state.indexes,
                        key,
                        Some(entry.get().base()),
                        None,
                        &mut |_, _| Ok(true),
                    )?;
                    S::apply(&mut state.indexes, key, delta);
                    drop(entry.remove());
                    Ok(())
                });
        }
        #[cfg(any(feature = "hylix", feature = "minima"))]
        {
            let delta = self
                .bench
                .handles
                .read(self.access, |state: &State<R, S::Indexes>| {
                    storage::with(&state.rows, key, &self.bench.resources, |old| {
                        S::prepare(
                            &state.indexes,
                            key,
                            Some(old.ok_or(Error::Corrupt)?.base()),
                            None,
                            &mut |_, _| Ok(true),
                        )
                    })
                })?;
            self.bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    S::apply(&mut state.indexes, key, delta);
                    storage::remove(&mut state.rows, key, &self.bench.resources)
                })
        }
    }
    fn leaf_table<S: Spec, R: Stored>(&self, key: Id, limits: Limits) -> Result<api::Outcome>
    where
        memory::current::Handles: Location<S, R>,
    {
        if limits.rows == 0 || limits.edges == 0 || limits.bytes == 0 {
            return Err(Error::Limit);
        }
        #[cfg(not(any(feature = "hylix", feature = "minima")))]
        {
            self.bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    let entry = match state.rows.entry(key) {
                        std::collections::btree_map::Entry::Occupied(entry) => entry,
                        _ => return Err(Error::MissingRow),
                    };
                    if limits.bytes < 2 * core::mem::size_of::<Identity>() {
                        return Err(Error::Limit);
                    }
                    let delta = S::prepare(
                        &state.indexes,
                        key,
                        Some(entry.get().base()),
                        None,
                        &mut |_, _| Ok(true),
                    )?;
                    S::apply(&mut state.indexes, key, delta);
                    drop(entry.remove());
                    Ok(())
                })?;
        }
        #[cfg(feature = "minima")]
        {
            if limits.bytes < 2 * core::mem::size_of::<Identity>() {
                return Err(if self.contains(S::ID, key)? {
                    Error::Limit
                } else {
                    Error::MissingRow
                });
            }
            self.bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    let State { rows, indexes } = state;
                    storage::remove_with(rows, key, &self.bench.resources, |old| {
                        let delta =
                            S::prepare(indexes, key, Some(old.base()), None, &mut |_, _| Ok(true))?;
                        S::apply(indexes, key, delta);
                        Ok(())
                    })
                })?;
        }
        #[cfg(feature = "hylix")]
        {
            if limits.bytes < 2 * core::mem::size_of::<Identity>() {
                return Err(if self.contains(S::ID, key)? {
                    Error::Limit
                } else {
                    Error::MissingRow
                });
            }
            let delta = self
                .bench
                .handles
                .read(self.access, |state: &State<R, S::Indexes>| {
                    storage::with(&state.rows, key, &self.bench.resources, |old| {
                        S::prepare(
                            &state.indexes,
                            key,
                            Some(old.ok_or(Error::MissingRow)?.base()),
                            None,
                            &mut |_, _| Ok(true),
                        )
                    })
                })?;
            self.bench
                .handles
                .write(self.access, |state: &mut State<R, S::Indexes>| {
                    S::apply(&mut state.indexes, key, delta);
                    storage::remove(&mut state.rows, key, &self.bench.resources)
                })?;
        }
        Ok(api::Outcome {
            deleted: 1,
            changed: 1,
            ..Default::default()
        })
    }
    fn clear_unreferenced<S: Spec, R: Stored>(&self, limits: Limits) -> Result<api::Outcome>
    where
        memory::current::Handles: Location<S, R>,
    {
        if limits.rows == 0 || limits.edges == 0 || limits.bytes == 0 {
            return Err(Error::Limit);
        }
        self.bench
            .handles
            .write(self.access, |state: &mut State<R, S::Indexes>| {
                let n = storage::len(&state.rows);
                let per_row = 2 * core::mem::size_of::<cdk_rsx_ashroot::RowId<Id>>();
                if n > limits.rows || n > limits.bytes / per_row {
                    return Err(Error::Limit);
                }
                // No incoming definition exists for this table, so the exact
                // planner has n unique known roots and zero dependent edges.
                if n > 0 {
                    storage::clear(&mut state.rows, &self.bench.resources)?;
                    S::clear(&mut state.indexes);
                }
                Ok(api::Outcome {
                    deleted: n as u64,
                    changed: n as u64,
                    ..Default::default()
                })
            })
    }
    fn roots_table<S: Spec, R: Stored>(&self, cap: usize) -> Result<Vec<Id>>
    where
        memory::current::Handles: Location<S, R>,
    {
        self.bench
            .handles
            .read(self.access, |state: &State<R, S::Indexes>| {
                if storage::len(&state.rows) > cap {
                    return Err(Error::Limit);
                }
                Ok(storage::keys(
                    &state.rows,
                    (core::ops::Bound::Unbounded, core::ops::Bound::Unbounded),
                    None,
                    cap,
                ))
            })
    }
    fn patches(&self, plan: &Plan, limits: Limits) -> Result<Vec<Patch>> {
        if plan.nulls.is_empty() {
            return Ok(Vec::new());
        }
        let count = plan.nulls.len();
        let extra = count
            .checked_mul(2 * core::mem::size_of::<LogicalChange>() + core::mem::size_of::<usize>())
            .ok_or(Error::Limit)?
            .checked_add(
                (count + plan.seen.len())
                    .checked_mul(core::mem::size_of::<Id>())
                    .ok_or(Error::Limit)?,
            )
            .ok_or(Error::Limit)?;
        let mut bytes = plan.bytes;
        charge(&mut bytes, extra, limits)?;
        let mut grouped: BTreeMap<Id, Vec<usize>> = BTreeMap::new();
        let mut affected: BTreeSet<Id> = plan
            .seen
            .iter()
            .filter(|row| row.0 == api::table::NULLABLE)
            .map(|row| row.1)
            .collect();
        for edit in &plan.nulls {
            if edit.row.0 != api::table::NULLABLE {
                return Err(Error::Corrupt);
            }
            grouped.entry(edit.row.1).or_default().push(edit.index);
            affected.insert(edit.row.1);
        }
        <memory::current::Handles as Location<tables::Nullable, Row>>::read(
            &self.bench.handles,
            self.access,
            |state| {
                let mut patches = Vec::new();
                let mut final_keys = BTreeMap::new();
                for (key, indices) in grouped {
                    let old = storage::with(&state.rows, key, &self.bench.resources, |row| {
                        row.copied().ok_or(Error::Corrupt)
                    })?;
                    let mut new = old;
                    for index in indices {
                        match index {
                            0 => {
                                new.has_owner = false;
                                new.owner = 0
                            }
                            1 => {
                                new.has_car = false;
                                new.car = 0
                            }
                            _ => return Err(Error::Corrupt),
                        }
                    }
                    model::validate(&new)?;
                    let delta = (
                        Change {
                            old: model::owner(&old),
                            new: model::owner(&new),
                        },
                        Change {
                            old: model::car(&old),
                            new: model::car(&new),
                        },
                        Change {
                            old: Some(model::owner_score(&old)),
                            new: Some(model::owner_score(&new)),
                        },
                    );
                    let unique = delta.2.new.unwrap();
                    if let Some(owner) = storage::conflict(&state.indexes.2, unique, Some(key))
                        && !affected.contains(&owner)
                    {
                        return Err(Error::Unique { index: 2 });
                    }
                    if let Some(previous) = final_keys.insert(unique, key)
                        && previous != key
                    {
                        return Err(Error::Unique { index: 2 });
                    }
                    patches.push(Patch {
                        key,
                        row: new,
                        delta,
                    });
                }
                Ok(patches)
            },
        )
    }
    fn commit_plan(&self, plan: Plan, limits: Limits) -> Result<api::Outcome> {
        let patches = self.patches(&plan, limits)?;
        for &(table, key) in &plan.rows {
            dispatch!(table, self, erase_table(key))
                .unwrap_or_else(|e| panic!("direct deletion commit failed: {e:?}"));
        }
        if !patches.is_empty() {
            <memory::current::Handles as Location<tables::Nullable, Row>>::write(
                &self.bench.handles,
                self.access,
                |state| {
                    for patch in &patches {
                        apply_old(&mut state.indexes.0, patch.key, patch.delta.0);
                        apply_old(&mut state.indexes.1, patch.key, patch.delta.1);
                        apply_old(&mut state.indexes.2, patch.key, patch.delta.2);
                    }
                    for patch in &patches {
                        apply_new(&mut state.indexes.0, patch.key, patch.delta.0);
                        apply_new(&mut state.indexes.1, patch.key, patch.delta.1);
                        apply_new(&mut state.indexes.2, patch.key, patch.delta.2);
                        storage::put(&mut state.rows, patch.key, patch.row, &self.bench.resources)?;
                    }
                    Ok(())
                },
            )
            .unwrap_or_else(|e| panic!("direct nullification commit failed: {e:?}"));
        }
        Ok(api::Outcome {
            deleted: plan.rows.len() as u64,
            nullified: patches.len() as u64,
            changed: (plan.rows.len() + patches.len()) as u64,
            ..Default::default()
        })
    }
}
pub(super) fn remove(view: &View<'_, Scope<'_>>, request: &api::Request) -> Result<api::Outcome> {
    if matches!(request.op, op::REMOVE | op::REMOVE_EFFECTS)
        && !matches!(
            request.table,
            api::table::PARENTS | api::table::CYCLE | api::table::MIG_REINDEX
        )
    {
        return dispatch!(
            request.table,
            view,
            leaf_table(Id(request.key), request.limits.get())
        );
    }
    if request.op == op::CLEAR_TABLE
        && !matches!(
            request.table,
            api::table::PARENTS | api::table::CYCLE | api::table::MIG_REINDEX
        )
    {
        return dispatch!(
            request.table,
            view,
            clear_unreferenced(request.limits.get())
        );
    }
    let limits = request.limits.get();
    let plan = match request.op {
        op::CLEAR_TABLE => {
            let cap = limits
                .rows
                .min(limits.bytes / core::mem::size_of::<cdk_rsx_ashroot::RowId<Id>>());
            let roots = dispatch!(request.table, view, roots_table(cap))?;
            view.plan(roots.into_iter().map(|key| (request.table, key)), limits)?
        }
        op::REMOVE_MANY => view.plan(
            request.keys.iter().map(|&key| (request.table, Id(key))),
            limits,
        )?,
        _ => view.plan(core::iter::once((request.table, Id(request.key))), limits)?,
    };
    view.commit_plan(plan, limits)
}
pub(super) fn inspect(_view: &View<'_, Scope<'_>>, request: &api::Request) -> Result<api::Outcome> {
    inspect_prepared(request, &crate::graph_input::GraphInput::new(request))
}
pub(super) fn inspect_prepared(
    request: &api::Request,
    graph: &crate::graph_input::GraphInput,
) -> Result<api::Outcome> {
    let plan = plan(
        request.keys.iter().map(|&key| (0, Id(key))),
        request.limits.get(),
        |(_, id)| Ok(graph.exists(id)),
        |(_, id), visit| {
            for &(child, index) in graph.incoming(id) {
                visit(
                    index,
                    (0, child),
                    if index == 0 {
                        graph.rule
                    } else {
                        DeleteRule::Cascade
                    },
                )?;
            }
            Ok(())
        },
    )?;
    let mut out = api::Outcome {
        visited: plan.rows.len() as u64,
        returned: plan.rows.len() as u64,
        deleted: plan.rows.len() as u64,
        nullified: plan.nulls.len() as u64,
        ..Default::default()
    };
    out.mix(plan.rows.len() as u64);
    out.mix((plan.rows.is_empty() && plan.nulls.is_empty()) as u64);
    out.mix(plan.bytes as u64);
    for row in &plan.rows {
        out.mix(row.0 as u64);
        out.mix(row.1.0)
    }
    for edit in &plan.nulls {
        out.mix(edit.row.0 as u64);
        out.mix(edit.row.1.0);
        out.mix(edit.index as u64)
    }
    Ok(out)
}
