//! Private fixture state and operations over genuine Minima graph owners.
pub mod memory;
mod traffic;
use crate::{api, root::Provider};
use cdk_rsx_collections::nyxus::Box;
use cdk_rsx_collections_minima::{
    NodeBuffer, Root,
    graph::{
        Direction, EdgeKey, GraphEdge, GraphMut, GraphRead,
        algorithms::{
            BfsBudget, BfsCursor, BfsLimits, CommonNeighbor, IntersectionBudget,
            IntersectionCursor, IntersectionStatus, Reachability,
        },
        csr::{FrozenGraph, FrozenGraphBuildConfig},
        delta::DeltaGraph,
        pages::PagedGraph,
        pma::PackedGraph,
    },
};
use cdk_rsx_store::{Access, Error, ModuleRef, Result, Scope};
use memory::current as Mem;
use std::cell::{RefCell, RefMut};
use traffic::MeasuredStorage;

pub(crate) struct ScratchPool(RefCell<std::boxed::Box<NodeBuffer>>);
impl ScratchPool {
    pub(crate) fn new_in(_: std::alloc::Global) -> Self {
        Self(RefCell::new(std::boxed::Box::new(NodeBuffer::new())))
    }
    fn borrow(&self) -> RefMut<'_, NodeBuffer> {
        RefMut::map(
            self.0.try_borrow_mut().expect("nested graph scratch"),
            |buffer| &mut **buffer,
        )
    }
}
pub(crate) const LAB_POLICY: [u8; 32] = if cfg!(feature = "reject-contract") {
    [0xff; 32]
} else {
    cdk_rsx_engine_minima::contract(
        "MinimaGraphLab/v1",
        &[
            include_str!("mod.rs"),
            include_str!("memory/v1.rs"),
            include_str!("traffic.rs"),
        ],
        &[],
    )
};
fn instructions() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
fn measurement(start: u64, storage: &MeasuredStorage<'_>) -> api::Measurement {
    let t = storage.traffic();
    api::Measurement {
        body_instructions: instructions() - start,
        reads: t.reads,
        writes: t.writes,
        read_bytes: t.read_bytes,
        write_bytes: t.write_bytes,
    }
}
fn graph(data: &Mem::Data) -> Result<&dyn GraphRead> {
    Ok(match data.kind {
        0 => data.frozen.as_deref().ok_or(Error::NotInstalled)? as &dyn GraphRead,
        1 => data.packed.as_deref().ok_or(Error::NotInstalled)? as &dyn GraphRead,
        2 => data.paged.as_deref().ok_or(Error::NotInstalled)? as &dyn GraphRead,
        3 => data.delta.as_deref().ok_or(Error::NotInstalled)? as &dyn GraphRead,
        _ => return Err(Error::NotInstalled),
    })
}
fn mutable(data: &mut Mem::Data) -> Result<&mut dyn GraphMut> {
    Ok(match data.kind {
        1 => data.packed.as_deref_mut().ok_or(Error::NotInstalled)? as &mut dyn GraphMut,
        2 => data.paged.as_deref_mut().ok_or(Error::NotInstalled)? as &mut dyn GraphMut,
        3 => data.delta.as_deref_mut().ok_or(Error::NotInstalled)? as &mut dyn GraphMut,
        _ => return Err(Error::Arena),
    })
}
fn clear(data: &mut Mem::Data) {
    data.bfs = None;
    data.frozen = None;
    data.packed = None;
    data.paged = None;
    data.delta = None;
    data.kind = 255;
}
fn direction(incoming: bool) -> Direction {
    if incoming {
        Direction::Incoming
    } else {
        Direction::Outgoing
    }
}
fn key(key: api::Key) -> EdgeKey {
    EdgeKey {
        relation: key.relation,
        target: key.target,
    }
}
fn edge(edge: api::EdgeInput) -> GraphEdge {
    GraphEdge {
        target: edge.target,
        relation: edge.relation,
        weight: edge.weight,
    }
}
fn snapshot(data: &Mem::Data) -> api::State {
    let selected = graph(data).ok();
    api::State {
        collection_policy: match data.kind {
            0 => FrozenGraph::CONTRACT,
            1 => PackedGraph::CONTRACT,
            2 => PagedGraph::CONTRACT,
            3 => DeltaGraph::CONTRACT,
            _ => [0; 32],
        },
        kind: data.kind,
        vertices: selected.map_or(0, |g| g.vertex_count()),
        edges: selected.map_or(0, |g| g.edge_count()),
        revision: selected.map_or(0, |g| g.revision()),
        blocks: selected.map_or(0, |g| g.block_count() as u64),
        root_blocks: data.root.allocated_blocks() as u64,
        reverse: selected.is_some_and(|g| g.has_reverse()),
        bfs_pending: data.bfs.is_some(),
    }
}

#[cfg(test)]
mod policy_tests {
    use super::*;

    #[test]
    fn status_identifies_each_selected_layout_and_empty_state() {
        let arena =
            cdk_rsx_engine_minima::Arena::format(cdk_rsx_platform::VecMemory::new()).unwrap();
        let mut data = Mem::Data {
            root: arena.root(),
            frozen: None,
            packed: None,
            paged: None,
            delta: None,
            bfs: None,
            kind: 255,
        };
        assert_eq!(snapshot(&data).collection_policy, [0; 32]);
        for (kind, expected) in [
            (0, FrozenGraph::CONTRACT),
            (1, PackedGraph::CONTRACT),
            (2, PagedGraph::CONTRACT),
            (3, DeltaGraph::CONTRACT),
        ] {
            data.kind = kind;
            assert_eq!(snapshot(&data).collection_policy, expected);
        }
    }
}

#[cdk_rsx::service(memory=Mem,view=View)]
pub(crate) struct Lab {
    provider: Provider,
    scratch: ScratchPool,
}
pub(crate) fn descriptor<A: Access>(scope: &A, reference: ModuleRef<Mem::Memory>) -> Result<Root> {
    Ok(reference.read(scope, &Mem::KEY)?.root.clone())
}
impl<A: Access> View<'_, A> {
    pub(crate) fn status(&self) -> Result<api::State> {
        let data = self.memory.read()?;
        Ok(snapshot(&data))
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn reset(
        &self,
        kind: u8,
        vertices: u64,
        reverse: bool,
        trap: bool,
    ) -> Result<api::State> {
        if !(1..=3).contains(&kind) || vertices > 65536 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut d = self.memory.write()?;
        clear(&mut d);
        match kind {
            1 => {
                d.packed = Some(Box::new(
                    PackedGraph::new(&mut *provider, vertices, reverse)
                        .map_err(|_| Error::Arena)?,
                ))
            }
            2 => {
                d.paged = Some(Box::new(
                    PagedGraph::new(&mut *provider, vertices, reverse).map_err(|_| Error::Arena)?,
                ))
            }
            3 => {
                d.delta = Some(Box::new(
                    DeltaGraph::new(&mut *provider, vertices, reverse).map_err(|_| Error::Arena)?,
                ))
            }
            _ => unreachable!(),
        };
        d.kind = kind;
        if trap {
            panic!("graph reset rollback probe");
        }
        Ok(snapshot(&d))
    }
    pub(crate) fn freeze(
        &self,
        vertices: u64,
        reverse: bool,
        edges: Vec<api::EdgeInput>,
        trap: bool,
    ) -> Result<api::State> {
        if vertices > 65536
            || edges.len() > 65536
            || edges
                .iter()
                .any(|e| e.source >= vertices || e.target >= vertices)
        {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let mut d = self.memory.write()?;
        let built = FrozenGraph::build(
            &mut *provider,
            vertices,
            reverse,
            edges.into_iter().map(|e| (e.source, edge(e))).collect(),
            FrozenGraphBuildConfig {
                max_vertices: 65536,
                max_edges: 65536,
            },
            &mut workspace,
        )
        .map_err(|_| Error::Arena)?;
        clear(&mut d);
        d.frozen = Some(Box::new(built));
        d.kind = 0;
        if trap {
            panic!("graph freeze rollback probe");
        }
        Ok(snapshot(&d))
    }
    pub(crate) fn mutate(&self, changes: Vec<api::EdgeChange>, trap: bool) -> Result<api::Changed> {
        if changes.len() > 128 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let mut d = self.memory.write()?;
        let selected = mutable(&mut d)?;
        if changes.iter().any(|c| {
            c.edge.source >= selected.vertex_count() || c.edge.target >= selected.vertex_count()
        }) {
            return Err(Error::Arena);
        }
        let mut storage = MeasuredStorage::new(&mut *provider);
        let start = instructions();
        let mut previous = Vec::with_capacity(changes.len());
        for change in changes {
            previous.push(
                if change.remove {
                    selected.remove(
                        &mut storage,
                        change.edge.source,
                        edge(change.edge).key(),
                        &mut workspace,
                    )
                } else {
                    selected.upsert(
                        &mut storage,
                        change.edge.source,
                        edge(change.edge),
                        &mut workspace,
                    )
                }
                .map_err(|_| Error::Arena)?,
            );
        }
        if trap {
            panic!("graph mutation rollback probe");
        }
        Ok(api::Changed {
            previous,
            revision: selected.revision(),
            measurement: measurement(start, &storage),
        })
    }
    pub(crate) fn grow(&self, vertices: u64, trap: bool) -> Result<api::State> {
        if vertices > 65536 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let mut d = self.memory.write()?;
        mutable(&mut d)?
            .grow_vertices(&mut *provider, vertices, &mut workspace)
            .map_err(|_| Error::Arena)?;
        if trap {
            panic!("graph growth rollback probe");
        }
        Ok(snapshot(&d))
    }
    pub(crate) fn lookup(&self, edges: Vec<api::EdgeInput>) -> Result<api::Lookups> {
        if edges.len() > 128 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let d = self.memory.read()?;
        let selected = graph(&d)?;
        let storage = MeasuredStorage::new(&mut *provider);
        let start = instructions();
        let values = edges
            .into_iter()
            .map(|e| {
                selected
                    .edge(&storage, e.source, edge(e).key(), &mut workspace)
                    .map_err(|_| Error::Arena)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(api::Lookups {
            values,
            revision: selected.revision(),
            measurement: measurement(start, &storage),
        })
    }
    pub(crate) fn neighbors(
        &self,
        vertex: u64,
        incoming: bool,
        relation: Option<u32>,
        after: Option<api::Key>,
        limit: u16,
    ) -> Result<api::Neighbors> {
        if limit > 1024 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let d = self.memory.read()?;
        let selected = graph(&d)?;
        let storage = MeasuredStorage::new(&mut *provider);
        let start = instructions();
        let mut output = vec![GraphEdge::default(); limit as usize];
        let page = selected
            .neighbors_into(
                &storage,
                vertex,
                direction(incoming),
                relation,
                after.map(key),
                &mut output,
                &mut workspace,
            )
            .map_err(|_| Error::Arena)?;
        let edges = output[..page.written]
            .iter()
            .map(|e| api::Edge {
                target: e.target,
                relation: e.relation,
                weight: e.weight,
            })
            .collect();
        Ok(api::Neighbors {
            edges,
            has_more: page.has_more,
            revision: selected.revision(),
            measurement: measurement(start, &storage),
        })
    }
    pub(crate) fn scan(
        &self,
        vertices: Vec<u64>,
        incoming: bool,
        relation: Option<u32>,
        max_edges: u32,
    ) -> Result<api::Scans> {
        if vertices.len() > 64 || max_edges > 65536 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let d = self.memory.read()?;
        let selected = graph(&d)?;
        let storage = MeasuredStorage::new(&mut *provider);
        let start = instructions();
        let mut output = [GraphEdge::default(); 256];
        let mut edges = 0;
        let mut pages = 0;
        let mut checksum = 0x6a09_e667_f3bc_c909u64;
        for vertex in vertices {
            let mut after = None;
            loop {
                let page = selected
                    .neighbors_into(
                        &storage,
                        vertex,
                        direction(incoming),
                        relation,
                        after,
                        &mut output,
                        &mut workspace,
                    )
                    .map_err(|_| Error::Arena)?;
                pages += 1;
                for e in &output[..page.written] {
                    edges += 1;
                    if edges > max_edges {
                        return Err(Error::Arena);
                    }
                    for value in [vertex, u64::from(e.relation), e.target, u64::from(e.weight)] {
                        checksum =
                            checksum.rotate_left(7) ^ (value.wrapping_add(0x9e37_79b9_7f4a_7c15));
                    }
                }
                if !page.has_more {
                    break;
                }
                if page.written == 0 {
                    return Err(Error::Arena);
                }
                after = Some(output[page.written - 1].key());
            }
        }
        Ok(api::Scans {
            checksum,
            edges,
            pages,
            revision: selected.revision(),
            measurement: measurement(start, &storage),
        })
    }
    pub(crate) fn bfs_start(
        &self,
        source: u64,
        target: u64,
        incoming: bool,
        relation: Option<u32>,
        capacity: u32,
    ) -> Result<()> {
        if capacity > 65536 {
            return Err(Error::Arena);
        }
        let mut d = self.memory.write()?;
        let selected = graph(&d)?;
        let cursor = BfsCursor::new(
            selected,
            source,
            target,
            direction(incoming),
            relation,
            BfsLimits {
                max_visited: capacity as usize,
                max_frontier: capacity as usize,
            },
        )
        .map_err(|_| Error::Arena)?;
        d.bfs = Some(Box::new(cursor));
        Ok(())
    }
    pub(crate) fn bfs_step(&self, work: u32, batches: u32, edges: u32) -> Result<api::Traversal> {
        if work > 65536 || batches > 256 || edges > 65536 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let mut d = self.memory.write()?;
        let mut cursor = d.bfs.take().ok_or(Error::NotInstalled)?;
        let storage = MeasuredStorage::new(&mut *provider);
        let start = instructions();
        let progress = cursor
            .resume(
                graph(&d)?,
                &storage,
                BfsBudget {
                    max_work: work as usize,
                    max_batches: batches as usize,
                    max_edges: edges as usize,
                },
                &mut workspace,
            )
            .map_err(|_| Error::Arena)?;
        let (status, distance) = match progress.status {
            Reachability::Reachable { distance } => (1, Some(distance)),
            Reachability::Unreachable => (2, None),
            Reachability::Inconclusive(_) => (0, None),
        };
        let result = api::Traversal {
            status,
            distance,
            work: progress.work as u32,
            batches: progress.batches as u32,
            edges_loaded: progress.edges_loaded as u32,
            edges_examined: progress.edges_examined as u32,
            visited: progress.visited as u32,
            frontier: progress.frontier as u32,
            measurement: measurement(start, &storage),
        };
        d.bfs = Some(cursor);
        Ok(result)
    }
    pub(crate) fn intersection(
        &self,
        left: u64,
        right: u64,
        incoming: bool,
        relation: Option<u32>,
        work: u32,
    ) -> Result<api::Intersection> {
        if work > 65536 {
            return Err(Error::Arena);
        }
        let mut provider = self.service.provider.borrow_mut();
        let mut buffer = self.service.scratch.borrow();
        let mut workspace = buffer.workspace();
        let d = self.memory.read()?;
        let selected = graph(&d)?;
        let storage = MeasuredStorage::new(&mut *provider);
        let start = instructions();
        let mut cursor =
            IntersectionCursor::new(selected, left, right, direction(incoming), relation)
                .map_err(|_| Error::Arena)?;
        let mut output = [CommonNeighbor {
            key: EdgeKey {
                relation: 0,
                target: 0,
            },
            left_weight: 0,
            right_weight: 0,
        }; 128];
        let progress = cursor
            .resume(
                selected,
                &storage,
                IntersectionBudget {
                    max_work: work as usize,
                    max_batches: 64,
                    max_edges: 16384,
                    max_results: 128,
                },
                &mut output,
                &mut workspace,
            )
            .map_err(|_| Error::Arena)?;
        let entries = output[..progress.written]
            .iter()
            .map(|entry| api::Common {
                target: entry.key.target,
                relation: entry.key.relation,
                left_weight: entry.left_weight,
                right_weight: entry.right_weight,
            })
            .collect();
        Ok(api::Intersection {
            entries,
            complete: matches!(progress.status, IntersectionStatus::Complete),
            work: progress.work as u32,
            batches: progress.batches as u32,
            edges_loaded: progress.edges_loaded as u32,
            measurement: measurement(start, &storage),
        })
    }
}
