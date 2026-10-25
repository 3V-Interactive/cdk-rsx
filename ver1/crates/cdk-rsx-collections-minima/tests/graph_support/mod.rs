#![allow(dead_code)]
//! Shared exact graph oracle and physical-provider traffic observations.
#[path = "../indexed_support/mod.rs"]
mod counted;
use cdk_rsx_collections_minima::{
    Error, NodeBuffer, Result, Storage, Workspace,
    graph::{Direction, EdgeKey, GraphEdge, GraphMut, GraphRead},
};
pub use counted::storage;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Oracle {
    pub edges: BTreeMap<(u64, u32, u64), u32>,
}
impl Oracle {
    pub fn upsert(&mut self, source: u64, edge: GraphEdge) -> Option<u32> {
        self.edges
            .insert((source, edge.relation, edge.target), edge.weight)
    }
    pub fn remove(&mut self, source: u64, key: EdgeKey) -> Option<u32> {
        self.edges.remove(&(source, key.relation, key.target))
    }
    pub fn neighbors(
        &self,
        vertex: u64,
        direction: Direction,
        relation: Option<u32>,
        after: Option<EdgeKey>,
    ) -> Vec<GraphEdge> {
        let mut result: Vec<_> = self
            .edges
            .iter()
            .filter_map(|(&(source, label, target), &weight)| {
                let other = match direction {
                    Direction::Outgoing if source == vertex => target,
                    Direction::Incoming if target == vertex => source,
                    _ => return None,
                };
                let edge = GraphEdge {
                    target: other,
                    relation: label,
                    weight,
                };
                (relation.is_none_or(|wanted| wanted == label)
                    && after.is_none_or(|anchor| edge.key() > anchor))
                .then_some(edge)
            })
            .collect();
        result.sort_unstable_by_key(|edge| edge.key());
        result
    }
}

pub fn neighbors<G: GraphRead + ?Sized>(
    graph: &G,
    storage: &dyn Storage,
    vertex: u64,
    direction: Direction,
    relation: Option<u32>,
    after: Option<EdgeKey>,
    workspace: &mut Workspace<'_>,
) -> Result<Vec<GraphEdge>> {
    let mut result = Vec::new();
    let mut anchor = after;
    loop {
        let mut page = [GraphEdge::default(); 7];
        let progress = graph.neighbors_into(
            storage, vertex, direction, relation, anchor, &mut page, workspace,
        )?;
        assert!(progress.written <= page.len());
        assert!(
            !progress.has_more || progress.written > 0,
            "nonterminal nonempty page must advance"
        );
        let found = &page[..progress.written];
        assert!(found.windows(2).all(|pair| pair[0].key() < pair[1].key()));
        if let Some(anchor) = anchor {
            assert!(found.iter().all(|edge| edge.key() > anchor));
        }
        if let Some(label) = relation {
            assert!(found.iter().all(|edge| edge.relation == label));
        }
        result.extend_from_slice(found);
        if !progress.has_more {
            break;
        }
        anchor = found.last().map(|edge| edge.key());
    }
    Ok(result)
}

pub fn assert_graph<G: GraphRead + ?Sized>(
    graph: &G,
    storage: &dyn Storage,
    expected: &Oracle,
    workspace: &mut Workspace<'_>,
) -> Result<()> {
    assert_eq!(graph.edge_count() as usize, expected.edges.len());
    for vertex in 0..graph.vertex_count() {
        for direction in [Direction::Outgoing, Direction::Incoming] {
            if matches!(direction, Direction::Incoming) && !graph.has_reverse() {
                continue;
            }
            for (relation, after) in [
                (None, None),
                (Some(0), None),
                (
                    Some(3),
                    Some(EdgeKey {
                        relation: 3,
                        target: vertex / 2,
                    }),
                ),
                (
                    None,
                    Some(EdgeKey {
                        relation: 2,
                        target: u64::MAX,
                    }),
                ),
            ] {
                assert_eq!(
                    neighbors(
                        graph, storage, vertex, direction, relation, after, workspace
                    )?,
                    expected.neighbors(vertex, direction, relation, after),
                    "vertex {vertex}, {direction:?}, relation {relation:?}, anchor {after:?}"
                );
            }
        }
    }
    for (&(source, relation, target), &weight) in &expected.edges {
        assert_eq!(
            graph.edge(storage, source, EdgeKey { relation, target }, workspace)?,
            Some(weight)
        );
    }
    Ok(())
}

fn apply<G: GraphMut>(
    graph: &mut G,
    storage: &mut dyn Storage,
    expected: &mut Oracle,
    source: u64,
    edge: GraphEdge,
    workspace: &mut Workspace<'_>,
) -> Result<()> {
    let previous_revision = graph.revision();
    let previous = expected.upsert(source, edge);
    assert_eq!(graph.upsert(storage, source, edge, workspace)?, previous);
    assert_eq!(
        graph.revision(),
        previous_revision + u64::from(previous != Some(edge.weight))
    );
    assert_eq!(graph.edge_count() as usize, expected.edges.len());
    Ok(())
}

/// Focused shared mutation screen. This checks real stable payloads through the
/// counted provider. It is not an IC page-fee or rollback simulation.
pub fn exercise_mutable<G: GraphMut>(
    make: impl Fn(&mut dyn Storage, u64, bool) -> Result<G>,
) -> Result<()> {
    for reverse in [false, true] {
        let (mut arena, counter) = storage();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let vertices = 769;
        let mut graph = make(&mut arena, vertices, reverse)?;
        let mut expected = Oracle::default();
        assert_eq!(graph.vertex_count(), vertices);
        assert_eq!(graph.edge_count(), 0);
        assert_eq!(graph.has_reverse(), reverse);
        let foreign_empty =
            cdk_rsx_collections_minima::Arena::format(cdk_rsx_platform::memory::VecMemory::new())?;
        assert!(
            graph
                .edge(
                    &foreign_empty,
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
                .neighbors_into(
                    &foreign_empty,
                    0,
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
                .edge(
                    &arena,
                    vertices,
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
                .edge(
                    &arena,
                    0,
                    EdgeKey {
                        relation: 0,
                        target: vertices
                    },
                    &mut workspace
                )
                .is_err()
        );
        let empty_page = graph.neighbors_into(
            &arena,
            0,
            Direction::Outgoing,
            None,
            None,
            &mut [],
            &mut workspace,
        )?;
        assert_eq!((empty_page.written, empty_page.has_more), (0, false));
        for vertex in 0..vertices - 1 {
            let edge = GraphEdge {
                target: vertex + 1,
                relation: (vertex % 4) as u32,
                weight: vertex as u32,
            };
            apply(
                &mut graph,
                &mut arena,
                &mut expected,
                vertex,
                edge,
                &mut workspace,
            )?;
            apply(
                &mut graph,
                &mut arena,
                &mut expected,
                0,
                GraphEdge {
                    target: vertex,
                    relation: 3,
                    weight: !vertex as u32,
                },
                &mut workspace,
            )?;
        }
        // Labelled identity and zero/self-edge values are deliberate.
        for edge in [
            GraphEdge {
                target: 0,
                relation: 0,
                weight: 0,
            },
            GraphEdge {
                target: 0,
                relation: 3,
                weight: 99,
            },
            GraphEdge {
                target: 0,
                relation: 3,
                weight: 99,
            },
            GraphEdge {
                target: 0,
                relation: 3,
                weight: 7,
            },
        ] {
            apply(
                &mut graph,
                &mut arena,
                &mut expected,
                0,
                edge,
                &mut workspace,
            )?;
        }
        assert_graph(&graph, &arena, &expected, &mut workspace)?;
        for vertex in [0, vertices - 1] {
            for relation in [None, Some(0), Some(3)] {
                for after in [
                    None,
                    Some(EdgeKey {
                        relation: 2,
                        target: u64::MAX,
                    }),
                ] {
                    let page = graph.neighbors_into(
                        &arena,
                        vertex,
                        Direction::Outgoing,
                        relation,
                        after,
                        &mut [],
                        &mut workspace,
                    )?;
                    assert_eq!(page.written, 0);
                    assert_eq!(
                        page.has_more,
                        !expected
                            .neighbors(vertex, Direction::Outgoing, relation, after)
                            .is_empty()
                    );
                }
            }
        }
        let revision = graph.revision();
        assert!(
            graph
                .upsert(
                    &mut arena,
                    vertices,
                    GraphEdge {
                        target: 0,
                        relation: 0,
                        weight: 0
                    },
                    &mut workspace
                )
                .is_err()
        );
        assert!(
            graph
                .upsert(
                    &mut arena,
                    0,
                    GraphEdge {
                        target: vertices,
                        relation: 0,
                        weight: 0
                    },
                    &mut workspace
                )
                .is_err()
        );
        assert_eq!(graph.revision(), revision);
        for step in 0..2048u64 {
            let source = if step % 3 == 0 {
                0
            } else {
                (step * 97) % vertices
            };
            let key = EdgeKey {
                relation: (step % 4) as u32,
                target: (step * 127) % vertices,
            };
            if step % 5 == 0 {
                let before = graph.revision();
                let previous = expected.remove(source, key);
                assert_eq!(
                    graph.remove(&mut arena, source, key, &mut workspace)?,
                    previous
                );
                assert_eq!(graph.revision(), before + u64::from(previous.is_some()));
            } else {
                apply(
                    &mut graph,
                    &mut arena,
                    &mut expected,
                    source,
                    GraphEdge {
                        target: key.target,
                        relation: key.relation,
                        weight: (step * 17) as u32,
                    },
                    &mut workspace,
                )?;
            }
        }
        assert_graph(&graph, &arena, &expected, &mut workspace)?;
        let revision = graph.revision();
        graph.grow_vertices(&mut arena, vertices, &mut workspace)?;
        assert_eq!(graph.revision(), revision);
        assert!(
            graph
                .grow_vertices(&mut arena, vertices - 1, &mut workspace)
                .is_err()
        );
        assert_eq!(graph.revision(), revision);
        graph.grow_vertices(&mut arena, vertices + 4, &mut workspace)?;
        assert_eq!(graph.vertex_count(), vertices + 4);
        assert_eq!(graph.revision(), revision + 1);
        apply(
            &mut graph,
            &mut arena,
            &mut expected,
            vertices + 3,
            GraphEdge {
                target: vertices + 2,
                relation: 0,
                weight: 0,
            },
            &mut workspace,
        )?;
        assert_graph(&graph, &arena, &expected, &mut workspace)?;
        let foreign =
            cdk_rsx_collections_minima::Arena::format(cdk_rsx_platform::memory::VecMemory::new())?;
        assert!(matches!(
            graph.edge(
                &foreign,
                0,
                EdgeKey {
                    relation: 0,
                    target: 0
                },
                &mut workspace
            ),
            Err(Error::InvalidInput(_))
        ));
        counter.reset();
        drop(graph);
        assert_eq!(arena.root().allocated_blocks(), 0);
        assert_eq!(counter.counts().reads.len(), 0);
        assert_eq!(counter.counts().writes.len(), 0);
        let replacement = make(&mut arena, vertices, reverse)?;
        assert_eq!(replacement.edge_count(), 0);
        drop(replacement);
        assert_eq!(arena.root().allocated_blocks(), 0);
    }
    Ok(())
}

fn print_traffic<G: GraphRead>(
    layout: &str,
    shape: &str,
    operation: &str,
    graph: &G,
    counter: &counted::Counter,
) {
    let c = counter.counts();
    let mut granules = std::collections::BTreeSet::new();
    let mut read_granules = 0;
    for &(at, bytes) in &c.reads {
        if bytes == 0 {
            continue;
        }
        for page in at / 4096..=(at + bytes as u64 - 1) / 4096 {
            read_granules += 1;
            granules.insert(page);
        }
    }
    println!(
        "GRAPH_TRAFFIC {{\"layout\":\"{layout}\",\"topology\":\"{shape}\",\"operation\":\"{operation}\",\"vertices\":{},\"edges\":{},\"blocks\":{},\"descriptor_bytes\":{},\"workspace_bytes\":{},\"reads\":{},\"writes\":{},\"read_bytes\":{},\"write_bytes\":{},\"node_reads\":{},\"read_granules\":{},\"unique_read_granules\":{},\"grows\":{}}}",
        graph.vertex_count(),
        graph.edge_count(),
        graph.block_count(),
        std::mem::size_of::<G>(),
        std::mem::size_of::<NodeBuffer>(),
        c.reads.len(),
        c.writes.len(),
        c.read_bytes(),
        c.write_bytes(),
        c.reads
            .iter()
            .filter(|(at, n)| *n == 4096 && at % 4096 == 0)
            .count(),
        read_granules,
        granules.len(),
        c.grows
    );
}

/// Emits per-function physical traffic screens before any optimization. Native
/// ranges are not converted to IC instruction/page-fee estimates.
pub fn traffic_matrix<G: GraphMut>(
    layout: &str,
    make: impl Fn(&mut dyn Storage, u64, bool) -> Result<G>,
) -> Result<()> {
    for shape in ["sparse", "skewed", "dense-ish", "disconnected", "cyclic"] {
        let (mut arena, counter) = storage();
        let mut buffer = NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let vertices = 512u64;
        let mut graph = make(&mut arena, vertices, true)?;
        let mut expected = Oracle::default();
        let mut entries = BTreeMap::new();
        let active = vertices - 1;
        let mut add = |source: u64, target: u64, relation: u32| {
            entries.insert(
                (source, relation, target),
                GraphEdge {
                    target,
                    relation,
                    weight: if source == 0 && relation == 0 {
                        0
                    } else {
                        source
                            .wrapping_mul(65537)
                            .wrapping_add(target * 131)
                            .wrapping_add(u64::from(relation) * 17) as u32
                    },
                },
            );
        };
        match shape {
            "sparse" => {
                for v in 0..active - 1 {
                    add(v, v + 1, 0);
                }
                for v in (0..active - 17).step_by(29) {
                    add(v, v + 17, 2);
                }
            }
            "skewed" => {
                for v in 1..active {
                    add(0, v, 3);
                    add(v, active - 1, 1);
                    if v % 3 == 0 {
                        add(v, 0, 0);
                    }
                }
                for v in (1..active - 2).step_by(3) {
                    add(v, v + 1, 2);
                    add(v + 1, v + 2, 2);
                    add(v + 2, v, 2);
                }
            }
            "dense-ish" => {
                for v in 0..active {
                    for d in 1..=32 {
                        add(v, (v + d) % active, (d % 4) as u32);
                    }
                }
                for v in (0..active).step_by(7) {
                    add(v, (v * 17 + 13) % active, 3);
                }
            }
            "disconnected" => {
                let width = active / 4;
                for start in (0..active).step_by(width as usize) {
                    let end = active.min(start + width);
                    let size = end - start;
                    for v in start..end {
                        add(v, start + (v - start + 1) % size, 0);
                        if size > 3 {
                            add(v, start + (v - start + 3) % size, 3);
                        }
                    }
                }
            }
            _ => {
                for v in 0..active {
                    add(v, (v + 1) % active, 0);
                    if v % 5 == 0 {
                        add(v, (v + 31) % active, 2);
                    }
                }
                for v in (0..active - 1).step_by(11) {
                    add(v + 1, v, 1);
                }
            }
        }
        add(0, 0, 0);
        add(0, 0, 3);
        counter.reset();
        for (&(source, _, _), &edge) in &entries {
            apply(
                &mut graph,
                &mut arena,
                &mut expected,
                source,
                edge,
                &mut workspace,
            )?;
        }
        print_traffic(layout, shape, "build-mutable-upserts", &graph, &counter);
        counter.reset();
        for source in (0..vertices).step_by(17).take(32) {
            let key = EdgeKey {
                relation: 0,
                target: (source + 1) % vertices,
            };
            assert_eq!(
                graph.edge(&arena, source, key, &mut workspace)?,
                expected.edges.get(&(source, 0, key.target)).copied()
            );
        }
        print_traffic(layout, shape, "lookup-distant-32", &graph, &counter);
        for direction in [Direction::Outgoing, Direction::Incoming] {
            counter.reset();
            let mut after = None;
            let mut output = [GraphEdge::default(); 256];
            let mut found = Vec::new();
            loop {
                let page = graph.neighbors_into(
                    &arena,
                    0,
                    direction,
                    None,
                    after,
                    &mut output,
                    &mut workspace,
                )?;
                found.extend_from_slice(&output[..page.written]);
                if !page.has_more {
                    break;
                }
                assert_ne!(page.written, 0);
                after = Some(output[page.written - 1].key());
            }
            assert_eq!(found, expected.neighbors(0, direction, None, None));
            print_traffic(
                layout,
                shape,
                if direction == Direction::Outgoing {
                    "scan-hub-outgoing"
                } else {
                    "scan-hub-incoming"
                },
                &graph,
                &counter,
            );
        }
        let probe = GraphEdge {
            target: vertices - 1,
            relation: 0,
            weight: 0,
        };
        for (operation, edge) in [
            ("insert", probe),
            ("equal-retry", probe),
            (
                "weight-replace",
                GraphEdge {
                    weight: 77,
                    ..probe
                },
            ),
        ] {
            counter.reset();
            apply(
                &mut graph,
                &mut arena,
                &mut expected,
                vertices - 1,
                edge,
                &mut workspace,
            )?;
            print_traffic(layout, shape, operation, &graph, &counter);
        }
        for operation in ["remove-present", "remove-absent"] {
            counter.reset();
            assert_eq!(
                graph.remove(&mut arena, vertices - 1, probe.key(), &mut workspace)?,
                expected.remove(vertices - 1, probe.key())
            );
            print_traffic(layout, shape, operation, &graph, &counter);
        }
        counter.reset();
        graph.grow_vertices(&mut arena, vertices + 17, &mut workspace)?;
        print_traffic(layout, shape, "grow-vertices", &graph, &counter);
        counter.reset();
        drop(graph);
        assert_eq!(arena.root().allocated_blocks(), 0);
        assert!(counter.counts().reads.is_empty());
        assert!(counter.counts().writes.is_empty());
    }
    Ok(())
}
