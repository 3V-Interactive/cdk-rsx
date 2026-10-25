use cdk_rsx_graph_nyxus::{Direction, EdgeChange, EdgeKey, GraphEdge, NyxusGraph};
use std::collections::BTreeMap;

fn edge(target: u64, relation: u32, weight: u32) -> GraphEdge {
    GraphEdge {
        target,
        relation,
        weight,
    }
}

fn check_row(graph: &NyxusGraph, user: u64, direction: Direction, truth: &[GraphEdge]) {
    for relation in [None, Some(0), Some(1), Some(2), Some(3), Some(u32::MAX)] {
        let mut anchors = vec![None];
        for r in [0, 1, 2, 3, u32::MAX] {
            for target in [
                0,
                1,
                511,
                512,
                513,
                1023,
                1024,
                1025,
                3071,
                4095,
                65_535,
                65_536,
                u64::MAX,
            ] {
                anchors.push(Some(EdgeKey {
                    relation: r,
                    target,
                }));
            }
        }
        for anchor in anchors {
            let want: Vec<_> = truth
                .iter()
                .copied()
                .filter(|e| {
                    relation.is_none_or(|r| e.relation == r) && anchor.is_none_or(|a| e.key() > a)
                })
                .collect();
            let mut iter = graph.neighbors(user, direction, relation, anchor).unwrap();
            assert_eq!(iter.len(), want.len());
            assert_eq!(iter.size_hint(), (want.len(), Some(want.len())));
            for (i, e) in want.iter().enumerate() {
                assert_eq!(iter.next(), Some(*e));
                assert_eq!(iter.len(), want.len() - i - 1);
            }
            assert_eq!(iter.next(), None);
            assert_eq!(iter.next(), None);
            assert_eq!(iter.len(), 0);
            assert_eq!(
                graph
                    .neighbors(user, direction, relation, anchor)
                    .unwrap()
                    .count(),
                want.len()
            );
            for capacity in [0, 1, 17, 50, 513, 1024] {
                let mut output = vec![GraphEdge::default(); capacity];
                let result = graph
                    .neighbors_into(user, direction, relation, anchor, &mut output)
                    .unwrap();
                let written = want.len().min(capacity);
                assert_eq!(result.written, written);
                assert_eq!(result.has_more, want.len() > written);
                assert_eq!(&output[..written], &want[..written]);
            }
        }
    }
}

fn projection(
    edges: &BTreeMap<(u64, u32, u64), u32>,
    user: u64,
    direction: Direction,
) -> Vec<GraphEdge> {
    let mut result: Vec<_> = edges
        .iter()
        .filter_map(|(&(source, relation, target), &weight)| match direction {
            Direction::Outgoing if source == user => Some(edge(target, relation, weight)),
            Direction::Incoming if target == user => Some(edge(source, relation, weight)),
            _ => None,
        })
        .collect();
    result.sort_unstable_by_key(|e| e.key());
    result
}

#[test]
fn high_degree_mutations_and_demotion_preserve_exact_generic_edges_and_reverse() {
    let mut graph = NyxusGraph::new(4097, true).unwrap();
    let mut oracle = BTreeMap::new();
    let mut revision = 0;
    // Interleaved insertion forces interior leaf splits; this is not a
    // single-relation append-only fixture. Includes zero weights and self loops.
    for i in 0..4097 {
        let target = (i * 2053) % 4097;
        let relation = [0, 1, u32::MAX][i as usize % 3];
        let weight = i as u32;
        graph.upsert(0, edge(target, relation, weight)).unwrap();
        oracle.insert((0, relation, target), weight);
        revision += 1;
    }
    check_row(
        &graph,
        0,
        Direction::Outgoing,
        &projection(&oracle, 0, Direction::Outgoing),
    );
    assert_eq!(graph.edge_count(), oracle.len() as u64);
    assert_eq!(graph.revision(), revision);

    let mut changes = Vec::new();
    for i in 0..768 {
        let target = (i * 97) % 4097;
        let relation = [0, 1, u32::MAX][i as usize % 3];
        // Repeated identities observe each intermediate transition, including
        // delete/reinsert and equal/no-op values, across grouped reverse writes.
        for remove in [false, false, true, true, false] {
            changes.push(EdgeChange {
                source: 0,
                edge: edge(target, relation, i as u32),
                remove,
            });
        }
    }
    let previous: Vec<_> = changes
        .iter()
        .map(|change| {
            let key = (change.source, change.edge.relation, change.edge.target);
            let old = oracle.get(&key).copied();
            let new = if change.remove {
                None
            } else {
                Some(change.edge.weight)
            };
            if old != new {
                revision += 1;
            }
            if let Some(weight) = new {
                oracle.insert(key, weight);
            } else {
                oracle.remove(&key);
            }
            old
        })
        .collect();
    assert_eq!(graph.apply_batch(&changes).unwrap(), previous);
    assert_eq!(graph.edge_count(), oracle.len() as u64);
    assert_eq!(graph.revision(), revision);
    check_row(
        &graph,
        0,
        Direction::Outgoing,
        &projection(&oracle, 0, Direction::Outgoing),
    );
    for target in [0, 1, 511, 512, 1024, 4096] {
        check_row(
            &graph,
            target,
            Direction::Incoming,
            &projection(&oracle, target, Direction::Incoming),
        );
    }

    // Remove alternate ends so merges, max-key changes and the final small row
    // are exercised, rather than always shrinking one tail.
    let keys: Vec<_> = oracle.keys().copied().collect();
    let mut order = Vec::with_capacity(keys.len());
    let (mut low, mut high) = (0, keys.len());
    while low < high {
        order.push(keys[low]);
        low += 1;
        if low < high {
            high -= 1;
            order.push(keys[high]);
        }
    }
    for (index, &(source, relation, target)) in order.iter().enumerate() {
        let old = oracle.remove(&(source, relation, target));
        assert_eq!(
            graph.remove(source, EdgeKey { relation, target }).unwrap(),
            old
        );
        revision += 1;
        if [255, 256, 511, 512].contains(&oracle.len()) || index + 1 == order.len() {
            assert_eq!(graph.edge_count(), oracle.len() as u64);
            assert_eq!(graph.revision(), revision);
            check_row(
                &graph,
                0,
                Direction::Outgoing,
                &projection(&oracle, 0, Direction::Outgoing),
            );
        }
    }
    assert_eq!(graph.edge_count(), 0);
    assert_eq!(
        graph
            .neighbors(0, Direction::Outgoing, None, None)
            .unwrap()
            .len(),
        0
    );
    assert_eq!(graph.upsert(0, edge(0, u32::MAX, 0)).unwrap(), None);
    assert_eq!(graph.upsert(0, edge(0, u32::MAX, 0)).unwrap(), Some(0));
    assert_eq!(graph.revision(), revision + 1);
    assert_eq!(
        graph
            .neighbors(0, Direction::Incoming, None, None)
            .unwrap()
            .collect::<Vec<_>>(),
        vec![edge(0, u32::MAX, 0)]
    );
}

#[test]
fn hub_reverse_seed_batches_paginate_real_large_ids_and_reject_before_writes() {
    let mut graph = NyxusGraph::new(70_001, true).unwrap();
    let mut oracle = BTreeMap::new();
    for chunk in (65_000..70_001).collect::<Vec<_>>().chunks(500) {
        let changes: Vec<_> = chunk
            .iter()
            .map(|&source| EdgeChange {
                source,
                edge: edge(0, 1, (source % 7) as u32),
                remove: false,
            })
            .collect();
        assert_eq!(
            graph.apply_batch(&changes).unwrap(),
            vec![None; changes.len()]
        );
        for change in changes {
            oracle.insert((change.source, 1, 0), change.edge.weight);
        }
    }
    let expected = projection(&oracle, 0, Direction::Incoming);
    check_row(&graph, 0, Direction::Incoming, &expected);
    let mut paged = Vec::new();
    let mut anchor = None;
    loop {
        let mut output = [GraphEdge::default(); 50];
        let page = graph
            .neighbors_into(0, Direction::Incoming, Some(1), anchor, &mut output)
            .unwrap();
        paged.extend_from_slice(&output[..page.written]);
        if !page.has_more {
            break;
        }
        anchor = output[..page.written].last().map(|e| e.key());
    }
    assert_eq!(paged, expected);
    assert!(paged.iter().any(|e| e.target == 65_536));
    let old_revision = graph.revision();
    let mut invalid = vec![
        EdgeChange {
            source: 65_536,
            edge: edge(0, 1, 999),
            remove: false
        };
        64
    ];
    invalid[63].edge.target = 70_001;
    assert_eq!(
        graph.apply_batch(&invalid),
        Err(cdk_rsx_graph_nyxus::Error::Bounds)
    );
    assert_eq!(graph.revision(), old_revision);
    assert_eq!(
        graph
            .neighbors(0, Direction::Incoming, None, None)
            .unwrap()
            .collect::<Vec<_>>(),
        expected
    );
    graph.grow_vertices(70_004).unwrap();
    assert_eq!(graph.revision(), old_revision + 1);
    assert_eq!(
        graph
            .neighbors(0, Direction::Incoming, None, None)
            .unwrap()
            .len(),
        expected.len()
    );
}

#[test]
fn one_grouped_batch_can_empty_and_repopulate_a_large_row_with_new_relations() {
    for incoming in [false, true] {
        let mut graph = NyxusGraph::new(2049, true).unwrap();
        let change = |id, relation, remove| EdgeChange {
            source: if incoming { id } else { 0 },
            edge: edge(if incoming { 0 } else { id }, relation, id as u32),
            remove,
        };
        let initial: Vec<_> = (0..1025).map(|id| change(id, 0, false)).collect();
        assert_eq!(
            graph.apply_batch(&initial).unwrap(),
            vec![None; initial.len()]
        );
        let updates: Vec<_> = (0..1025)
            .map(|id| change(id, 0, true))
            .chain((0..1537).map(|id| change(id, u32::MAX, false)))
            .collect();
        let previous: Vec<_> = (0..1025)
            .map(|id| Some(id as u32))
            .chain((0..1537).map(|_| None))
            .collect();
        assert_eq!(graph.apply_batch(&updates).unwrap(), previous);
        assert_eq!(graph.edge_count(), 1537);
        assert_eq!(graph.revision(), (1025 + 1025 + 1537) as u64);
        let expected: Vec<_> = (0..1537).map(|id| edge(id, u32::MAX, id as u32)).collect();
        check_row(
            &graph,
            0,
            if incoming {
                Direction::Incoming
            } else {
                Direction::Outgoing
            },
            &expected,
        );
        assert_eq!(
            graph
                .edge(
                    0,
                    EdgeKey {
                        relation: 0,
                        target: 0
                    }
                )
                .unwrap(),
            None
        );
        assert_eq!(
            graph
                .edge(
                    0,
                    EdgeKey {
                        relation: u32::MAX,
                        target: 0
                    }
                )
                .unwrap(),
            Some(0)
        );
    }
}
