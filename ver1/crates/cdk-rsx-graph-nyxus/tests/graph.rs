use cdk_rsx_graph_nyxus::{
    Direction, EdgeChange, EdgeKey, Error, GraphEdge, NyxusGraph,
    algorithms::{TraversalScratch, edge_checksum},
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

const PHYSICAL: cdk_rsx_memory_abi::Physical = cdk_rsx_memory_abi::physical::<NyxusGraph>();
fn edge(target: u64, relation: u32, weight: u32) -> GraphEdge {
    GraphEdge {
        target,
        relation,
        weight,
    }
}
#[derive(Default)]
struct Oracle {
    edges: BTreeMap<(u64, u32, u64), u32>,
    revision: u64,
}
impl Oracle {
    fn apply(&mut self, c: EdgeChange) -> Option<u32> {
        let key = (c.source, c.edge.relation, c.edge.target);
        let previous = self.edges.get(&key).copied();
        if c.remove {
            self.edges.remove(&key);
            if previous.is_some() {
                self.revision += 1;
            }
        } else {
            self.edges.insert(key, c.edge.weight);
            if previous != Some(c.edge.weight) {
                self.revision += 1;
            }
        }
        previous
    }
    fn neighbors(&self, vertex: u64, incoming: bool, relation: Option<u32>) -> Vec<GraphEdge> {
        let mut out: Vec<_> = self
            .edges
            .iter()
            .filter_map(|(&(s, r, t), &w)| {
                if relation.is_some_and(|wanted| wanted != r) {
                    return None;
                }
                if (!incoming && s == vertex) || (incoming && t == vertex) {
                    Some(edge(if incoming { s } else { t }, r, w))
                } else {
                    None
                }
            })
            .collect();
        out.sort_by_key(|e| e.key());
        out
    }
    fn verify(&self, graph: &NyxusGraph) {
        assert_eq!(graph.edge_count(), self.edges.len() as u64);
        assert_eq!(graph.revision(), self.revision);
        for vertex in 0..graph.vertex_count() {
            for (incoming, direction) in [(false, Direction::Outgoing), (true, Direction::Incoming)]
            {
                for relation in [None, Some(0), Some(1), Some(2), Some(u32::MAX)] {
                    let truth = self.neighbors(vertex, incoming, relation);
                    let mut neighbors = graph.neighbors(vertex, direction, relation, None).unwrap();
                    assert_eq!(neighbors.len(), truth.len());
                    assert_eq!(neighbors.size_hint(), (truth.len(), Some(truth.len())));
                    assert_eq!(neighbors.next(), truth.first().copied());
                    assert_eq!(neighbors.len(), truth.len().saturating_sub(1));
                    assert_eq!(neighbors.count(), truth.len().saturating_sub(1));
                    let found: Vec<_> = graph
                        .neighbors(vertex, direction, relation, None)
                        .unwrap()
                        .collect();
                    assert_eq!(found, truth);
                    for anchor in [
                        None,
                        Some(EdgeKey {
                            relation: 0,
                            target: 0,
                        }),
                        Some(EdgeKey {
                            relation: 1,
                            target: 17,
                        }),
                        Some(EdgeKey {
                            relation: u32::MAX,
                            target: u64::MAX,
                        }),
                    ] {
                        let want: Vec<_> = truth
                            .iter()
                            .copied()
                            .filter(|e| anchor.is_none_or(|a| e.key() > a))
                            .collect();
                        let mut output = [GraphEdge::default(); 3];
                        let page = graph
                            .neighbors_into(vertex, direction, relation, anchor, &mut output)
                            .unwrap();
                        assert_eq!(&output[..page.written], &want[..want.len().min(3)]);
                        assert_eq!(page.has_more, want.len() > 3);
                    }
                }
            }
        }
    }
}
#[test]
fn complete_native_physical_gate_reaches_allocator_edges_and_vertex_directory() {
    let mut directory = false;
    let mut key = false;
    let mut allocator = false;
    let mut blocked = false;
    let mut leaf = false;
    PHYSICAL.visit(|name, _, _| {
        directory |= name.contains("RawVecInner");
        key |= name.contains("GraphEdge");
        allocator |= name.contains("Nyxus");
        blocked |= name.contains("adjacency::Blocked");
        leaf |= name.contains("adjacency::Leaf");
    });
    assert!(directory && key && allocator && blocked && leaf);
    assert_ne!(PHYSICAL.digest(), [0; 32]);
}
#[test]
fn zero_label_weight_self_loop_reverse_pages_and_sequential_duplicates() {
    let mut g = NyxusGraph::new(24, true).unwrap();
    let mut oracle = Oracle::default();
    let changes = [
        EdgeChange {
            source: 0,
            edge: edge(0, 0, 0),
            remove: false,
        },
        EdgeChange {
            source: 0,
            edge: edge(3, 1, 7),
            remove: false,
        },
        EdgeChange {
            source: 0,
            edge: edge(3, 1, 7),
            remove: false,
        },
        EdgeChange {
            source: 0,
            edge: edge(3, 1, 0),
            remove: false,
        },
        EdgeChange {
            source: 0,
            edge: edge(3, 1, 0),
            remove: true,
        },
        EdgeChange {
            source: 0,
            edge: edge(3, 1, 0),
            remove: true,
        },
        EdgeChange {
            source: 3,
            edge: edge(0, u32::MAX, u32::MAX),
            remove: false,
        },
    ];
    let expected: Vec<_> = changes.iter().map(|&c| oracle.apply(c)).collect();
    assert_eq!(g.apply_batch(&changes).unwrap(), expected);
    oracle.verify(&g);
    let revision = g.revision();
    g.grow_vertices(24).unwrap();
    assert_eq!(g.revision(), revision);
    assert_eq!(g.grow_vertices(23), Err(Error::Shrink));
    g.grow_vertices(31).unwrap();
    oracle.revision += 1;
    oracle.verify(&g);
    let mut empty = [];
    assert!(
        g.neighbors_into(0, Direction::Outgoing, None, None, &mut empty)
            .unwrap()
            .has_more
    );
    let before = g.revision();
    let invalid = [
        changes[0],
        EdgeChange {
            source: 31,
            edge: edge(0, 0, 9),
            remove: false,
        },
    ];
    assert_eq!(g.apply_batch(&invalid), Err(Error::Bounds));
    assert_eq!(g.revision(), before);
    oracle.verify(&g);
    let single = NyxusGraph::new(4, false).unwrap();
    assert!(matches!(
        single.neighbors(0, Direction::Incoming, None, None),
        Err(Error::ReverseDisabled)
    ));
}
#[test]
fn deterministic_mixed_oracle_checks_every_retained_edge_after_each_batch() {
    let mut graph = NyxusGraph::new(65, true).unwrap();
    let mut oracle = Oracle::default();
    let mut random = 0xabc3123u64;
    for _ in 0..48 {
        let mut changes = Vec::new();
        for _ in 0..128 {
            random = random
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            changes.push(EdgeChange {
                source: (random >> 8) % 65,
                edge: edge(
                    (random >> 24) % 65,
                    ((random >> 40) % 3) as u32,
                    (random >> 32) as u32,
                ),
                remove: random & 3 == 0,
            });
        }
        let expected: Vec<_> = changes.iter().map(|&c| oracle.apply(c)).collect();
        assert_eq!(graph.apply_batch(&changes).unwrap(), expected);
        oracle.verify(&graph);
    }
}
#[test]
fn useful_work_reductions_and_bounded_impact_match_an_independent_oracle() {
    let mut graph = NyxusGraph::new(200, true).unwrap();
    let mut oracle = Oracle::default();
    for source in 0..199 {
        for slot in 0..8 {
            let c = EdgeChange {
                source,
                edge: edge(
                    (source + slot * 7 + 1) % 199,
                    (slot % 3) as u32,
                    (source * slot) as u32,
                ),
                remove: false,
            };
            graph.upsert(source, c.edge).unwrap();
            oracle.apply(c);
        }
    }
    for incoming in [false, true] {
        let direction = if incoming {
            Direction::Incoming
        } else {
            Direction::Outgoing
        };
        for relation in [None, Some(0), Some(2)] {
            for left in [0, 1, 98, 199] {
                for right in [0, 7, 99, 199] {
                    let a = oracle.neighbors(left, incoming, relation);
                    let b = oracle.neighbors(right, incoming, relation);
                    let mut count = 0;
                    let mut checksum = 0u64;
                    for x in &a {
                        if let Some(y) = b.iter().find(|y| x.key() == y.key()) {
                            count += 1;
                            checksum = checksum.wrapping_add(
                                edge_checksum(x.target, x.relation, x.weight)
                                    .wrapping_add((y.weight as u64).rotate_left(32)),
                            );
                        }
                    }
                    let result = graph
                        .intersection(left, right, direction, relation, u64::MAX)
                        .unwrap();
                    assert!(result.complete);
                    assert_eq!((result.count, result.checksum), (count, checksum));
                }
            }
            for max_hops in [0, 1, 2, 4] {
                let mut seen = BTreeSet::from([0]);
                let mut queue = VecDeque::from([(0, 0)]);
                let mut checksum = 0u64;
                while let Some((source, depth)) = queue.pop_front() {
                    if depth == max_hops {
                        continue;
                    }
                    for e in oracle.neighbors(source, incoming, relation) {
                        if seen.insert(e.target) {
                            queue.push_back((e.target, depth + 1));
                            checksum = checksum.wrapping_add(edge_checksum(e.target, depth + 1, 0));
                        }
                    }
                }
                let result = graph
                    .impact(
                        0,
                        direction,
                        relation,
                        max_hops,
                        u64::MAX,
                        200,
                        &mut TraversalScratch::new(),
                    )
                    .unwrap();
                assert!(result.complete);
                assert_eq!(
                    (result.count, result.checksum),
                    (seen.len() as u64, checksum)
                );
            }
        }
    }
    let bounded = graph
        .impact(
            0,
            Direction::Outgoing,
            None,
            10,
            1,
            200,
            &mut TraversalScratch::new(),
        )
        .unwrap();
    assert!(!bounded.complete);
    assert_eq!(bounded.work, 1);
    let cap = graph
        .impact(
            0,
            Direction::Outgoing,
            None,
            10,
            10000,
            1,
            &mut TraversalScratch::new(),
        )
        .unwrap();
    assert!(!cap.complete);
    assert_eq!(cap.count, 1);
    let isolated = graph
        .impact(
            199,
            Direction::Outgoing,
            None,
            10,
            0,
            200,
            &mut TraversalScratch::new(),
        )
        .unwrap();
    assert!(isolated.complete);
    assert_eq!(isolated.count, 1);
}

#[test]
fn bounded_impact_reuses_scratch_without_retaining_previous_search_membership() {
    let mut graph = NyxusGraph::new(80, true).unwrap();
    let mut oracle = Oracle::default();
    for source in 0..79 {
        for slot in 0..5 {
            let change = EdgeChange {
                source,
                edge: edge((source + slot * 11 + 1) % 79, (slot % 3) as u32, 0),
                remove: false,
            };
            graph.upsert(source, change.edge).unwrap();
            oracle.apply(change);
        }
    }
    let mut scratch = TraversalScratch::new();
    for incoming in [false, true] {
        for source in [0, 17, 79] {
            for hops in [0, 1, 5] {
                for budget in [0, 1, 17, 400] {
                    for capacity in [0, 1, 9, 80] {
                        let mut expected = cdk_rsx_graph_nyxus::algorithms::Reduction::default();
                        if capacity > 0 {
                            let mut seen = BTreeSet::from([source]);
                            let mut queue = VecDeque::from([(source, 0)]);
                            expected.count = 1;
                            expected.checksum = source;
                            let mut exhausted = false;
                            'search: while let Some((vertex, depth)) = queue.pop_front() {
                                if depth == hops {
                                    continue;
                                }
                                for e in oracle.neighbors(vertex, incoming, None) {
                                    if expected.work == budget {
                                        exhausted = true;
                                        break 'search;
                                    }
                                    expected.work += 1;
                                    if seen.contains(&e.target) {
                                        continue;
                                    }
                                    if seen.len() == capacity {
                                        exhausted = true;
                                        break 'search;
                                    }
                                    seen.insert(e.target);
                                    queue.push_back((e.target, depth + 1));
                                    expected.count += 1;
                                    expected.checksum = expected
                                        .checksum
                                        .wrapping_add(edge_checksum(e.target, depth + 1, 0));
                                }
                            }
                            expected.complete = !exhausted;
                        }
                        let actual = graph
                            .impact(
                                source,
                                if incoming {
                                    Direction::Incoming
                                } else {
                                    Direction::Outgoing
                                },
                                None,
                                hops,
                                budget,
                                capacity,
                                &mut scratch,
                            )
                            .unwrap();
                        assert_eq!(
                            actual, expected,
                            "source={source} incoming={incoming} hops={hops} budget={budget} capacity={capacity}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn grouped_batches_preserve_every_duplicate_transition_and_reverse_projection() {
    let mut graph = NyxusGraph::new(320, true).unwrap();
    let mut oracle = Oracle::default();
    for phase in 0..12 {
        let changes: Vec<_> = (0..1024)
            .map(|i| {
                let k = i % 128;
                EdgeChange {
                    source: (phase % 4) as u64,
                    edge: edge(
                        (k * 97 + phase * 13) % 320,
                        (k % 3) as u32,
                        (phase + i) as u32,
                    ),
                    remove: i % 4 == 0,
                }
            })
            .collect();
        let expected: Vec<_> = changes.iter().map(|&c| oracle.apply(c)).collect();
        assert_eq!(graph.apply_batch(&changes).unwrap(), expected);
        oracle.verify(&graph);
    }
    let changes: Vec<_> = (0..96)
        .map(|i| EdgeChange {
            source: 8,
            edge: edge(9, 0, (i % 2) as u32),
            remove: i % 3 == 2,
        })
        .collect();
    let expected: Vec<_> = changes.iter().map(|&c| oracle.apply(c)).collect();
    assert_eq!(graph.apply_batch(&changes).unwrap(), expected);
    oracle.verify(&graph);
    let invalid = [EdgeChange {
        source: 0,
        edge: edge(0, 0, 7),
        remove: false,
    }; 64];
    let mut invalid = invalid.to_vec();
    invalid[63].edge.target = 320;
    assert_eq!(graph.apply_batch(&invalid), Err(Error::Bounds));
    oracle.verify(&graph);
}
