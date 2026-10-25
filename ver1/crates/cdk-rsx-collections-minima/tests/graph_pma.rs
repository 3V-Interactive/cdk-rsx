mod graph_support;
mod indexed_support;

use cdk_rsx_collections_minima::{
    Error, NodeBuffer, Storage, Workspace,
    graph::{Direction, EdgeKey, GraphEdge, GraphMut, GraphRead, pma::PackedGraph},
};
use indexed_support::{random, storage};
use std::collections::BTreeMap;

type Oracle = BTreeMap<(u64, u32, u64), u32>;

fn expected(
    oracle: &Oracle,
    vertex: u64,
    direction: Direction,
    relation: Option<u32>,
    after: Option<EdgeKey>,
) -> Vec<GraphEdge> {
    let mut result = Vec::new();
    for (&(source, label, target), &weight) in oracle {
        let neighbor = match direction {
            Direction::Outgoing if source == vertex => target,
            Direction::Incoming if target == vertex => source,
            _ => continue,
        };
        let edge = GraphEdge {
            target: neighbor,
            relation: label,
            weight,
        };
        if relation.is_none_or(|r| r == label) && after.is_none_or(|a| edge.key() > a) {
            result.push(edge);
        }
    }
    result.sort_unstable_by_key(|edge| edge.key());
    result
}

fn assert_pages(
    graph: &PackedGraph,
    storage: &dyn Storage,
    oracle: &Oracle,
    vertex: u64,
    direction: Direction,
    relation: Option<u32>,
    after: Option<EdgeKey>,
    page_size: usize,
    workspace: &mut Workspace<'_>,
) {
    let wanted = expected(oracle, vertex, direction, relation, after);
    let mut cursor = after;
    let mut output = vec![GraphEdge::default(); page_size];
    let mut got = Vec::new();
    loop {
        workspace.bytes_mut().fill(0xa5);
        let page = graph
            .neighbors_into(
                storage,
                vertex,
                direction,
                relation,
                cursor,
                &mut output,
                workspace,
            )
            .unwrap();
        assert!(page.written <= output.len());
        got.extend_from_slice(&output[..page.written]);
        assert_eq!(page.has_more, got.len() < wanted.len());
        if !page.has_more {
            break;
        }
        if page_size == 0 {
            break;
        }
        assert!(page.written > 0);
        cursor = Some(output[page.written - 1].key());
        assert!(got.len() <= wanted.len());
    }
    if page_size == 0 {
        assert!(got.is_empty());
    } else {
        assert_eq!(got, wanted);
    }
}

fn upsert(
    graph: &mut PackedGraph,
    storage: &mut dyn Storage,
    oracle: &mut Oracle,
    source: u64,
    edge: GraphEdge,
    workspace: &mut Workspace<'_>,
) {
    let old_revision = graph.revision();
    let previous = oracle.insert((source, edge.relation, edge.target), edge.weight);
    assert_eq!(
        graph.upsert(storage, source, edge, workspace).unwrap(),
        previous
    );
    assert_eq!(
        graph.revision(),
        old_revision + u64::from(previous != Some(edge.weight))
    );
    assert_eq!(graph.edge_count(), oracle.len() as u64);
}

fn remove(
    graph: &mut PackedGraph,
    storage: &mut dyn Storage,
    oracle: &mut Oracle,
    source: u64,
    key: EdgeKey,
    workspace: &mut Workspace<'_>,
) {
    let old_revision = graph.revision();
    let previous = oracle.remove(&(source, key.relation, key.target));
    assert_eq!(
        graph.remove(storage, source, key, workspace).unwrap(),
        previous
    );
    assert_eq!(
        graph.revision(),
        old_revision + u64::from(previous.is_some())
    );
    assert_eq!(graph.edge_count(), oracle.len() as u64);
}

#[test]
fn shared_mutable_graph_contract() {
    graph_support::exercise_mutable(|storage, vertices, reverse| {
        PackedGraph::new(storage, vertices, reverse)
    })
    .unwrap();
}

#[test]
fn provider_traffic_matrix() {
    graph_support::traffic_matrix("packed", |storage, vertices, reverse| {
        PackedGraph::new(storage, vertices, reverse)
    })
    .unwrap();
}

#[test]
fn zero_fields_growing_domain_and_rejections_precede_storage_changes() {
    let (mut storage, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PackedGraph::new(&mut storage, 0, true).unwrap();
    let zero = GraphEdge::default();
    assert_eq!(
        (
            graph.vertex_count(),
            graph.edge_count(),
            graph.revision(),
            graph.block_count()
        ),
        (0, 0, 0, 0)
    );
    counter.reset();
    assert!(matches!(
        graph.upsert(&mut storage, 0, zero, &mut workspace),
        Err(Error::Bounds)
    ));
    assert!(matches!(
        graph.edge(&storage, 0, zero.key(), &mut workspace),
        Err(Error::Bounds)
    ));
    assert!(matches!(
        graph.remove(&mut storage, 0, zero.key(), &mut workspace),
        Err(Error::Bounds)
    ));
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    graph
        .grow_vertices(&mut storage, 4, &mut workspace)
        .unwrap();
    assert_eq!(graph.revision(), 1);
    graph
        .grow_vertices(&mut storage, 4, &mut workspace)
        .unwrap();
    assert_eq!(graph.revision(), 1);
    assert!(
        graph
            .grow_vertices(&mut storage, 3, &mut workspace)
            .is_err()
    );
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    assert_eq!(
        graph.upsert(&mut storage, 0, zero, &mut workspace).unwrap(),
        None
    );
    assert_eq!(
        graph.edge(&storage, 0, zero.key(), &mut workspace).unwrap(),
        Some(0)
    );
    assert_eq!(graph.revision(), 2);
    counter.reset();
    assert_eq!(
        graph.upsert(&mut storage, 0, zero, &mut workspace).unwrap(),
        Some(0)
    );
    assert_eq!(
        graph
            .remove(&mut storage, 1, zero.key(), &mut workspace)
            .unwrap(),
        None
    );
    assert_eq!(graph.revision(), 2);
    assert!(counter.counts().writes.is_empty());
    counter.reset();
    for (source, target) in [(4, 0), (0, 4), (u64::MAX, u64::MAX)] {
        let edge = GraphEdge { target, ..zero };
        assert!(matches!(
            graph.upsert(&mut storage, source, edge, &mut workspace),
            Err(Error::Bounds)
        ));
        assert!(matches!(
            graph.remove(&mut storage, source, edge.key(), &mut workspace),
            Err(Error::Bounds)
        ));
        assert!(matches!(
            graph.edge(&storage, source, edge.key(), &mut workspace),
            Err(Error::Bounds)
        ));
    }
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    assert_eq!(
        graph
            .remove(&mut storage, 0, zero.key(), &mut workspace)
            .unwrap(),
        Some(0)
    );
    assert_eq!(
        (
            graph.edge_count(),
            graph.block_count(),
            graph.live_nodes(),
            graph.high_water_nodes()
        ),
        (0, 0, 0, 0)
    );
}

#[test]
fn small_vertices_share_pages_and_weight_changes_write_only_weights() {
    let (mut storage, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PackedGraph::new(&mut storage, 1000, true).unwrap();
    let mut oracle = Oracle::new();
    for source in 0..80 {
        upsert(
            &mut graph,
            &mut storage,
            &mut oracle,
            source,
            GraphEdge {
                target: 999 - source,
                relation: 0,
                weight: source as u32,
            },
            &mut workspace,
        );
    }
    assert_eq!(graph.live_nodes(), 2);
    assert_eq!(graph.block_count(), 1);
    counter.reset();
    assert_eq!(
        graph
            .edge(
                &storage,
                17,
                EdgeKey {
                    relation: 0,
                    target: 982
                },
                &mut workspace
            )
            .unwrap(),
        Some(17)
    );
    counter.counts().assert_node_reads(1);
    counter.reset();
    upsert(
        &mut graph,
        &mut storage,
        &mut oracle,
        17,
        GraphEdge {
            target: 982,
            relation: 0,
            weight: 0,
        },
        &mut workspace,
    );
    counter.counts().assert_node_reads(2);
    counter.counts().assert_record_writes(4, 2);
    assert_ne!(counter.counts().reads[0].0, counter.counts().reads[1].0);
    counter.reset();
    upsert(
        &mut graph,
        &mut storage,
        &mut oracle,
        17,
        GraphEdge {
            target: 982,
            relation: 0,
            weight: 0,
        },
        &mut workspace,
    );
    counter.counts().assert_node_reads(1);
    assert!(counter.counts().writes.is_empty());
    for direction in [Direction::Outgoing, Direction::Incoming] {
        for vertex in [0, 17, 80, 982, 999] {
            assert_pages(
                &graph,
                &storage,
                &oracle,
                vertex,
                direction,
                None,
                None,
                1,
                &mut workspace,
            );
        }
    }
}

#[test]
fn boundary_edits_use_saved_fences_without_rereading_directory_granules() {
    let (mut storage, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PackedGraph::new(&mut storage, 1000, false).unwrap();
    let mut oracle = Oracle::new();
    for source in 0..400 {
        upsert(
            &mut graph,
            &mut storage,
            &mut oracle,
            source,
            GraphEdge {
                target: source,
                relation: 0,
                weight: 0,
            },
            &mut workspace,
        );
    }
    counter.reset();
    let edge = GraphEdge {
        target: 400,
        relation: 0,
        weight: 0,
    };
    upsert(
        &mut graph,
        &mut storage,
        &mut oracle,
        400,
        edge,
        &mut workspace,
    );
    let counts = counter.counts();
    counts.assert_node_reads(2);
    assert_ne!(counts.reads[0].0, counts.reads[1].0);
    assert_eq!(
        counts
            .writes
            .iter()
            .map(|(_, bytes)| *bytes)
            .collect::<Vec<_>>(),
        [24, 4, 20]
    );
    counter.reset();
    remove(
        &mut graph,
        &mut storage,
        &mut oracle,
        400,
        edge.key(),
        &mut workspace,
    );
    let counts = counter.counts();
    counts.assert_node_reads(2);
    assert_ne!(counts.reads[0].0, counts.reads[1].0);
    assert_eq!(
        counts
            .writes
            .iter()
            .map(|(_, bytes)| *bytes)
            .collect::<Vec<_>>(),
        [4, 20]
    );
    for source in [0, 169, 255, 350, 399, 400] {
        assert_pages(
            &graph,
            &storage,
            &oracle,
            source,
            Direction::Outgoing,
            None,
            None,
            2,
            &mut workspace,
        );
    }
}

#[test]
fn deep_read_search_reuses_the_selected_leaf_without_mutation_path_traffic() {
    let entries: Vec<_> = (0..129)
        .flat_map(|source| {
            (0..3u32).flat_map(move |relation| {
                (u64::from(relation)..129).step_by(3).map(move |target| {
                    (
                        source,
                        GraphEdge {
                            target,
                            relation,
                            weight: (source * 257 + target) as u32,
                        },
                    )
                })
            })
        })
        .collect();
    let oracle: Oracle = entries
        .iter()
        .map(|&(source, edge)| ((source, edge.relation, edge.target), edge.weight))
        .collect();
    let (mut storage, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut reverse_order = vec![usize::MAX; entries.len()];
    let graph = PackedGraph::from_sorted(
        &mut storage,
        130,
        true,
        &entries,
        &mut reverse_order,
        &mut workspace,
    )
    .unwrap();
    // Both trees have 133 leaves, two directories and one root. The rows
    // around vertices 64/65 cross the first directory's final leaf.
    assert_eq!(graph.live_nodes(), 272);
    let assert_reads = |nodes| {
        let counts = counter.counts();
        counts.assert_node_reads(nodes);
        let mut addresses: Vec<_> = counts.reads.iter().map(|(at, _)| *at).collect();
        addresses.sort_unstable();
        addresses.dedup();
        assert_eq!(addresses.len(), nodes, "a read must not refetch its leaf");
        assert!(counts.writes.is_empty());
        assert_eq!(counts.grows, 0);
    };
    for (source, key, reads) in [
        (
            0,
            EdgeKey {
                relation: 0,
                target: 0,
            },
            3,
        ),
        (
            64,
            EdgeKey {
                relation: 1,
                target: 64,
            },
            3,
        ),
        (
            65,
            EdgeKey {
                relation: 1,
                target: 64,
            },
            3,
        ),
        (
            128,
            EdgeKey {
                relation: 2,
                target: 128,
            },
            3,
        ),
        (
            64,
            EdgeKey {
                relation: 1,
                target: 65,
            },
            3,
        ),
        (
            64,
            EdgeKey {
                relation: 7,
                target: 0,
            },
            3,
        ),
        (
            128,
            EdgeKey {
                relation: 7,
                target: 0,
            },
            1,
        ),
        (
            129,
            EdgeKey {
                relation: 0,
                target: 0,
            },
            1,
        ),
    ] {
        counter.reset();
        workspace.bytes_mut().fill(0xa5);
        assert_eq!(
            graph.edge(&storage, source, key, &mut workspace).unwrap(),
            oracle.get(&(source, key.relation, key.target)).copied()
        );
        assert_reads(reads);
    }
    for direction in [Direction::Outgoing, Direction::Incoming] {
        for (relation, after, capacity, reads) in [
            (None, None, 130, 4),
            (None, None, 0, 3),
            (Some(u32::MAX), None, 1, 3),
            (
                Some(1),
                Some(EdgeKey {
                    relation: 1,
                    target: 10,
                }),
                1,
                3,
            ),
            (
                Some(1),
                Some(EdgeKey {
                    relation: 1,
                    target: 11,
                }),
                1,
                3,
            ),
        ] {
            let wanted = expected(&oracle, 64, direction, relation, after);
            let mut output = vec![GraphEdge::default(); capacity];
            counter.reset();
            workspace.bytes_mut().fill(0xa5);
            let page = graph
                .neighbors_into(
                    &storage,
                    64,
                    direction,
                    relation,
                    after,
                    &mut output,
                    &mut workspace,
                )
                .unwrap();
            let written = wanted.len().min(capacity);
            assert_eq!(&output[..page.written], &wanted[..written]);
            assert_eq!(page.has_more, written < wanted.len());
            assert_reads(reads);
        }
        for vertex in [0, 64, 65, 128, 129] {
            for relation in [None, Some(1), Some(u32::MAX)] {
                for after in [
                    None,
                    Some(EdgeKey {
                        relation: 1,
                        target: 10,
                    }),
                    Some(EdgeKey {
                        relation: 1,
                        target: 11,
                    }),
                    Some(EdgeKey {
                        relation: 1,
                        target: u64::MAX,
                    }),
                ] {
                    for page_size in [0, 1, 127] {
                        assert_pages(
                            &graph,
                            &storage,
                            &oracle,
                            vertex,
                            direction,
                            relation,
                            after,
                            page_size,
                            &mut workspace,
                        );
                    }
                }
            }
        }
    }
    assert_eq!(graph.revision(), 0);
}

#[test]
fn randomized_mutations_labels_weights_anchors_and_exact_reverse_match_std_oracle() {
    let (mut storage, _) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PackedGraph::new(&mut storage, 769, true).unwrap();
    let mut oracle = Oracle::new();
    let mut seed = 0x8765_5432_aa76_bbee;
    for target in 0..769 {
        for label in 0..4 {
            upsert(
                &mut graph,
                &mut storage,
                &mut oracle,
                0,
                GraphEdge {
                    target,
                    relation: label,
                    weight: target as u32 % 17,
                },
                &mut workspace,
            );
        }
        upsert(
            &mut graph,
            &mut storage,
            &mut oracle,
            target,
            GraphEdge {
                target: (target + 1) % 769,
                relation: 0,
                weight: 0,
            },
            &mut workspace,
        );
    }
    for iteration in 0..12_000 {
        let source = random(&mut seed) % 769;
        let target = random(&mut seed) % 769;
        let relation = (random(&mut seed) % 5) as u32;
        let key = EdgeKey { relation, target };
        match random(&mut seed) % 5 {
            0 | 1 => remove(
                &mut graph,
                &mut storage,
                &mut oracle,
                source,
                key,
                &mut workspace,
            ),
            _ => {
                let weight = if iteration % 7 == 0 {
                    0
                } else {
                    random(&mut seed) as u32
                };
                let edge = GraphEdge {
                    target,
                    relation,
                    weight,
                };
                upsert(
                    &mut graph,
                    &mut storage,
                    &mut oracle,
                    source,
                    edge,
                    &mut workspace,
                );
                if iteration % 23 == 0 {
                    upsert(
                        &mut graph,
                        &mut storage,
                        &mut oracle,
                        source,
                        edge,
                        &mut workspace,
                    );
                }
            }
        }
        if iteration % 211 == 0 {
            for direction in [Direction::Outgoing, Direction::Incoming] {
                for vertex in [0, source, target, random(&mut seed) % 769] {
                    for relation in [None, Some(0), Some(3), Some(u32::MAX)] {
                        assert_pages(
                            &graph,
                            &storage,
                            &oracle,
                            vertex,
                            direction,
                            relation,
                            None,
                            7,
                            &mut workspace,
                        );
                    }
                }
            }
        }
    }
    for direction in [Direction::Outgoing, Direction::Incoming] {
        for vertex in 0..769 {
            assert_pages(
                &graph,
                &storage,
                &oracle,
                vertex,
                direction,
                None,
                None,
                53,
                &mut workspace,
            );
        }
        for relation in [None, Some(0), Some(3)] {
            for after in [
                None,
                Some(EdgeKey {
                    relation: 0,
                    target: 0,
                }),
                Some(EdgeKey {
                    relation: 0,
                    target: u64::MAX,
                }),
                Some(EdgeKey {
                    relation: 1,
                    target: 311,
                }),
                Some(EdgeKey {
                    relation: u32::MAX,
                    target: u64::MAX,
                }),
            ] {
                for page_size in [0, 1, 19, 200] {
                    assert_pages(
                        &graph,
                        &storage,
                        &oracle,
                        0,
                        direction,
                        relation,
                        after,
                        page_size,
                        &mut workspace,
                    );
                }
            }
        }
    }
    for (&(source, relation, target), &weight) in &oracle {
        assert_eq!(
            graph
                .edge(
                    &storage,
                    source,
                    EdgeKey { relation, target },
                    &mut workspace
                )
                .unwrap(),
            Some(weight)
        );
    }
}

#[test]
fn multilevel_splits_sibling_redistribution_merges_root_collapse_and_node_reuse() {
    let (mut storage, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PackedGraph::new(&mut storage, 30_000, false).unwrap();
    let mut oracle = Oracle::new();
    for target in 0..22_000 {
        upsert(
            &mut graph,
            &mut storage,
            &mut oracle,
            0,
            GraphEdge {
                target,
                relation: 0,
                weight: target as u32,
            },
            &mut workspace,
        );
    }
    counter.reset();
    assert_eq!(
        graph
            .edge(
                &storage,
                0,
                EdgeKey {
                    relation: 0,
                    target: 13_005
                },
                &mut workspace
            )
            .unwrap(),
        Some(13_005)
    );
    counter.counts().assert_node_reads(3);
    assert_pages(
        &graph,
        &storage,
        &oracle,
        0,
        Direction::Outgoing,
        None,
        None,
        101,
        &mut workspace,
    );
    let high_water = graph.high_water_nodes();
    for target in (0..22_000).step_by(2) {
        remove(
            &mut graph,
            &mut storage,
            &mut oracle,
            0,
            EdgeKey {
                relation: 0,
                target,
            },
            &mut workspace,
        );
    }
    for target in (1..22_000).step_by(2).take(7000) {
        remove(
            &mut graph,
            &mut storage,
            &mut oracle,
            0,
            EdgeKey {
                relation: 0,
                target,
            },
            &mut workspace,
        );
    }
    assert!(graph.live_nodes() * 2 < high_water);
    assert_pages(
        &graph,
        &storage,
        &oracle,
        0,
        Direction::Outgoing,
        None,
        None,
        89,
        &mut workspace,
    );
    for target in 22_000..25_000 {
        upsert(
            &mut graph,
            &mut storage,
            &mut oracle,
            1,
            GraphEdge {
                target,
                relation: u32::MAX,
                weight: 0,
            },
            &mut workspace,
        );
    }
    assert_eq!(graph.high_water_nodes(), high_water);
    let mut remaining: Vec<_> = oracle.keys().copied().collect();
    let mut seed = 0x1234_5678_9654_3210;
    for index in (1..remaining.len()).rev() {
        remaining.swap(index, random(&mut seed) as usize % (index + 1));
    }
    for (source, relation, target) in remaining {
        remove(
            &mut graph,
            &mut storage,
            &mut oracle,
            source,
            EdgeKey { relation, target },
            &mut workspace,
        );
    }
    assert!(oracle.is_empty());
    assert_eq!(
        (
            graph.edge_count(),
            graph.live_nodes(),
            graph.high_water_nodes(),
            graph.block_count()
        ),
        (0, 0, 0, 0)
    );
    upsert(
        &mut graph,
        &mut storage,
        &mut oracle,
        29_999,
        GraphEdge::default(),
        &mut workspace,
    );
    assert_eq!(graph.live_nodes(), 1);
    assert_pages(
        &graph,
        &storage,
        &oracle,
        29_999,
        Direction::Outgoing,
        None,
        None,
        2,
        &mut workspace,
    );
}

#[test]
fn storage_ownership_optional_reverse_and_drop_return_only_owned_blocks() {
    let (mut storage, counter) = storage();
    let (mut foreign, _) = indexed_support::storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PackedGraph::new(&mut storage, 3000, false).unwrap();
    assert!(
        graph
            .edge(
                &foreign,
                0,
                EdgeKey {
                    relation: 0,
                    target: 0
                },
                &mut workspace
            )
            .is_err()
    );
    assert!(
        graph
            .grow_vertices(&mut foreign, 3000, &mut workspace)
            .is_err()
    );
    assert!(
        graph
            .upsert(&mut foreign, 0, GraphEdge::default(), &mut workspace)
            .is_err()
    );
    assert!(
        graph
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
    for target in 0..2000 {
        graph
            .upsert(
                &mut storage,
                0,
                GraphEdge {
                    target,
                    relation: 0,
                    weight: 0,
                },
                &mut workspace,
            )
            .unwrap();
    }
    assert!(graph.block_count() > 1);
    counter.reset();
    drop(graph);
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    let mut replacement = PackedGraph::new(&mut storage, 3000, false).unwrap();
    for target in 0..2000 {
        replacement
            .upsert(
                &mut storage,
                0,
                GraphEdge {
                    target,
                    relation: 0,
                    weight: 0,
                },
                &mut workspace,
            )
            .unwrap();
    }
    assert_eq!(counter.counts().grows, 0);
    assert_eq!(replacement.edge_count(), 2000);
}

#[test]
fn sorted_bulk_construction_balances_levels_and_remains_mutable() {
    for count in [0, 1, 126, 127, 169, 170, 16_002, 16_003] {
        let entries: Vec<_> = (0..count)
            .map(|index| {
                (
                    index as u64 / 777,
                    GraphEdge {
                        target: index as u64 % 259,
                        relation: (index / 259 % 3) as u32,
                        weight: if index % 11 == 0 { 0 } else { !(index as u32) },
                    },
                )
            })
            .collect();
        for reverse in [false, true] {
            let (mut storage, counter) = storage();
            let mut buffer = NodeBuffer::new();
            let mut workspace = buffer.workspace();
            let mut reverse_order = vec![usize::MAX; if reverse { count } else { 0 }];
            counter.reset();
            let mut graph = PackedGraph::from_sorted(
                &mut storage,
                1024,
                reverse,
                &entries,
                &mut reverse_order,
                &mut workspace,
            )
            .unwrap();
            assert!(
                counter.counts().reads.is_empty(),
                "bulk build must derive child maxima from input"
            );
            assert_eq!(counter.counts().writes.len() as u64, graph.live_nodes());
            assert_eq!(graph.edge_count(), count as u64);
            assert_eq!(graph.revision(), 0);
            let mut oracle: Oracle = entries
                .iter()
                .map(|&(source, edge)| ((source, edge.relation, edge.target), edge.weight))
                .collect();
            for direction in [Direction::Outgoing, Direction::Incoming] {
                if direction == Direction::Incoming && !reverse {
                    continue;
                }
                for vertex in [0, 1, 20, 258, 1023] {
                    for relation in [None, Some(1)] {
                        assert_pages(
                            &graph,
                            &storage,
                            &oracle,
                            vertex,
                            direction,
                            relation,
                            None,
                            31,
                            &mut workspace,
                        );
                    }
                }
            }
            for &(source, edge) in entries.iter().step_by(191) {
                assert_eq!(
                    graph
                        .edge(&storage, source, edge.key(), &mut workspace)
                        .unwrap(),
                    Some(edge.weight)
                );
                upsert(
                    &mut graph,
                    &mut storage,
                    &mut oracle,
                    source,
                    edge,
                    &mut workspace,
                );
            }
            assert_eq!(graph.revision(), 0);
            if count == 16_003 {
                // Removing a full initial vertex crosses multiple leaf
                // boundaries in a tree whose directories were built in bulk.
                for &(source, edge) in entries.iter().take(777) {
                    remove(
                        &mut graph,
                        &mut storage,
                        &mut oracle,
                        source,
                        edge.key(),
                        &mut workspace,
                    );
                }
                for target in 300..1000 {
                    upsert(
                        &mut graph,
                        &mut storage,
                        &mut oracle,
                        23,
                        GraphEdge {
                            target,
                            relation: u32::MAX,
                            weight: 0,
                        },
                        &mut workspace,
                    );
                }
                let mut seed = 0xcafe_9876_8765_4321;
                for _ in 0..1024 {
                    let source = random(&mut seed) % 24;
                    let target = random(&mut seed) % 259;
                    let relation = (random(&mut seed) % 3) as u32;
                    if random(&mut seed) % 3 == 0 {
                        remove(
                            &mut graph,
                            &mut storage,
                            &mut oracle,
                            source,
                            EdgeKey { relation, target },
                            &mut workspace,
                        );
                    } else {
                        upsert(
                            &mut graph,
                            &mut storage,
                            &mut oracle,
                            source,
                            GraphEdge {
                                target,
                                relation,
                                weight: random(&mut seed) as u32,
                            },
                            &mut workspace,
                        );
                    }
                }
                for direction in [Direction::Outgoing, Direction::Incoming] {
                    if direction == Direction::Incoming && !reverse {
                        continue;
                    }
                    for vertex in [0, 1, 20, 23, 258, 300, 999, 1023] {
                        assert_pages(
                            &graph,
                            &storage,
                            &oracle,
                            vertex,
                            direction,
                            None,
                            None,
                            37,
                            &mut workspace,
                        );
                    }
                }
            }
            let revision = graph.revision();
            graph
                .grow_vertices(&mut storage, 2048, &mut workspace)
                .unwrap();
            assert_eq!(graph.revision(), revision + 1);
            upsert(
                &mut graph,
                &mut storage,
                &mut oracle,
                2047,
                GraphEdge {
                    target: 2047,
                    relation: u32::MAX,
                    weight: u32::MAX,
                },
                &mut workspace,
            );
            assert_pages(
                &graph,
                &storage,
                &oracle,
                2047,
                Direction::Outgoing,
                None,
                None,
                2,
                &mut workspace,
            );
            if reverse {
                assert_pages(
                    &graph,
                    &storage,
                    &oracle,
                    2047,
                    Direction::Incoming,
                    None,
                    None,
                    2,
                    &mut workspace,
                );
            }
        }
    }
}

#[test]
fn bulk_rejections_do_not_allocate_stable_storage_or_modify_scratch() {
    let (mut storage, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let first = (
        0,
        GraphEdge {
            target: 0,
            relation: 0,
            weight: 0,
        },
    );
    let second = (
        0,
        GraphEdge {
            target: 1,
            relation: 0,
            weight: 0,
        },
    );
    let invalid_inputs = [
        vec![second, first],
        vec![
            first,
            (
                0,
                GraphEdge {
                    weight: u32::MAX,
                    ..first.1
                },
            ),
        ],
        vec![(16, first.1)],
        vec![(
            0,
            GraphEdge {
                target: 16,
                ..first.1
            },
        )],
    ];
    counter.reset();
    for input in invalid_inputs {
        let mut permutation = vec![usize::MAX; input.len()];
        assert!(
            PackedGraph::from_sorted(
                &mut storage,
                16,
                true,
                &input,
                &mut permutation,
                &mut workspace
            )
            .is_err()
        );
        assert!(permutation.iter().all(|&slot| slot == usize::MAX));
    }
    assert!(
        PackedGraph::from_sorted(&mut storage, 16, true, &[first], &mut [], &mut workspace)
            .is_err()
    );
    assert!(
        PackedGraph::from_sorted(
            &mut storage,
            16,
            false,
            &[first],
            &mut [usize::MAX],
            &mut workspace
        )
        .is_err()
    );
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    assert_eq!(counter.counts().grows, 0);
    assert_eq!(storage.root().allocated_blocks(), 0);
}

#[test]
fn separate_bulk_provider_row_includes_explicit_reverse_preparation_scratch() {
    let count = 6000;
    let entries: Vec<_> = (0..count)
        .map(|index| {
            (
                index as u64 / 777,
                GraphEdge {
                    target: index as u64 % 259,
                    relation: (index / 259 % 3) as u32,
                    weight: index as u32,
                },
            )
        })
        .collect();
    let (mut storage, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut reverse_order = vec![usize::MAX; entries.len()];
    counter.reset();
    let graph = PackedGraph::from_sorted(
        &mut storage,
        1024,
        true,
        &entries,
        &mut reverse_order,
        &mut workspace,
    )
    .unwrap();
    let counts = counter.counts();
    assert!(counts.reads.is_empty());
    println!(
        "PACKED_BULK {{\"edges\":{},\"blocks\":{},\"nodes\":{},\"reads\":{},\"read_bytes\":{},\"writes\":{},\"write_bytes\":{},\"caller_input_bytes\":{},\"caller_reverse_scratch_bytes\":{},\"workspace_bytes\":4096}}",
        graph.edge_count(),
        graph.block_count(),
        graph.live_nodes(),
        counts.reads.len(),
        counts.read_bytes(),
        counts.writes.len(),
        counts.write_bytes(),
        entries.len() * core::mem::size_of::<(u64, GraphEdge)>(),
        reverse_order.len() * core::mem::size_of::<usize>()
    );
}
