use cdk_rsx_collections_minima::graph::algorithms::{
    BfsBudget, BfsCursor, BfsLimits, BfsStop, CommonNeighbor, CursorError, IntersectionBudget,
    IntersectionCursor, IntersectionStatus, IntersectionStop, Reachability,
};
use cdk_rsx_collections_minima::graph::csr::{FrozenGraph, FrozenGraphBuildConfig};
use cdk_rsx_collections_minima::graph::{Direction, EdgeKey, GraphEdge, GraphRead, NeighborPage};
use cdk_rsx_collections_minima::{
    Arena, CollectionId, Error, NodeBuffer, Result, Storage, Workspace,
};
use cdk_rsx_engine_nyxus::NyxusData;
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};

#[derive(Default, Debug)]
struct Counts {
    reads: Vec<(u64, usize)>,
    writes: usize,
    grows: usize,
}

struct CountingMemory {
    memory: VecMemory,
    counts: Rc<RefCell<Counts>>,
}

// SAFETY: this is the only memory authority; counters do not change byte access.
unsafe impl Memory for CountingMemory {
    fn len(&self) -> u64 {
        self.memory.len()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.counts.borrow_mut().grows += 1;
        self.memory.grow_to(len)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.counts.borrow_mut().reads.push((at, out.len()));
        self.memory.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.counts.borrow_mut().writes += 1;
        self.memory.write(at, bytes)
    }
}

fn arena() -> (Arena<CountingMemory>, Rc<RefCell<Counts>>) {
    let counts = Rc::new(RefCell::new(Counts::default()));
    (
        Arena::format(CountingMemory {
            memory: VecMemory::new(),
            counts: counts.clone(),
        })
        .unwrap(),
        counts,
    )
}

fn edge(target: u64, relation: u32, weight: u32) -> GraphEdge {
    GraphEdge {
        target,
        relation,
        weight,
    }
}
fn key(target: u64, relation: u32) -> EdgeKey {
    EdgeKey { target, relation }
}
fn config() -> FrozenGraphBuildConfig {
    FrozenGraphBuildConfig::default()
}

fn oracle_neighbors(
    entries: &[(u64, GraphEdge)],
    vertex: u64,
    direction: Direction,
    relation: Option<u32>,
    after: Option<EdgeKey>,
) -> Vec<GraphEdge> {
    let mut result = Vec::new();
    for &(source, item) in entries {
        let candidate = match direction {
            Direction::Outgoing if source == vertex => Some(item),
            Direction::Incoming if item.target == vertex => {
                Some(edge(source, item.relation, item.weight))
            }
            _ => None,
        };
        if let Some(candidate) = candidate {
            if relation.is_none_or(|r| r == candidate.relation)
                && after.is_none_or(|a| candidate.key() > a)
            {
                result.push(candidate);
            }
        }
    }
    result.sort_unstable_by_key(|edge| edge.key());
    result
}

fn oracle_distance(
    vertices: usize,
    entries: &[(u64, GraphEdge)],
    source: u64,
    target: u64,
    direction: Direction,
    relation: Option<u32>,
) -> Option<u64> {
    let mut distance = vec![None; vertices];
    let mut queue = VecDeque::new();
    distance[source as usize] = Some(0);
    queue.push_back(source);
    while let Some(vertex) = queue.pop_front() {
        let depth = distance[vertex as usize].unwrap();
        if vertex == target {
            return Some(depth);
        }
        // Deliberately use the original edge list, with no implementation cursor.
        for &(owner, item) in entries {
            let next = match direction {
                Direction::Outgoing if owner == vertex => Some(item.target),
                Direction::Incoming if item.target == vertex => Some(owner),
                _ => None,
            };
            if let Some(next) = next {
                if relation.is_none_or(|r| r == item.relation) && distance[next as usize].is_none()
                {
                    distance[next as usize] = Some(depth + 1);
                    queue.push_back(next);
                }
            }
        }
    }
    None
}

#[test]
fn frozen_rejections_precede_stable_writes_and_empty_graphs_own_no_blocks() {
    let (mut storage, counts) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    for (vertices, entries) in [
        (2, vec![(0, edge(1, 0, 3)), (0, edge(1, 0, 3))]),
        (2, vec![(0, edge(1, 0, 3)), (0, edge(1, 0, 7))]),
        (2, vec![(0, edge(2, 0, 3))]),
        (2, vec![(2, edge(0, 0, 3))]),
        (0, vec![(0, edge(0, 0, 0))]),
    ] {
        *counts.borrow_mut() = Counts::default();
        assert!(
            FrozenGraph::build(
                &mut storage,
                vertices,
                true,
                entries,
                config(),
                &mut workspace
            )
            .is_err()
        );
        assert_eq!(counts.borrow().grows, 0);
        assert_eq!(counts.borrow().writes, 0);
    }
    assert!(
        FrozenGraph::from_sorted(
            &mut storage,
            2,
            false,
            vec![(0, edge(1, 1, 0)), (0, edge(0, 0, 0))],
            config(),
            &mut workspace
        )
        .is_err()
    );
    assert!(matches!(
        FrozenGraph::build(
            &mut storage,
            3,
            false,
            vec![],
            FrozenGraphBuildConfig {
                max_vertices: 2,
                max_edges: 0
            },
            &mut workspace
        ),
        Err(Error::Capacity)
    ));
    for vertices in [0, 1, u64::MAX] {
        let empty = FrozenGraph::build(
            &mut storage,
            vertices,
            true,
            vec![],
            FrozenGraphBuildConfig {
                max_vertices: u64::MAX,
                max_edges: 0,
            },
            &mut workspace,
        )
        .unwrap();
        assert_eq!(empty.block_count(), 0);
        assert_eq!(empty.edge_count(), 0);
        if vertices > 0 {
            assert_eq!(
                empty
                    .neighbors_into(
                        &storage,
                        vertices - 1,
                        Direction::Incoming,
                        None,
                        None,
                        &mut [],
                        &mut workspace
                    )
                    .unwrap(),
                NeighborPage::default()
            );
        }
        empty.retire(&mut storage).unwrap();
    }
}

#[test]
fn frozen_labels_weights_incoming_and_arbitrary_anchors_match_sorted_oracle() {
    let (mut storage, _) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let entries = vec![
        (0, edge(0, 0, 0)),
        (0, edge(3, 0, 9)),
        (0, edge(1, 2, 1)),
        (0, edge(3, 2, 0)),
        (3, edge(0, 0, 4)),
        (1, edge(3, 2, u32::MAX)),
        (2, edge(3, 0, 5)),
    ];
    let graph = FrozenGraph::build(
        &mut storage,
        5,
        true,
        entries.clone(),
        config(),
        &mut workspace,
    )
    .unwrap();
    assert_eq!(
        graph.block_count(),
        1,
        "all small vertices and directions share the owner's block"
    );
    assert_eq!(graph.vertex_count(), 5);
    assert_eq!(graph.edge_count(), entries.len() as u64);
    assert_eq!(graph.revision(), 0);
    for &(source, item) in &entries {
        assert_eq!(
            graph
                .edge(&storage, source, item.key(), &mut workspace)
                .unwrap(),
            Some(item.weight)
        );
    }
    assert_eq!(
        graph.edge(&storage, 0, key(2, 0), &mut workspace).unwrap(),
        None
    );
    for direction in [Direction::Outgoing, Direction::Incoming] {
        for vertex in 0..5 {
            for relation in [None, Some(0), Some(1), Some(2), Some(u32::MAX)] {
                for after in [
                    None,
                    Some(key(0, 0)),
                    Some(key(2, 0)),
                    Some(key(u64::MAX, 0)),
                    Some(key(2, 2)),
                    Some(key(0, u32::MAX)),
                ] {
                    let expected = oracle_neighbors(&entries, vertex, direction, relation, after);
                    let empty_page = graph
                        .neighbors_into(
                            &storage,
                            vertex,
                            direction,
                            relation,
                            after,
                            &mut [],
                            &mut workspace,
                        )
                        .unwrap();
                    assert_eq!(
                        empty_page,
                        NeighborPage {
                            written: 0,
                            has_more: !expected.is_empty()
                        }
                    );
                    for size in [1, 2, 7] {
                        let mut actual = Vec::new();
                        let mut anchor = after;
                        loop {
                            let mut output = vec![GraphEdge::default(); size];
                            let page = graph
                                .neighbors_into(
                                    &storage,
                                    vertex,
                                    direction,
                                    relation,
                                    anchor,
                                    &mut output,
                                    &mut workspace,
                                )
                                .unwrap();
                            actual.extend_from_slice(&output[..page.written]);
                            if !page.has_more {
                                break;
                            }
                            assert_ne!(page.written, 0);
                            anchor = Some(output[page.written - 1].key());
                        }
                        assert_eq!(actual, expected);
                    }
                }
            }
        }
    }
    let (foreign, _) = arena();
    assert!(
        graph
            .neighbors_into(
                &foreign,
                4,
                Direction::Outgoing,
                None,
                None,
                &mut [],
                &mut workspace
            )
            .is_err()
    );
    assert!(
        graph
            .neighbors_into(
                &storage,
                5,
                Direction::Outgoing,
                None,
                None,
                &mut [],
                &mut workspace
            )
            .is_err()
    );
    assert!(graph.edge(&storage, 0, key(5, 0), &mut workspace).is_err());
    let without_reverse =
        FrozenGraph::build(&mut storage, 1, false, vec![], config(), &mut workspace).unwrap();
    assert!(
        without_reverse
            .neighbors_into(
                &storage,
                0,
                Direction::Incoming,
                None,
                None,
                &mut [],
                &mut workspace
            )
            .is_err()
    );
}

#[test]
fn frozen_page_boundaries_preserve_exact_results_and_provider_reads() {
    // Count provider calls independently of the graph's cursor/work counters.
    // The fixture has 256 relation-0 edges, 256 relation-1 edges and one
    // relation-2 edge, so both label and output boundaries land on edge nodes.
    let cases = [
        ("zero output", 0, None, None, 0, 0),
        ("before node boundary", 0, None, None, 255, 1),
        ("at node boundary", 0, None, None, 256, 1),
        ("after node boundary", 0, None, None, 257, 2),
        ("at second node boundary", 0, None, None, 512, 2),
        ("exact final page", 0, None, None, 513, 3),
        ("partly filled final page", 0, None, None, 514, 3),
        ("empty offset across nodes", 511, None, None, 1, 0),
        ("anchored node boundary", 0, None, Some(key(255, 0)), 1, 2),
        ("anchored full node", 0, None, Some(key(256, 0)), 256, 3),
        ("anchored final page", 0, None, Some(key(256, 1)), 1, 2),
        ("after last edge", 0, None, Some(key(1, 2)), 1, 2),
        (
            "zero output after arbitrary anchor",
            0,
            None,
            Some(key(0, 1)),
            0,
            3,
        ),
        (
            "zero output after last edge",
            0,
            None,
            Some(key(1, 2)),
            0,
            2,
        ),
        (
            "zero output beyond graph keys",
            0,
            None,
            Some(key(u64::MAX, u32::MAX)),
            0,
            2,
        ),
        ("filtered zero output", 0, Some(0), None, 0, 2),
        ("filtered page has more", 0, Some(0), None, 255, 2),
        ("filtered page ends at next label", 0, Some(0), None, 256, 3),
        ("filtered middle label ends", 0, Some(1), None, 256, 4),
        ("filtered final label", 0, Some(2), None, 1, 2),
        ("missing label", 0, Some(3), None, 0, 2),
        (
            "filtered anchored last match",
            0,
            Some(1),
            Some(key(255, 1)),
            1,
            4,
        ),
        (
            "filter after earlier label",
            0,
            Some(1),
            Some(key(u64::MAX, 0)),
            1,
            3,
        ),
        (
            "filter before anchor label",
            0,
            Some(0),
            Some(key(0, 1)),
            1,
            0,
        ),
        (
            "filter after last match",
            0,
            Some(0),
            Some(key(256, 0)),
            1,
            3,
        ),
    ];
    for direction in [Direction::Outgoing, Direction::Incoming] {
        let (mut storage, counts) = arena();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut entries = Vec::new();
        for relation in 0..2 {
            for target in 1..=256 {
                entries.push((0, edge(target, relation, target as u32 + relation)));
            }
        }
        entries.push((0, edge(1, 2, 7)));
        if direction == Direction::Incoming {
            for (source, item) in &mut entries {
                core::mem::swap(source, &mut item.target);
            }
        }
        let graph = FrozenGraph::build(
            &mut storage,
            600,
            true,
            entries.clone(),
            config(),
            &mut workspace,
        )
        .unwrap();
        for &(name, vertex, relation, after, capacity, edge_node_reads) in &cases {
            let expected = oracle_neighbors(&entries, vertex, direction, relation, after);
            let sentinel = edge(u64::MAX, u32::MAX, u32::MAX);
            let mut output = vec![sentinel; capacity];
            *counts.borrow_mut() = Counts::default();
            let page = graph
                .neighbors_into(
                    &storage,
                    vertex,
                    direction,
                    relation,
                    after,
                    &mut output,
                    &mut workspace,
                )
                .unwrap();
            let written = expected.len().min(capacity);
            assert_eq!(
                page,
                NeighborPage {
                    written,
                    has_more: expected.len() > written,
                },
                "{direction:?}: {name}",
            );
            assert_eq!(
                &output[..written],
                &expected[..written],
                "{direction:?}: {name}"
            );
            assert!(output[written..].iter().all(|item| *item == sentinel));
            let count = counts.borrow();
            assert_eq!(count.writes, 0, "{direction:?}: {name}");
            assert_eq!(count.grows, 0, "{direction:?}: {name}");
            assert_eq!(
                count.reads.len(),
                1 + edge_node_reads,
                "{direction:?}: {name}: {:?}",
                count.reads
            );
            assert_eq!(count.reads[0].1, 16, "{direction:?}: {name}");
            assert!(
                count.reads[1..]
                    .iter()
                    .all(|(at, len)| at.is_multiple_of(4096) && *len == 4096)
            );
        }
    }
}

#[test]
fn full_neighbor_scan_fetches_each_edge_node_once_and_offset_pair_together() {
    let (mut storage, counts) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let entries: Vec<_> = (1..=1024)
        .map(|target| (0, edge(target, 0, target as u32)))
        .collect();
    let graph =
        FrozenGraph::from_sorted(&mut storage, 1100, false, entries, config(), &mut workspace)
            .unwrap();
    *counts.borrow_mut() = Counts::default();
    let mut output = vec![GraphEdge::default(); 1024];
    let page = graph
        .neighbors_into(
            &storage,
            0,
            Direction::Outgoing,
            None,
            None,
            &mut output,
            &mut workspace,
        )
        .unwrap();
    assert_eq!(
        page,
        NeighborPage {
            written: 1024,
            has_more: false
        }
    );
    {
        let count = counts.borrow();
        let reads = &count.reads;
        assert_eq!(reads.len(), 5, "{reads:?}");
        assert_eq!(reads[0].1, 16);
        assert!(
            reads[1..]
                .iter()
                .all(|(at, len)| at.is_multiple_of(4096) && *len == 4096)
        );
        assert!(
            reads[1..]
                .windows(2)
                .all(|pair| pair[0].0 + 4096 == pair[1].0)
        );
    }
    *counts.borrow_mut() = Counts::default();
    assert_eq!(
        graph
            .edge(&storage, 0, key(999, 0), &mut workspace)
            .unwrap(),
        Some(999)
    );
    assert!(counts.borrow().reads.len() <= 4);
    assert!(
        counts
            .borrow()
            .reads
            .iter()
            .all(|(_, len)| *len == 16 || *len == 4096)
    );
}

fn run_bfs(
    graph: &dyn GraphRead,
    storage: &dyn Storage,
    source: u64,
    target: u64,
    direction: Direction,
    relation: Option<u32>,
    tiny: bool,
    workspace: &mut Workspace<'_>,
) -> Reachability {
    let mut cursor = BfsCursor::new(
        graph,
        source,
        target,
        direction,
        relation,
        BfsLimits {
            max_visited: graph.vertex_count() as usize,
            max_frontier: graph.vertex_count() as usize,
        },
    )
    .unwrap();
    for step in 0..100_000 {
        let budget = if tiny {
            BfsBudget {
                max_work: 1 + step % 17,
                max_batches: 1,
                max_edges: 1 + step % 19,
            }
        } else {
            BfsBudget {
                max_work: 1_000_000,
                max_batches: 100_000,
                max_edges: 1_000_000,
            }
        };
        let progress = cursor.resume(graph, storage, budget, workspace).unwrap();
        assert!(progress.work <= budget.max_work);
        assert!(progress.batches <= budget.max_batches);
        assert!(progress.edges_loaded <= budget.max_edges);
        assert!(progress.visited <= graph.vertex_count() as usize);
        assert!(progress.frontier <= graph.vertex_count() as usize);
        match progress.status {
            Reachability::Inconclusive(BfsStop::VisitedLimit | BfsStop::FrontierLimit) => {
                panic!("unexpected capacity stop: {progress:?}")
            }
            Reachability::Inconclusive(_) => {}
            complete => return complete,
        }
    }
    panic!("BFS failed to finish within independent test bound");
}

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn bounded_resumable_bfs_matches_independent_queue_on_cycles_and_disconnected_graphs() {
    let (mut storage, _) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut seed = 0x33c5_219a_bed1_7b02;
    for vertices in [1, 2, 7, 17, 63] {
        let mut exact = BTreeMap::new();
        for _ in 0..vertices * 5 {
            let source = random(&mut seed) % vertices;
            let target = random(&mut seed) % vertices;
            let relation = (random(&mut seed) % 3) as u32;
            exact.insert((source, relation, target), random(&mut seed) as u32);
        }
        let entries: Vec<_> = exact
            .into_iter()
            .map(|((s, r, t), w)| (s, edge(t, r, w)))
            .collect();
        let graph = FrozenGraph::build(
            &mut storage,
            vertices,
            true,
            entries.clone(),
            config(),
            &mut workspace,
        )
        .unwrap();
        for _ in 0..48 {
            let source = random(&mut seed) % vertices;
            let target = random(&mut seed) % vertices;
            for direction in [Direction::Outgoing, Direction::Incoming] {
                for relation in [None, Some(0), Some(3)] {
                    let expected = match oracle_distance(
                        vertices as usize,
                        &entries,
                        source,
                        target,
                        direction,
                        relation,
                    ) {
                        Some(distance) => Reachability::Reachable { distance },
                        None => Reachability::Unreachable,
                    };
                    assert_eq!(
                        run_bfs(
                            &graph,
                            &storage,
                            source,
                            target,
                            direction,
                            relation,
                            false,
                            &mut workspace
                        ),
                        expected
                    );
                    assert_eq!(
                        run_bfs(
                            &graph,
                            &storage,
                            source,
                            target,
                            direction,
                            relation,
                            true,
                            &mut workspace
                        ),
                        expected
                    );
                }
            }
        }
        graph.retire(&mut storage).unwrap();
    }
    let entries = vec![
        (0, edge(1, 0, 1)),
        (1, edge(2, 0, 1)),
        (2, edge(0, 0, 1)),
        (3, edge(4, 0, 1)),
    ];
    let graph =
        FrozenGraph::build(&mut storage, 6, true, entries, config(), &mut workspace).unwrap();
    assert_eq!(
        run_bfs(
            &graph,
            &storage,
            0,
            5,
            Direction::Outgoing,
            None,
            true,
            &mut workspace
        ),
        Reachability::Unreachable
    );
    assert_eq!(
        run_bfs(
            &graph,
            &storage,
            0,
            2,
            Direction::Outgoing,
            None,
            true,
            &mut workspace
        ),
        Reachability::Reachable { distance: 2 }
    );
}

#[test]
fn bfs_zero_budgets_capacity_stops_and_saved_batch_do_not_fake_unreachable() {
    let (mut storage, counts) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let graph = FrozenGraph::build(
        &mut storage,
        5,
        true,
        vec![(0, edge(1, 0, 0)), (0, edge(2, 0, 0)), (1, edge(3, 0, 0))],
        config(),
        &mut workspace,
    )
    .unwrap();
    let mut cursor = BfsCursor::new(
        &graph,
        0,
        3,
        Direction::Outgoing,
        None,
        BfsLimits {
            max_visited: 5,
            max_frontier: 5,
        },
    )
    .unwrap();
    *counts.borrow_mut() = Counts::default();
    assert_eq!(
        cursor
            .resume(&graph, &storage, BfsBudget::default(), &mut workspace)
            .unwrap()
            .status,
        Reachability::Inconclusive(BfsStop::WorkBudget)
    );
    assert!(counts.borrow().reads.is_empty());
    let fetched = cursor
        .resume(
            &graph,
            &storage,
            BfsBudget {
                max_work: 2,
                max_batches: 1,
                max_edges: 256,
            },
            &mut workspace,
        )
        .unwrap();
    assert_eq!(fetched.edges_loaded, 2);
    *counts.borrow_mut() = Counts::default();
    let saved = cursor
        .resume(
            &graph,
            &storage,
            BfsBudget {
                max_work: 100,
                max_batches: 0,
                max_edges: 0,
            },
            &mut workspace,
        )
        .unwrap();
    assert!(matches!(
        saved.status,
        Reachability::Inconclusive(BfsStop::BatchBudget)
    ));
    assert_eq!(saved.edges_examined, 2);
    assert!(
        counts.borrow().reads.is_empty(),
        "saved edge batches survive without fetching again"
    );
    for limits in [
        BfsLimits {
            max_visited: 1,
            max_frontier: 1,
        },
        BfsLimits {
            max_visited: 5,
            max_frontier: 1,
        },
    ] {
        let mut bounded = BfsCursor::new(&graph, 0, 4, Direction::Outgoing, None, limits).unwrap();
        let result = bounded
            .resume(
                &graph,
                &storage,
                BfsBudget {
                    max_work: 100,
                    max_batches: 10,
                    max_edges: 100,
                },
                &mut workspace,
            )
            .unwrap();
        assert!(matches!(
            result.status,
            Reachability::Inconclusive(BfsStop::VisitedLimit | BfsStop::FrontierLimit)
        ));
        assert_eq!(
            bounded
                .resume(
                    &graph,
                    &storage,
                    BfsBudget {
                        max_work: 100,
                        max_batches: 10,
                        max_edges: 100
                    },
                    &mut workspace
                )
                .unwrap()
                .status,
            result.status
        );
    }
    assert!(
        BfsCursor::new(
            &graph,
            5,
            5,
            Direction::Outgoing,
            None,
            BfsLimits::default()
        )
        .is_err()
    );
    let mut reflexive = BfsCursor::new(
        &graph,
        4,
        4,
        Direction::Outgoing,
        None,
        BfsLimits {
            max_visited: 0,
            max_frontier: 0,
        },
    )
    .unwrap();
    assert_eq!(
        reflexive
            .resume(&graph, &storage, BfsBudget::default(), &mut workspace)
            .unwrap()
            .status,
        Reachability::Reachable { distance: 0 }
    );
    let (foreign, _) = arena();
    assert_eq!(
        reflexive.resume(&graph, &foreign, BfsBudget::default(), &mut workspace),
        Err(CursorError::Storage(Error::InvalidInput("foreign Minima owner"))),
    );
    let empty =
        FrozenGraph::build(&mut storage, 0, false, vec![], config(), &mut workspace).unwrap();
    assert!(
        BfsCursor::new(
            &empty,
            0,
            0,
            Direction::Outgoing,
            None,
            BfsLimits::default()
        )
        .is_err()
    );
}

struct Revision<'a> {
    graph: &'a FrozenGraph,
    revision: u64,
}
impl GraphRead for Revision<'_> {
    fn identity(&self) -> CollectionId {
        self.graph.identity()
    }
    fn revision(&self) -> u64 {
        self.revision
    }
    fn vertex_count(&self) -> u64 {
        self.graph.vertex_count()
    }
    fn edge_count(&self) -> u64 {
        self.graph.edge_count()
    }
    fn has_reverse(&self) -> bool {
        self.graph.has_reverse()
    }
    fn block_count(&self) -> usize {
        self.graph.block_count()
    }
    fn edge(
        &self,
        s: &dyn Storage,
        v: u64,
        k: EdgeKey,
        w: &mut Workspace<'_>,
    ) -> Result<Option<u32>> {
        self.graph.edge(s, v, k, w)
    }
    fn neighbors_into(
        &self,
        s: &dyn Storage,
        v: u64,
        d: Direction,
        r: Option<u32>,
        a: Option<EdgeKey>,
        o: &mut [GraphEdge],
        w: &mut Workspace<'_>,
    ) -> Result<NeighborPage> {
        self.graph.neighbors_into(s, v, d, r, a, o, w)
    }
}

#[test]
fn both_cursors_reject_revision_and_collection_replacement_before_continuation() {
    let (mut storage, _) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let entries = vec![(0, edge(1, 0, 3))];
    let graph = FrozenGraph::build(
        &mut storage,
        3,
        true,
        entries.clone(),
        config(),
        &mut workspace,
    )
    .unwrap();
    let other =
        FrozenGraph::build(&mut storage, 3, true, entries, config(), &mut workspace).unwrap();
    let old = Revision {
        graph: &graph,
        revision: 1,
    };
    let changed = Revision {
        graph: &graph,
        revision: 2,
    };
    let replaced = Revision {
        graph: &other,
        revision: old.revision(),
    };
    let (foreign, _) = arena();
    let mut bfs = BfsCursor::new(
        &old,
        0,
        2,
        Direction::Outgoing,
        None,
        BfsLimits {
            max_visited: 3,
            max_frontier: 3,
        },
    )
    .unwrap();
    assert_eq!(
        bfs.resume(&changed, &foreign, BfsBudget::default(), &mut workspace),
        Err(CursorError::Stale),
    );
    assert_eq!(
        bfs.resume(&replaced, &storage, BfsBudget::default(), &mut workspace),
        Err(CursorError::Stale),
    );
    assert_eq!(bfs.visited_count(), 1);
    let mut intersection = IntersectionCursor::new(&old, 0, 1, Direction::Outgoing, None).unwrap();
    assert_eq!(
        intersection.resume(
            &changed,
            &foreign,
            IntersectionBudget::default(),
            &mut [],
            &mut workspace
        ),
        Err(CursorError::Stale),
    );
    assert_eq!(
        intersection.resume(
            &replaced,
            &storage,
            IntersectionBudget::default(),
            &mut [],
            &mut workspace
        ),
        Err(CursorError::Stale),
    );
    assert_eq!(
        intersection.resume(
            &old,
            &foreign,
            IntersectionBudget::default(),
            &mut [],
            &mut workspace
        ),
        Err(CursorError::Storage(Error::InvalidInput("foreign Minima owner"))),
    );
    let mut terminal =
        BfsCursor::new(&old, 0, 0, Direction::Outgoing, None, BfsLimits::default()).unwrap();
    assert_eq!(
        terminal.resume(&changed, &storage, BfsBudget::default(), &mut workspace),
        Err(CursorError::Stale),
    );
}

fn oracle_common(
    entries: &[(u64, GraphEdge)],
    left: u64,
    right: u64,
    direction: Direction,
    relation: Option<u32>,
) -> Vec<CommonNeighbor> {
    let left = oracle_neighbors(entries, left, direction, relation, None);
    let right: BTreeMap<_, _> = oracle_neighbors(entries, right, direction, relation, None)
        .into_iter()
        .map(|e| (e.key(), e.weight))
        .collect();
    left.into_iter()
        .filter_map(|l| {
            right.get(&l.key()).map(|&r| CommonNeighbor {
                key: l.key(),
                left_weight: l.weight,
                right_weight: r,
            })
        })
        .collect()
}

#[test]
fn streaming_intersections_match_exact_keys_and_preserve_both_weights() {
    let (mut storage, _) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut entries = Vec::new();
    for target in 0..700 {
        entries.push((0, edge(target, 0, target as u32)));
        if target % 2 == 0 {
            entries.push((1, edge(target, 0, 9000 + target as u32)));
        }
        if target % 3 == 0 {
            entries.push((0, edge(target, 2, 0)));
        }
        if target % 5 == 0 {
            entries.push((1, edge(target, 2, 1)));
        }
    }
    let graph = FrozenGraph::build(
        &mut storage,
        700,
        true,
        entries.clone(),
        config(),
        &mut workspace,
    )
    .unwrap();
    for (left, right) in [(0, 1), (0, 0), (20, 21)] {
        for direction in [Direction::Outgoing, Direction::Incoming] {
            for relation in [None, Some(0), Some(1), Some(2)] {
                let expected = oracle_common(&entries, left, right, direction, relation);
                for tiny in [false, true] {
                    let mut cursor =
                        IntersectionCursor::new(&graph, left, right, direction, relation).unwrap();
                    let mut actual = Vec::new();
                    for step in 0..50_000 {
                        let budget = if tiny {
                            IntersectionBudget {
                                max_work: 1 + step % 13,
                                max_batches: 1,
                                max_edges: 1 + step % 17,
                                max_results: 1 + step % 3,
                            }
                        } else {
                            IntersectionBudget {
                                max_work: 10_000,
                                max_batches: 1000,
                                max_edges: 10_000,
                                max_results: 1000,
                            }
                        };
                        let placeholder = CommonNeighbor {
                            key: key(0, 0),
                            left_weight: 0,
                            right_weight: 0,
                        };
                        let mut output = vec![placeholder; if tiny { 3 } else { 1024 }];
                        let progress = cursor
                            .resume(&graph, &storage, budget, &mut output, &mut workspace)
                            .unwrap();
                        assert!(progress.work <= budget.max_work);
                        assert!(progress.batches <= budget.max_batches);
                        assert!(progress.edges_loaded <= budget.max_edges);
                        assert!(progress.written <= budget.max_results);
                        actual.extend_from_slice(&output[..progress.written]);
                        if progress.status == IntersectionStatus::Complete {
                            break;
                        }
                        assert!(step < 49_999);
                    }
                    assert_eq!(actual, expected);
                }
            }
        }
    }
}

#[test]
fn intersection_empty_output_and_zero_budgets_are_inconclusive_without_graph_reads() {
    let (mut storage, counts) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let graph = FrozenGraph::build(
        &mut storage,
        2,
        true,
        vec![(0, edge(1, 0, 0))],
        config(),
        &mut workspace,
    )
    .unwrap();
    let mut cursor = IntersectionCursor::new(&graph, 0, 0, Direction::Outgoing, None).unwrap();
    let budget = IntersectionBudget {
        max_work: 100,
        max_batches: 100,
        max_edges: 100,
        max_results: 100,
    };
    *counts.borrow_mut() = Counts::default();
    assert_eq!(
        cursor
            .resume(&graph, &storage, budget, &mut [], &mut workspace)
            .unwrap()
            .status,
        IntersectionStatus::Inconclusive(IntersectionStop::OutputFull)
    );
    let mut output = [CommonNeighbor {
        key: key(0, 0),
        left_weight: 9,
        right_weight: 9,
    }];
    assert_eq!(
        cursor
            .resume(
                &graph,
                &storage,
                IntersectionBudget::default(),
                &mut output,
                &mut workspace
            )
            .unwrap()
            .status,
        IntersectionStatus::Inconclusive(IntersectionStop::ResultBudget)
    );
    assert_eq!(
        cursor
            .resume(
                &graph,
                &storage,
                IntersectionBudget {
                    max_results: 1,
                    ..IntersectionBudget::default()
                },
                &mut output,
                &mut workspace
            )
            .unwrap()
            .status,
        IntersectionStatus::Inconclusive(IntersectionStop::WorkBudget)
    );
    assert!(counts.borrow().reads.is_empty());
    assert_eq!(output[0].left_weight, 9);
}

#[test]
fn retained_carriers_have_explicit_admission_contracts() {
    fn admitted<T: NyxusData>() {}
    admitted::<FrozenGraph>();
    admitted::<BfsCursor>();
    admitted::<IntersectionCursor>();
    assert_ne!(FrozenGraph::CONTRACT, [0; 32]);
    assert_ne!(BfsCursor::CONTRACT, [0; 32]);
    assert_ne!(IntersectionCursor::CONTRACT, [0; 32]);
}

#[test]
fn bfs_constructor_clamps_default_reserve_to_the_distinct_vertex_domain() {
    let (mut storage, counts) = arena();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let graph = FrozenGraph::build(
        &mut storage,
        3,
        false,
        vec![(0, edge(1, 0, 0)), (1, edge(2, 0, 0))],
        config(),
        &mut workspace,
    )
    .unwrap();
    *counts.borrow_mut() = Counts::default();
    let mut default = BfsCursor::new(
        &graph,
        0,
        2,
        Direction::Outgoing,
        None,
        BfsLimits::default(),
    )
    .unwrap();
    let mut exact = BfsCursor::new(
        &graph,
        0,
        2,
        Direction::Outgoing,
        None,
        BfsLimits {
            max_visited: 3,
            max_frontier: 3,
        },
    )
    .unwrap();
    assert!(
        counts.borrow().reads.is_empty(),
        "constructor does not read graph edges"
    );
    assert_eq!(default.scratch_bytes(), exact.scratch_bytes());
    assert!(default.scratch_bytes() <= 48 * 3 + 4096);
    assert_eq!(default.visited_count(), 1);
    let budget = BfsBudget {
        max_work: 1000,
        max_batches: 100,
        max_edges: 1000,
    };
    let default_result = default
        .resume(&graph, &storage, budget, &mut workspace)
        .unwrap();
    let exact_result = exact
        .resume(&graph, &storage, budget, &mut workspace)
        .unwrap();
    assert_eq!(default_result, exact_result);
    assert_eq!(
        default_result.status,
        Reachability::Reachable { distance: 2 }
    );
}
