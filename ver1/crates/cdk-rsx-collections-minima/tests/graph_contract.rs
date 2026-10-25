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
