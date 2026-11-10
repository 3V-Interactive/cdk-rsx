mod graph_support;
use cdk_rsx_collections_minima::{
    Fixed,
    graph::{Direction, EdgeKey, GraphEdge},
};
use graph_support::Oracle;

#[test]
fn fixed_edges_and_labelled_oracle_follow_the_shared_contract() {
    let edge = GraphEdge {
        target: 0x0102_0304_0506_0708,
        relation: 0x1112_1314,
        weight: 0x2122_2324,
    };
    let mut bytes = [0; GraphEdge::WIDTH];
    edge.encode(&mut bytes);
    assert_eq!(
        bytes,
        [8, 7, 6, 5, 4, 3, 2, 1, 20, 19, 18, 17, 36, 35, 34, 33]
    );
    assert_eq!(GraphEdge::decode(&bytes).unwrap(), edge);
    assert_eq!(edge.key(), GraphEdge { weight: 0, ..edge }.key());
    let mut oracle = Oracle::default();
    assert_eq!(
        oracle.upsert(
            0,
            GraphEdge {
                target: 2,
                relation: 0,
                weight: 0
            }
        ),
        None
    );
    assert_eq!(
        oracle.upsert(
            0,
            GraphEdge {
                target: 2,
                relation: 3,
                weight: 9
            }
        ),
        None
    );
    assert_eq!(
        oracle.upsert(
            1,
            GraphEdge {
                target: 2,
                relation: 3,
                weight: 4
            }
        ),
        None
    );
    assert_eq!(
        oracle.upsert(
            0,
            GraphEdge {
                target: 2,
                relation: 3,
                weight: 7
            }
        ),
        Some(9)
    );
    assert_eq!(
        oracle.neighbors(
            2,
            Direction::Incoming,
            Some(3),
            Some(EdgeKey {
                relation: 3,
                target: 0
            })
        ),
        [GraphEdge {
            target: 1,
            relation: 3,
            weight: 4
        }]
    );
    assert_eq!(
        oracle.neighbors(0, Direction::Outgoing, None, None),
        [
            GraphEdge {
                target: 2,
                relation: 0,
                weight: 0
            },
            GraphEdge {
                target: 2,
                relation: 3,
                weight: 7
            }
        ]
    );
}

fn logical_neighbors<A: cdk_rsx_graph::AdjacencyRead>(
    graph: &mut A,
    vertex: u64,
    direction: Direction,
    relation: Option<u32>,
) -> Result<Vec<A::Edge>, A::Error>
where
    A::Edge: Default,
{
    use cdk_rsx_graph::Neighbor;
    let mut output = Vec::new();
    let mut after = None;
    loop {
        // One record forces the same caller through page boundaries on either
        // backend, without a native provider or a second Minima workspace.
        let mut batch = [A::Edge::default(); 1];
        let page = graph.neighbors_into(vertex, direction, relation, after, &mut batch)?;
        output.extend_from_slice(&batch[..page.written]);
        if !page.has_more {
            return Ok(output);
        }
        assert_eq!(page.written, 1);
        after = Some(batch[0].key());
    }
}

fn verify_logical_graph<A: cdk_rsx_graph::AdjacencyRead>(mut graph: A)
where
    A::Edge: Default,
    A::Error: core::fmt::Debug,
{
    use cdk_rsx_graph::{MergeProgress, Neighbor, merge_neighbors};
    assert_eq!(graph.vertex_count(), 6);
    assert!(graph.has_reverse());
    assert_eq!(graph.revision(), 8);
    let empty = graph
        .neighbors_into(0, Direction::Outgoing, None, None, &mut [])
        .unwrap();
    assert_eq!(empty.written, 0);
    assert!(empty.has_more);
    for (left, right, direction, relation, expected) in [
        (
            0,
            1,
            Direction::Outgoing,
            None,
            vec![(0, 0, 0, 9), (3, 2, 0, 7)],
        ),
        (2, 3, Direction::Incoming, Some(3), vec![(3, 0, 0, 11)]),
    ] {
        let left = logical_neighbors(&mut graph, left, direction, relation).unwrap();
        let right = logical_neighbors(&mut graph, right, direction, relation).unwrap();
        for (work, results) in [(0, 1), (1, 0)] {
            assert_eq!(
                merge_neighbors(&left, &right, work, results, |_, _| {
                    panic!("a zero budget must not emit a result")
                }),
                MergeProgress::default(),
            );
        }
        let mut actual = Vec::new();
        let mut left_at = 0;
        let mut right_at = 0;
        while left_at < left.len() && right_at < right.len() {
            let merged =
                merge_neighbors(&left[left_at..], &right[right_at..], 1, 1, |left, right| {
                    actual.push((
                        left.relation(),
                        left.target(),
                        left.weight(),
                        right.weight(),
                    ));
                });
            assert_eq!(merged.work, 1);
            left_at += merged.left_consumed;
            right_at += merged.right_consumed;
        }
        assert_eq!(actual, expected);
    }
}

#[test]
fn native_and_stable_graphs_share_paged_reads_and_real_neighbor_matches() {
    use cdk_rsx_collections_minima::{
        Arena, NodeBuffer,
        graph::{GraphMut, GraphRead, PackedGraph},
    };
    use cdk_rsx_graph_nyxus::{GraphEdge as NativeEdge, NyxusGraph};
    use cdk_rsx_platform::VecMemory;

    let mut native = NyxusGraph::new(6, true).unwrap();
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut stable = PackedGraph::new(&mut arena, 6, true).unwrap();
    for (source, target, relation, weight) in [
        (0, 0, 0, 0),
        (0, 2, 3, 0),
        (0, 3, 3, 11),
        (0, 2, 4, 15),
        (1, 0, 0, 9),
        (1, 2, 3, 7),
        (1, 4, 3, 13),
        (4, 5, 0, 1),
    ] {
        native
            .upsert(
                source,
                NativeEdge {
                    target,
                    relation,
                    weight,
                },
            )
            .unwrap();
        stable
            .upsert(
                &mut arena,
                source,
                GraphEdge {
                    target,
                    relation,
                    weight,
                },
                &mut workspace,
            )
            .unwrap();
    }
    // A shared native reference implements the logical interface directly.
    verify_logical_graph(&native);
    verify_logical_graph(stable.adjacency(&arena, &mut workspace));
}
