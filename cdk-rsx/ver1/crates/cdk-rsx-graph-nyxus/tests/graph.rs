use cdk_rsx_graph_nyxus::{Direction, EdgeChange, EdgeKey, Error, GraphEdge, NyxusGraph};
use std::collections::BTreeMap;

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
    const DIAGNOSTICS: cdk_rsx_memory_abi::PhysicalDiagnostics =
        cdk_rsx_memory_abi::physical_diagnostics::<NyxusGraph>();
    DIAGNOSTICS.visit(|name, _, _| {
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
