mod graph_support;

use cdk_rsx_collections_minima::{
    NodeBuffer, Result,
    graph::{Direction, EdgeKey, GraphEdge, GraphMut, GraphRead, pages::PagedGraph},
};
use graph_support::{Oracle, neighbors, storage};

#[test]
fn shared_mutation_oracle() -> Result<()> {
    graph_support::exercise_mutable(PagedGraph::new)
}

#[test]
fn initial_provider_traffic_matrix() -> Result<()> {
    graph_support::traffic_matrix("paged", PagedGraph::new)
}

#[test]
fn sparse_radix_directory_covers_u64_ids_and_grows_without_relocation() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PagedGraph::new(&mut arena, 0, true)?;
    assert_eq!(graph.block_count(), 0);
    graph.grow_vertices(&mut arena, u64::MAX, &mut workspace)?;
    assert_eq!(graph.block_count(), 0);
    assert_eq!(graph.revision(), 1);
    let vertices = [0, 127, 128, 65_535, 65_536, 1 << 60, u64::MAX - 2];
    for vertex in vertices {
        assert_eq!(
            graph.upsert(
                &mut arena,
                vertex,
                GraphEdge {
                    target: vertex,
                    relation: 0,
                    weight: 0
                },
                &mut workspace
            )?,
            None
        );
    }
    for vertex in vertices {
        assert_eq!(
            graph.edge(
                &arena,
                vertex,
                EdgeKey {
                    target: vertex,
                    relation: 0
                },
                &mut workspace
            )?,
            Some(0)
        );
        for direction in [Direction::Outgoing, Direction::Incoming] {
            assert_eq!(
                neighbors(
                    &graph,
                    &arena,
                    vertex,
                    direction,
                    None,
                    None,
                    &mut workspace
                )?,
                vec![GraphEdge {
                    target: vertex,
                    relation: 0,
                    weight: 0
                }]
            );
        }
    }
    assert_eq!(graph.edge_count(), vertices.len() as u64);
    assert!(
        graph.block_count() < 16,
        "sparse high IDs must not allocate their dense prefix"
    );
    counter.reset();
    let revision = graph.revision();
    graph.grow_vertices(&mut arena, u64::MAX, &mut workspace)?;
    assert!(
        graph
            .grow_vertices(&mut arena, u64::MAX - 1, &mut workspace)
            .is_err()
    );
    assert_eq!(graph.revision(), revision);
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    Ok(())
}

#[test]
fn degree_one_vertices_share_directory_pages_and_noops_write_nothing() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PagedGraph::new(&mut arena, 1024, true)?;
    for source in 0..1024 {
        graph.upsert(
            &mut arena,
            source,
            GraphEdge {
                target: (source + 1) % 1024,
                relation: 0,
                weight: 0,
            },
            &mut workspace,
        )?;
    }
    assert_eq!(graph.block_count(), 2);
    assert_eq!(graph.edge_count(), 1024);
    let revision = graph.revision();
    counter.reset();
    assert_eq!(
        graph.upsert(
            &mut arena,
            0,
            GraphEdge {
                target: 1,
                relation: 0,
                weight: 0
            },
            &mut workspace
        )?,
        Some(0)
    );
    assert_eq!(
        graph.remove(
            &mut arena,
            0,
            EdgeKey {
                target: 2,
                relation: 0
            },
            &mut workspace
        )?,
        None
    );
    assert_eq!(graph.revision(), revision);
    assert!(counter.counts().writes.is_empty());
    assert_eq!(counter.counts().grows, 0);
    counter.reset();
    graph.grow_vertices(&mut arena, 1 << 50, &mut workspace)?;
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    assert_eq!(graph.block_count(), 2);
    assert_eq!(graph.revision(), revision + 1);
    assert_eq!(
        graph.edge(
            &arena,
            1023,
            EdgeKey {
                target: 0,
                relation: 0
            },
            &mut workspace
        )?,
        Some(0)
    );
    counter.reset();
    assert_eq!(
        graph.upsert(
            &mut arena,
            0,
            GraphEdge {
                target: 1,
                relation: 0,
                weight: 77
            },
            &mut workspace
        )?,
        Some(0)
    );
    let replaced = counter.counts();
    assert_eq!(replaced.writes.len(), 2);
    assert_eq!(replaced.write_bytes(), 8);
    assert!(replaced.writes.iter().all(|(_, len)| *len == 4));
    assert_eq!(
        neighbors(
            &graph,
            &arena,
            1,
            Direction::Incoming,
            Some(0),
            None,
            &mut workspace
        )?,
        vec![GraphEdge {
            target: 0,
            relation: 0,
            weight: 77
        }]
    );
    Ok(())
}

#[test]
fn slabs_promote_split_merge_and_demote_with_exact_reverse() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PagedGraph::new(&mut arena, 257, true)?;
    let mut expected = Oracle::default();
    for index in (0..900u64).rev() {
        let edge = GraphEdge {
            target: index % 257,
            relation: (index / 257) as u32,
            weight: (index % 31) as u32,
        };
        assert_eq!(
            graph.upsert(&mut arena, 0, edge, &mut workspace)?,
            expected.upsert(0, edge)
        );
    }
    graph_support::assert_graph(&graph, &arena, &expected, &mut workspace)?;
    let populated_blocks = graph.block_count();
    for index in 0..900u64 {
        let key = EdgeKey {
            target: index % 257,
            relation: (index / 257) as u32,
        };
        assert_eq!(
            graph.remove(&mut arena, 0, key, &mut workspace)?,
            expected.remove(0, key)
        );
        if [771, 803, 804, 867, 891, 896, 898, 899].contains(&index) {
            graph_support::assert_graph(&graph, &arena, &expected, &mut workspace)?;
        }
    }
    assert_eq!(graph.edge_count(), 0);
    counter.reset();
    for index in 0..900u64 {
        let edge = GraphEdge {
            target: index % 257,
            relation: (index / 257) as u32,
            weight: 0,
        };
        graph.upsert(&mut arena, 0, edge, &mut workspace)?;
        expected.upsert(0, edge);
    }
    assert_eq!(
        counter.counts().grows,
        0,
        "retired payload pages and slab slots must be reused"
    );
    assert_eq!(graph.block_count(), populated_blocks);
    graph_support::assert_graph(&graph, &arena, &expected, &mut workspace)
}

#[test]
fn three_level_hub_has_bounded_point_work_and_survives_permuted_deletion() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PagedGraph::new(&mut arena, 1024, false)?;
    let mut expected = Oracle::default();
    let edge = |index: u64| GraphEdge {
        target: index % 1024,
        relation: (index / 1024) as u32,
        weight: (index % 97) as u32,
    };
    for index in 0..30_000u64 {
        let value = edge(index);
        graph.upsert(&mut arena, 0, value, &mut workspace)?;
        expected.upsert(0, value);
    }
    let full = neighbors(
        &graph,
        &arena,
        0,
        Direction::Outgoing,
        None,
        None,
        &mut workspace,
    )?;
    assert_eq!(full, expected.neighbors(0, Direction::Outgoing, None, None));
    counter.reset();
    assert_eq!(
        graph.edge(&arena, 0, edge(27_411).key(), &mut workspace)?,
        Some(edge(27_411).weight)
    );
    let lookup = counter.counts();
    assert_eq!(
        lookup.reads.len(),
        4,
        "directory plus three tree levels: {lookup:?}"
    );
    assert_eq!(lookup.read_bytes(), 32 + 3 * 4096);
    assert!(lookup.writes.is_empty());
    counter.reset();
    let changed = GraphEdge {
        weight: 999,
        ..edge(27_411)
    };
    assert_eq!(
        graph.upsert(&mut arena, 0, changed, &mut workspace)?,
        Some(edge(27_411).weight)
    );
    expected.upsert(0, changed);
    let update = counter.counts();
    assert_eq!(update.reads.len(), 4);
    assert_eq!(update.write_bytes(), 4);
    let mut page = [GraphEdge::default(); 5];
    counter.reset();
    let anchor = EdgeKey {
        relation: 27,
        target: 401,
    };
    let progress = graph.neighbors_into(
        &arena,
        0,
        Direction::Outgoing,
        Some(27),
        Some(anchor),
        &mut page,
        &mut workspace,
    )?;
    assert_eq!(
        &page[..progress.written],
        &expected.neighbors(0, Direction::Outgoing, Some(27), Some(anchor))[..progress.written]
    );
    assert!(progress.has_more);
    assert!(counter.counts().reads.len() <= 5);
    println!(
        "pages hub lookup reads={} bytes={} update reads={} write_bytes={} descriptor_bytes={}",
        lookup.reads.len(),
        lookup.read_bytes(),
        update.reads.len(),
        update.write_bytes(),
        core::mem::size_of::<PagedGraph>()
    );
    // 193 is coprime to 30,000: hit every edge once in a dispersed order. This
    // exercises both sibling choices, branch merges, root collapse and demotion.
    for step in 0..30_000u64 {
        let index = step * 193 % 30_000;
        let key = edge(index).key();
        assert_eq!(
            graph.remove(&mut arena, 0, key, &mut workspace)?,
            expected.remove(0, key),
            "deletion {step}, edge {index}"
        );
        if [9999, 19999, 29_902, 29_903, 29_998, 29_999].contains(&step) {
            assert_eq!(
                neighbors(
                    &graph,
                    &arena,
                    0,
                    Direction::Outgoing,
                    None,
                    None,
                    &mut workspace
                )?,
                expected.neighbors(0, Direction::Outgoing, None, None)
            );
            for (&(source, relation, target), &weight) in &expected.edges {
                assert_eq!(
                    graph.edge(&arena, source, EdgeKey { relation, target }, &mut workspace)?,
                    Some(weight)
                );
            }
        }
        if step % 1000 == 0 {
            counter.reset();
        }
    }
    assert_eq!(graph.edge_count(), 0);
    Ok(())
}

#[test]
fn arbitrary_pagination_anchors_are_safe_at_every_degree_boundary() -> Result<()> {
    let (mut arena, _) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = PagedGraph::new(&mut arena, 300, true)?;
    let mut expected = Oracle::default();
    for count in 0..520u64 {
        let value = GraphEdge {
            target: (count * 149) % 300,
            relation: (count / 300) as u32,
            weight: (count % 3) as u32,
        };
        graph.upsert(&mut arena, 0, value, &mut workspace)?;
        expected.upsert(0, value);
        if [
            0, 1, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 127, 128, 253, 254, 519,
        ]
        .contains(&count)
        {
            for relation in [None, Some(0), Some(1), Some(u32::MAX)] {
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
                        relation: u32::MAX,
                        target: u64::MAX,
                    }),
                ] {
                    let all = expected.neighbors(0, Direction::Outgoing, relation, after);
                    assert_eq!(
                        neighbors(
                            &graph,
                            &arena,
                            0,
                            Direction::Outgoing,
                            relation,
                            after,
                            &mut workspace
                        )?,
                        all
                    );
                    let empty = graph.neighbors_into(
                        &arena,
                        0,
                        Direction::Outgoing,
                        relation,
                        after,
                        &mut [],
                        &mut workspace,
                    )?;
                    assert_eq!((empty.written, empty.has_more), (0, !all.is_empty()));
                }
            }
        }
    }
    Ok(())
}
