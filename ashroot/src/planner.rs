//! Bounded preparation of deletion and nullable-reference changes.
//! Plans contain intent data only; the same database gate must cover commit.
use crate::{DeleteRule, Error, Limits, Result, RowId};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dependent<K> {
    pub row: RowId<K>,
    pub index: usize,
    pub rule: DeleteRule,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Nullify<K> {
    pub row: RowId<K>,
    pub index: usize,
}

pub trait Graph<K: Copy + Ord> {
    fn exists(&self, row: RowId<K>) -> Result<bool>;
    fn incoming(&self, row: RowId<K>, visit: impl FnMut(Dependent<K>) -> Result<()>) -> Result<()>;
}
#[derive(Debug)]
pub struct Plan<K> {
    rows: Vec<RowId<K>>,
    nullifies: Vec<Nullify<K>>,
    bytes: usize,
}
impl<K> Plan<K> {
    pub fn logical_bytes(&self) -> usize {
        self.bytes
    }
    pub fn rows(&self) -> &[RowId<K>] {
        &self.rows
    }
    pub fn nullifies(&self) -> &[Nullify<K>] {
        &self.nullifies
    }
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.nullifies.is_empty()
    }
}

/// Restrict is immediate. Cyclic cascades terminate through identity deduplication.
/// Row limits count distinct affected rows and examined roots; edges count every
/// examined reverse entry. Byte limits count logical planning records, including
/// nullable edits, rather than allocator slack or application preview allocation.
pub fn plan<K: Copy + Ord>(
    graph: &impl Graph<K>,
    roots: impl IntoIterator<Item = RowId<K>>,
    limits: Limits,
) -> Result<Plan<K>> {
    if limits.rows == 0 || limits.edges == 0 || limits.bytes == 0 {
        return Err(Error::Limit);
    }
    let mut rows = Vec::new();
    let mut visited = BTreeSet::new();
    let mut null_rows = BTreeSet::new();
    let mut nullifies = BTreeSet::new();
    let mut affected = 0usize;
    let mut bytes = 0usize;
    let mut root_count = 0usize;
    for root in roots {
        root_count = root_count.checked_add(1).ok_or(Error::Limit)?;
        if root_count > limits.rows {
            return Err(Error::Limit);
        }
        if visited.contains(&root) {
            continue;
        }
        if !graph.exists(root)? {
            return Err(Error::MissingRow);
        }
        admit(
            root,
            &mut rows,
            &mut visited,
            &null_rows,
            &mut affected,
            &mut bytes,
            limits,
        )?;
    }
    expand(
        graph,
        &mut rows,
        &mut visited,
        &mut null_rows,
        &mut nullifies,
        &mut affected,
        &mut bytes,
        limits,
    )?;
    let nullifies = nullifies
        .into_iter()
        .filter(|edit| !visited.contains(&edit.row))
        .collect();
    Ok(Plan {
        rows,
        nullifies,
        bytes,
    })
}

// Expansion depends on the admitted graph, not the caller's root iterator.
// Share this walk across table/iterator specializations without staging roots.
#[inline(never)]
fn expand<K: Copy + Ord>(
    graph: &impl Graph<K>,
    rows: &mut Vec<RowId<K>>,
    visited: &mut BTreeSet<RowId<K>>,
    null_rows: &mut BTreeSet<RowId<K>>,
    nullifies: &mut BTreeSet<Nullify<K>>,
    affected: &mut usize,
    bytes: &mut usize,
    limits: Limits,
) -> Result<()> {
    let mut cursor = 0;
    let mut edges = 0usize;
    while cursor < rows.len() {
        let row = rows[cursor];
        cursor += 1;
        let mut refusal = None;
        let result = graph.incoming(row, |dependent| {
            if let Some(error) = refusal {
                return Err(error);
            }
            let result = (|| {
                edges = edges.checked_add(1).ok_or(Error::Limit)?;
                if edges > limits.edges {
                    return Err(Error::Limit);
                }
                let deleted = visited.contains(&dependent.row);
                if !deleted
                    && !null_rows.contains(&dependent.row)
                    && !graph.exists(dependent.row)?
                {
                    return Err(Error::Corrupt);
                }
                match dependent.rule {
                    DeleteRule::Restrict => Err(Error::Restricted {
                        table: dependent.row.table,
                    }),
                    DeleteRule::Cascade if deleted => Ok(()),
                    DeleteRule::Cascade => admit(
                        dependent.row,
                        rows,
                        visited,
                        null_rows,
                        affected,
                        bytes,
                        limits,
                    ),
                    DeleteRule::SetNull if deleted => Ok(()),
                    DeleteRule::SetNull => {
                        let edit = Nullify {
                            row: dependent.row,
                            index: dependent.index,
                        };
                        if nullifies.contains(&edit) {
                            return Ok(());
                        }
                        let new_row = !null_rows.contains(&dependent.row);
                        if new_row && affected.checked_add(1).ok_or(Error::Limit)? > limits.rows {
                            return Err(Error::Limit);
                        }
                        let extra = core::mem::size_of::<Nullify<K>>()
                            .checked_mul(2)
                            .ok_or(Error::Limit)?
                            .checked_add(if new_row {
                                core::mem::size_of::<RowId<K>>()
                            } else {
                                0
                            })
                            .ok_or(Error::Limit)?;
                        charge(bytes, extra, limits)?;
                        if new_row {
                            null_rows.insert(dependent.row);
                            *affected += 1;
                        }
                        nullifies.insert(edit);
                        Ok(())
                    }
                }
            })();
            if let Err(error) = result {
                refusal = Some(error);
            }
            result
        });
        if let Some(error) = refusal {
            return Err(error);
        }
        result?;
    }
    Ok(())
}
fn charge(bytes: &mut usize, extra: usize, limits: Limits) -> Result<()> {
    let next = bytes.checked_add(extra).ok_or(Error::Limit)?;
    if next > limits.bytes {
        return Err(Error::Limit);
    }
    *bytes = next;
    Ok(())
}
fn admit<K: Copy + Ord>(
    row: RowId<K>,
    rows: &mut Vec<RowId<K>>,
    visited: &mut BTreeSet<RowId<K>>,
    null_rows: &BTreeSet<RowId<K>>,
    affected: &mut usize,
    bytes: &mut usize,
    limits: Limits,
) -> Result<()> {
    let new_row = !null_rows.contains(&row);
    if new_row && affected.checked_add(1).ok_or(Error::Limit)? > limits.rows {
        return Err(Error::Limit);
    }
    charge(
        bytes,
        core::mem::size_of::<RowId<K>>()
            .checked_mul(2)
            .ok_or(Error::Limit)?,
        limits,
    )?;
    rows.try_reserve(1).map_err(|_| Error::Resource)?;
    visited.insert(row);
    rows.push(row);
    if new_row {
        *affected += 1;
    }
    Ok(())
}
