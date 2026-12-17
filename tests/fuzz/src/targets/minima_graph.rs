//! Minima's mutable and frozen exact graphs against ordered maps.
//!
//! Header: kind%3 (packed, paged, delta) with bit7 enabling reverse, vertices%64+1.
//! Fixed operations (op,a,b,c,d), op modulo9: 0 upsert; 1 fan out c edges from one
//! vertex; 2 remove; 3 remove c edges of one vertex; 4 grow or refuse a shrink; 5 page
//! through filters and anchors in both directions, including empty output; 6 lookups
//! and domain refusals; 7 resumable BFS or intersection under growing budgets, and a
//! stale-cursor refusal; 8 delta compaction, frozen snapshot or packed bulk build.
//! For an intersection (7, d bit1), bit7 saves the cursor after one match.
//! Reopen the native provider, execute the next operation, then require the exact
//! remaining pairs or a stale refusal using fresh workspace.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections_minima::{
    Arena, NodeBuffer, Workspace,
    graph::{
        DeltaGraph, Direction, EdgeKey, FrozenGraph, FrozenGraphBuildConfig, GraphEdge, GraphMut, GraphRead,
        PackedGraph, PagedGraph,
        algorithms::{
            BfsBudget, BfsCursor, BfsLimits, BfsStop, CommonNeighbor, CursorError, IntersectionBudget,
            IntersectionCursor, IntersectionStatus, Reachability,
        },
    },
};
use cdk_rsx_platform::memory::VecMemory;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Rows = BTreeMap<(u64, u32, u64), u32>;
const MAX_VERTICES: u64 = 1024;

trait Extra: GraphMut {
    fn compact(
        &mut self,
        _: &mut Arena<VecMemory>,
        _: u64,
        _: Direction,
        _: u8,
        _: &mut Workspace<'_>,
    ) -> bool {
        false
    }
    fn probe_stale(&mut self, _: &mut Arena<VecMemory>, _: u64, _: Direction, _: &mut Workspace<'_>) {}
}
impl Extra for PackedGraph {}
impl Extra for PagedGraph {}
impl Extra for DeltaGraph {
    fn compact(
        &mut self,
        arena: &mut Arena<VecMemory>,
        v: u64,
        d: Direction,
        budget: u8,
        w: &mut Workspace<'_>,
    ) -> bool {
        let revision = self.revision();
        let mut cursor = self.begin_compaction(v, d).unwrap();
        // A zero budget examines nothing.
        assert_eq!(self.compact_step(&mut *arena, &mut cursor, 0, w).unwrap().examined, 0);
        let mut consolidated = false;
        // Distinct nonempty segments are bounded by the degree of this row.
        for _ in 0..=self.edge_count() {
            let p = self.compact_step(&mut *arena, &mut cursor, 1 + budget as usize % 8, w).unwrap();
            consolidated |= p.consolidated != 0;
            assert_eq!(self.revision(), revision);
            if p.done {
                return consolidated;
            }
            assert!(p.examined > 0, "compaction made no progress");
        }
        panic!("compaction overran edge count");
    }
    fn probe_stale(&mut self, arena: &mut Arena<VecMemory>, v: u64, d: Direction, w: &mut Workspace<'_>) {
        // Any mutation stales a saved cursor, even after a net logical no-op.
        let probe = GraphEdge { target: 0, relation: u32::MAX, weight: 7 };
        let mut stale = self.begin_compaction(v, d).unwrap();
        self.upsert(&mut *arena, 0, probe, w).unwrap();
        assert!(self.compact_step(&mut *arena, &mut stale, 1, w).is_err(), "stale compaction");
        self.remove(&mut *arena, 0, probe.key(), w).unwrap();
    }
}
const MARKER: CommonNeighbor = CommonNeighbor {
    key: EdgeKey { relation: u32::MAX, target: u64::MAX },
    left_weight: u32::MAX,
    right_weight: u32::MAX,
};

struct Paused {
    cursor: IntersectionCursor,
    expected: Vec<CommonNeighbor>,
}

impl Paused {
    fn after_first<G: GraphRead>(
        mut cursor: IntersectionCursor,
        graph: &G,
        arena: &Arena<VecMemory>,
        expected: Vec<CommonNeighbor>,
        w: &mut Workspace<'_>,
    ) -> Self {
        assert!(expected.len() > 1);
        let mut output = [MARKER];
        // Force a refill after reopening even for short rows. Each call that
        // misses the first match must load fresh edges.
        let budget = IntersectionBudget { max_edges: 4, ..Self::budget() };
        for _ in 0..=Self::budget().max_edges {
            let first = cursor.resume(graph, arena, budget, &mut output, w).unwrap();
            assert_ne!(first.status, IntersectionStatus::Complete);
            if first.written == 1 {
                assert_eq!(output[0], expected[0]);
                return Self { cursor, expected };
            }
            assert!(first.edges_loaded > 0);
        }
        panic!("no first intersection match");
    }
    fn budget() -> IntersectionBudget {
        // Each stream has at most three relations per target in this model.
        let edges = 6 * MAX_VERTICES as usize;
        IntersectionBudget { max_work: 2 * edges, max_batches: edges, max_edges: edges, max_results: 17 }
    }
    fn finish<G: GraphRead>(mut self, graph: &G, arena: &Arena<VecMemory>, stale: bool) {
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let mut output = [MARKER; 17];
        let mut remaining = &self.expected[1..];
        loop {
            let result = self.cursor.resume(graph, arena, Self::budget(), &mut output, &mut w);
            if stale {
                assert_eq!(result, Err(CursorError::Stale));
                assert_eq!(output, [MARKER; 17]);
                return;
            }
            let page = result.unwrap();
            assert_eq!(output[..page.written], remaining[..page.written]);
            remaining = &remaining[page.written..];
            if page.status == IntersectionStatus::Complete {
                assert!(remaining.is_empty());
                return;
            }
            assert!(page.written > 0, "paused intersection made no progress");
        }
    }
}

#[derive(Default)]
struct Coverage {
    no_op: bool,
    compacted: bool,
    changed: bool,
    deleted: bool,
    grew: bool,
    replaced: bool,
}
fn row(rows: &Rows, v: u64, rel: Option<u32>) -> Vec<GraphEdge> {
    rows.range((v, 0, 0)..=(v, u32::MAX, u64::MAX))
        .map(|((_, relation, target), weight)| GraphEdge {
            target: *target,
            relation: *relation,
            weight: *weight,
        })
        .filter(|e| rel.is_none_or(|r| r == e.relation))
        .collect()
}
#[allow(clippy::too_many_arguments)]
fn pages<G: GraphRead>(
    graph: &G,
    arena: &Arena<VecMemory>,
    rows: &Rows,
    v: u64,
    d: Direction,
    rel: Option<u32>,
    after: Option<EdgeKey>,
    width: usize,
    w: &mut Workspace<'_>,
) {
    let want: Vec<GraphEdge> =
        row(rows, v, rel).into_iter().filter(|e| after.is_none_or(|a| e.key() > a)).collect();
    let mut none = [];
    let empty = graph.neighbors_into(arena, v, d, rel, after, &mut none, w).unwrap();
    assert_eq!((empty.written, empty.has_more), (0, !want.is_empty()), "empty output page");
    let mut output = vec![GraphEdge::default(); width.max(1)];
    let (mut anchor, mut got) = (after, Vec::new());
    loop {
        // Stale workspace bytes must never appear in a result.
        w.bytes_mut().fill(0xa5);
        let page = graph.neighbors_into(arena, v, d, rel, anchor, &mut output, w).unwrap();
        assert!(got.len() + page.written <= want.len(), "page repeated or overran row");
        got.extend_from_slice(&output[..page.written]);
        if !page.has_more {
            break;
        }
        assert!(page.written > 0, "has_more without progress");
        anchor = Some(output[page.written - 1].key());
    }
    assert_eq!(got, want, "pages of {v} {rel:?} {after:?}");
}
fn check_all<G: GraphRead>(graph: &G, arena: &Arena<VecMemory>, out: &Rows, inc: &Rows, w: &mut Workspace<'_>) {
    assert_eq!(graph.edge_count(), out.len() as u64);
    // Include rows above the initial domain, even after their last edge was removed.
    for v in 0..graph.vertex_count() {
        pages(graph, arena, out, v, Direction::Outgoing, None, None, 31, w);
        if graph.has_reverse() {
            pages(graph, arena, inc, v, Direction::Incoming, None, None, 31, w);
        }
    }
}
fn shortest(rows: &Rows, from: u64, to: u64, rel: Option<u32>) -> Option<u64> {
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([(from, 0)]);
    while let Some((v, distance)) = queue.pop_front() {
        if v == to {
            return Some(distance);
        }
        for edge in row(rows, v, rel) {
            if seen.insert(edge.target) {
                queue.push_back((edge.target, distance + 1));
            }
        }
    }
    None
}
#[allow(clippy::too_many_arguments)]
fn put<G: GraphMut>(
    graph: &mut G,
    arena: &mut Arena<VecMemory>,
    w: &mut Workspace<'_>,
    out: &mut Rows,
    inc: &mut Rows,
    source: u64,
    edge: GraphEdge,
) {
    let revision = graph.revision();
    let old = graph.upsert(&mut *arena, source, edge, w).unwrap();
    inc.insert((edge.target, edge.relation, source), edge.weight);
    assert_eq!(old, out.insert((source, edge.relation, edge.target), edge.weight), "upsert previous");
    assert_eq!(graph.revision(), revision + u64::from(old != Some(edge.weight)));
}
fn drive<G: Extra>(
    mut graph: G,
    input: &mut Input<'_>,
    mut provider: Arena<VecMemory>,
    w: &mut Workspace<'_>,
) -> Coverage {
    let (mut out, mut inc) = (Rows::new(), Rows::new());
    let reverse = graph.has_reverse();
    let mut revision = graph.revision();
    let mut saved: Option<Paused> = None;
    let mut coverage = Coverage::default();
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let paused = saved.take();
        if paused.is_some() {
            // Native reopen with retained graph and root. This is not an IC upgrade.
            let root = provider.root();
            provider = Arena::open(provider.into_memory().unwrap(), root).unwrap();
        }
        let arena = &mut provider;
        let (a, b, c, d) = (input.byte(), input.byte(), input.byte(), input.byte());
        let vertices = graph.vertex_count();
        let source = a as u64 % vertices;
        let edge = GraphEdge { target: b as u64 % vertices, relation: c as u32 % 3, weight: d as u32 };
        match op % 9 {
            0 => put(&mut graph, arena, w, &mut out, &mut inc, source, edge),
            1 => {
                for i in 0..c as u64 {
                    let e = GraphEdge {
                        target: (b as u64 + i * (1 + d as u64 % 5)) % vertices,
                        relation: (i % 3) as u32,
                        weight: i as u32 ^ d as u32,
                    };
                    put(&mut graph, arena, w, &mut out, &mut inc, source, e);
                }
            }
            2 => {
                let old = graph.remove(&mut *arena, source, edge.key(), w).unwrap();
                inc.remove(&(edge.target, edge.relation, source));
                assert_eq!(old, out.remove(&(source, edge.relation, edge.target)), "remove previous");
                assert_eq!(graph.revision(), revision + u64::from(old.is_some()));
            }
            3 => {
                for e in row(&out, source, None).into_iter().take(c as usize) {
                    let before = graph.revision();
                    assert_eq!(graph.remove(&mut *arena, source, e.key(), w).unwrap(), Some(e.weight));
                    assert_eq!(graph.revision(), before + 1);
                    out.remove(&(source, e.relation, e.target));
                    inc.remove(&(e.target, e.relation, source));
                }
            }
            4 => {
                let next = (vertices + a as u64 % 64).min(MAX_VERTICES);
                graph.grow_vertices(&mut *arena, next, w).unwrap();
                assert_eq!(graph.vertex_count(), next);
                if next > 1 {
                    assert!(graph.grow_vertices(&mut *arena, next - 1, w).is_err(), "shrink admitted");
                }
                assert_eq!(graph.revision(), revision + u64::from(next != vertices));
            }
            5 => {
                let rel = (c & 3 != 3).then_some(c as u32 & 3);
                let after = (d & 1 != 0)
                    .then_some(EdgeKey { relation: d as u32 % 3, target: b as u64 % (vertices + 1) });
                let width = 1 + d as usize / 4;
                pages(&graph, arena, &out, source, Direction::Outgoing, rel, after, width, w);
                if reverse {
                    pages(&graph, arena, &inc, source, Direction::Incoming, rel, after, width, w);
                } else {
                    let mut buffer = [GraphEdge::default(); 2];
                    assert!(
                        graph
                            .neighbors_into(&*arena, source, Direction::Incoming, rel, after, &mut buffer, w)
                            .is_err(),
                        "reverse disabled"
                    );
                }
            }
            6 => {
                let key = edge.key();
                assert_eq!(
                    graph.edge(&*arena, source, key, w).unwrap(),
                    out.get(&(source, key.relation, key.target)).copied()
                );
                assert!(graph.edge(&*arena, vertices, key, w).is_err(), "edge source domain");
                assert!(graph.remove(&mut *arena, vertices, key, w).is_err(), "remove source domain");
                let outside = GraphEdge { target: vertices, ..edge };
                assert!(graph.upsert(&mut *arena, source, outside, w).is_err(), "target domain");
                assert!(graph.upsert(&mut *arena, vertices, edge, w).is_err(), "source domain");
                let mut buffer = [GraphEdge::default(); 2];
                assert!(
                    graph
                        .neighbors_into(&*arena, vertices, Direction::Outgoing, None, None, &mut buffer, w)
                        .is_err(),
                    "page domain"
                );
            }
            7 => {
                let rel = (c & 3 != 3).then_some(c as u32 & 3);
                let incoming = reverse && d & 1 != 0;
                let direction = if incoming { Direction::Incoming } else { Direction::Outgoing };
                let rows = if incoming { &inc } else { &out };
                let other = b as u64 % vertices;
                if d & 2 == 0 {
                    let want = shortest(rows, source, other, rel);
                    let mut cursor =
                        BfsCursor::new(&graph, source, other, direction, rel, BfsLimits::default()).unwrap();
                    let mut budget = BfsBudget {
                        max_work: 1 + c as usize,
                        max_batches: 1 + d as usize % 4,
                        max_edges: 1 + a as usize,
                    };
                    let mut rounds = 0;
                    loop {
                        match cursor.resume(&graph, &*arena, budget, w).unwrap().status {
                            Reachability::Reachable { distance } => {
                                assert_eq!(Some(distance), want, "BFS distance");
                                break;
                            }
                            Reachability::Unreachable => {
                                assert_eq!(None, want, "BFS unreachable");
                                break;
                            }
                            Reachability::Inconclusive(BfsStop::VisitedLimit | BfsStop::FrontierLimit) => {
                                panic!("default BFS limits exceeded by a tiny graph")
                            }
                            Reachability::Inconclusive(_) => {
                                budget.max_work = budget.max_work.saturating_mul(2);
                                budget.max_batches = budget.max_batches.saturating_mul(2);
                                budget.max_edges = budget.max_edges.saturating_mul(2);
                                rounds += 1;
                                assert!(rounds < 64, "BFS made no progress");
                            }
                        }
                    }
                } else {
                    let (left, right) = (row(rows, source, rel), row(rows, other, rel));
                    let right: BTreeMap<EdgeKey, u32> = right.iter().map(|e| (e.key(), e.weight)).collect();
                    let want: Vec<CommonNeighbor> = left
                        .iter()
                        .filter_map(|e| {
                            right.get(&e.key()).map(|weight| CommonNeighbor {
                                key: e.key(),
                                left_weight: e.weight,
                                right_weight: *weight,
                            })
                        })
                        .collect();
                    let mut cursor = IntersectionCursor::new(&graph, source, other, direction, rel).unwrap();
                    if d & 128 != 0 && want.len() > 1 {
                        saved = Some(Paused::after_first(cursor, &graph, arena, want, w));
                    } else {
                        let mut budget = IntersectionBudget {
                            max_work: 1 + c as usize,
                            max_batches: 1 + d as usize % 4,
                            max_edges: 1 + a as usize,
                            max_results: 1 + b as usize % 7,
                        };
                        let mut output = vec![MARKER; 1 + a as usize % 9];
                        let (mut got, mut rounds) = (Vec::new(), 0);
                        loop {
                            let progress = cursor.resume(&graph, &*arena, budget, &mut output, w).unwrap();
                            got.extend_from_slice(&output[..progress.written]);
                            if progress.status == IntersectionStatus::Complete {
                                break;
                            }
                            budget.max_work = budget.max_work.saturating_mul(2);
                            budget.max_batches = budget.max_batches.saturating_mul(2);
                            budget.max_edges = budget.max_edges.saturating_mul(2);
                            budget.max_results = budget.max_results.saturating_mul(2);
                            rounds += 1;
                            assert!(rounds < 2048, "intersection made no progress");
                        }
                        assert_eq!(got, want, "intersection");
                    }
                }
                // A mutation stales any saved cursor, even after a conclusive result.
                let weight = d as u32 ^ 0x55;
                let change = GraphEdge { weight, ..edge };
                if saved.is_none() && out.get(&(source, edge.relation, edge.target)) != Some(&weight) {
                    let mut bfs =
                        BfsCursor::new(&graph, source, other, direction, rel, BfsLimits::default()).unwrap();
                    put(&mut graph, arena, w, &mut out, &mut inc, source, change);
                    let budget = BfsBudget { max_work: 1, max_batches: 1, max_edges: 1 };
                    assert_eq!(bfs.resume(&graph, &*arena, budget, w), Err(CursorError::Stale));
                }
            }
            _ => match c % 3 {
                0 => {
                    let mut changed = graph.compact(arena, source, Direction::Outgoing, d, w);
                    if reverse {
                        changed |= graph.compact(arena, source, Direction::Incoming, d, w);
                    }
                    if paused.is_some() {
                        coverage.compacted |= changed;
                    } else {
                        graph.probe_stale(arena, source, Direction::Outgoing, w);
                        if reverse {
                            graph.probe_stale(arena, source, Direction::Incoming, w);
                        }
                    }
                    check_all(&graph, arena, &out, &inc, w);
                }
                1 => {
                    let entries: Vec<(u64, GraphEdge)> = out
                        .iter()
                        .map(|((s, relation, target), weight)| {
                            (*s, GraphEdge { target: *target, relation: *relation, weight: *weight })
                        })
                        .collect();
                    let config = FrozenGraphBuildConfig::default();
                    let mut shuffled = entries.clone();
                    shuffled.reverse();
                    let frozen =
                        FrozenGraph::build(&mut *arena, vertices, reverse, shuffled, config, w).unwrap();
                    check_all(&frozen, arena, &out, &inc, w);
                    // Same rows, domain and revision. Only the owner's identity changes.
                    let old_row = row(&out, source, None);
                    let interrupted = (old_row.len() > 1).then(|| {
                        let cursor =
                            IntersectionCursor::new(&frozen, source, source, Direction::Outgoing, None)
                                .unwrap();
                        let expected = old_row
                            .into_iter()
                            .map(|e| CommonNeighbor {
                                key: e.key(),
                                left_weight: e.weight,
                                right_weight: e.weight,
                            })
                            .collect();
                        Paused::after_first(cursor, &frozen, arena, expected, w)
                    });
                    let owner = frozen.identity();
                    let version = frozen.revision();
                    frozen.retire(&mut *arena).unwrap();
                    let sorted =
                        FrozenGraph::from_sorted(&mut *arena, vertices, reverse, entries.clone(), config, w)
                            .unwrap();
                    if let Some(old) = interrupted {
                        assert_ne!(owner, sorted.identity());
                        assert_eq!(version, sorted.revision());
                        old.finish(&sorted, arena, true);
                        coverage.replaced = true;
                    }
                    check_all(&sorted, arena, &out, &inc, w);
                    sorted.retire(&mut *arena).unwrap();
                    if let Some(first) = entries.first().copied() {
                        let mut twice = entries.clone();
                        twice.push(first);
                        assert!(
                            FrozenGraph::build(&mut *arena, vertices, reverse, twice, config, w).is_err(),
                            "duplicate edge"
                        );
                    }
                }
                _ => {
                    let entries: Vec<(u64, GraphEdge)> = out
                        .iter()
                        .map(|((s, relation, target), weight)| {
                            (*s, GraphEdge { target: *target, relation: *relation, weight: *weight })
                        })
                        .collect();
                    let mut order = vec![usize::MAX; if reverse { entries.len() } else { 0 }];
                    let bulk =
                        PackedGraph::from_sorted(&mut *arena, vertices, reverse, &entries, &mut order, w)
                            .unwrap();
                    check_all(&bulk, arena, &out, &inc, w);
                }
            },
        }
        if let Some(pending) = paused {
            let stale = graph.revision() != revision;
            pending.finish(&graph, arena, stale);
            match op % 9 {
                0 if stale => coverage.changed = true,
                0 => coverage.no_op = true,
                2 if stale => coverage.deleted = true,
                4 if stale => coverage.grew = true,
                _ => {}
            }
        }
        assert!(graph.revision() >= revision, "revision moved backward");
        revision = graph.revision();
        if crate::full_check(step) {
            check_all(&graph, arena, &out, &inc, w);
        }
    }
    if let Some(pending) = saved {
        pending.finish(&graph, &provider, false);
    }
    check_all(&graph, &provider, &out, &inc, w);
    coverage
}
pub fn run(data: &[u8]) {
    exercise(data);
}
pub fn check_interruption_seed(data: &[u8]) {
    let seen = exercise(data);
    assert!(seen.no_op && seen.compacted, "missing successful cursor resumption");
    assert!(seen.changed && seen.deleted && seen.grew && seen.replaced, "missing stale cases");
}
fn exercise(data: &[u8]) -> Coverage {
    let mut input = Input::new(data);
    let (kind, count) = (input.byte(), input.byte());
    let reverse = kind & 128 != 0;
    let vertices = 1 + count as u64 % 64;
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let w = &mut buffer.workspace();
    match kind % 3 {
        0 => {
            let graph = PackedGraph::new(&mut arena, vertices, reverse).unwrap();
            drive(graph, &mut input, arena, w)
        }
        1 => {
            let graph = PagedGraph::new(&mut arena, vertices, reverse).unwrap();
            drive(graph, &mut input, arena, w)
        }
        _ => {
            let graph = DeltaGraph::new(&mut arena, vertices, reverse).unwrap();
            drive(graph, &mut input, arena, w)
        }
    }
}
