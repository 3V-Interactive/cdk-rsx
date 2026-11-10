use super::{GraphDiagnostics, Reduction, TraversalScratch, edge_checksum};
use cdk_rsx_graph_nyxus::{Direction, EdgeChange, GraphEdge, NyxusGraph};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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
}
impl Oracle {
    fn apply(&mut self, change: EdgeChange) -> Option<u32> {
        let key = (change.source, change.edge.relation, change.edge.target);
        if change.remove {
            self.edges.remove(&key)
        } else {
            self.edges.insert(key, change.edge.weight)
        }
    }
    fn neighbors(&self, vertex: u64, incoming: bool, relation: Option<u32>) -> Vec<GraphEdge> {
        let mut out: Vec<_> = self
            .edges
            .iter()
            .filter_map(|(&(source, label, target), &weight)| {
                if relation.is_some_and(|wanted| wanted != label) {
                    return None;
                }
                if (!incoming && source == vertex) || (incoming && target == vertex) {
                    Some(edge(if incoming { source } else { target }, label, weight))
                } else {
                    None
                }
            })
            .collect();
        out.sort_by_key(|edge| edge.key());
        out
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
                        let mut expected = Reduction::default();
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
