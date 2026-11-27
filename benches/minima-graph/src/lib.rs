//! Actual-canister comparison of exact Minima graph layouts.
pub mod api;
mod lab;
pub mod root;
const SMALL: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 65536,
    allocation: 512 * 1024,
    nodes: 8192,
    depth: 12,
};
const BUILD: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 2097152,
    // Native admission charges visited record/field sizes conservatively, at
    // eight times their width. This ceiling admits the hard 65,536-edge build
    // bound; it does not allocate a 64 MiB buffer.
    allocation: 64 * 1024 * 1024,
    nodes: 1048576,
    depth: 12,
};
const OUTPUT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    bytes: 32768,
    allocation: 1024 * 1024,
    nodes: 32768,
    depth: 12,
};
const NEIGHBOR_OUTPUT: cdk_rsx::wire::Limits = cdk_rsx::wire::Limits {
    // Reply preparation plus both visits to 1,024 four-value edges.
    nodes: 1 + 8 * (1024 * 4 + 12),
    ..OUTPUT
};
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn noop() {}
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn reset(kind: u8, vertices: u64, reverse: bool, trap: bool) -> api::State {
    root::with(|app| app.lab().reset(kind, vertices, reverse, trap))
}
#[cdk_rsx::update(request_limits=BUILD,response_limits=OUTPUT)]
fn freeze(vertices: u64, reverse: bool, edges: Vec<api::EdgeInput>, trap: bool) -> api::State {
    root::with(|app| app.lab().freeze(vertices, reverse, edges, trap))
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn mutate(changes: Vec<api::EdgeChange>, trap: bool) -> api::Changed {
    root::with(|app| app.lab().mutate(changes, trap))
}
#[cdk_rsx::query(request_limits=SMALL,response_limits=OUTPUT)]
fn status() -> api::State {
    root::read(|app| app.lab().status())
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn grow(vertices: u64, trap: bool) -> api::State {
    root::with(|app| app.lab().grow(vertices, trap))
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn lookup(edges: Vec<api::EdgeInput>) -> api::Lookups {
    root::with(|app| app.lab().lookup(edges))
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=NEIGHBOR_OUTPUT)]
fn neighbors(
    vertex: u64,
    incoming: bool,
    relation: Option<u32>,
    after: Option<api::Key>,
    limit: u16,
) -> api::Neighbors {
    root::with(|app| {
        app.lab()
            .neighbors(vertex, incoming, relation, after, limit)
    })
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn scan(vertices: Vec<u64>, incoming: bool, relation: Option<u32>, max_edges: u32) -> api::Scans {
    root::with(|app| app.lab().scan(vertices, incoming, relation, max_edges))
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn bfs_start(source: u64, target: u64, incoming: bool, relation: Option<u32>, capacity: u32) {
    root::with(|app| {
        app.lab()
            .bfs_start(source, target, incoming, relation, capacity)
    })
}
#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn bfs_step(work: u32, batches: u32, edges: u32) -> api::Traversal {
    root::with(|app| app.lab().bfs_step(work, batches, edges))
}

#[cdk_rsx::update(request_limits=SMALL,response_limits=OUTPUT)]
fn intersection(
    left: u64,
    right: u64,
    incoming: bool,
    relation: Option<u32>,
    work: u32,
) -> api::Intersection {
    root::with(|app| {
        app.lab()
            .intersection(left, right, incoming, relation, work)
    })
}

#[cfg(test)]
mod wire_tests {
    use super::{BUILD, NEIGHBOR_OUTPUT, OUTPUT, SMALL, api};
    use cdk_rsx::serde::{Serialize, de::DeserializeOwned};
    use std::fmt::Debug;

    type EdgeInput = api::EdgeInput;

    fn roundtrip<T: Serialize + DeserializeOwned + PartialEq + Debug>(
        value: &T,
        limits: cdk_rsx::wire::Limits,
    ) {
        let bytes = cdk_rsx::wire::encode(value, limits).expect("bounded encode");
        assert!(bytes.len() <= limits.bytes);
        let decoded: T = cdk_rsx::wire::decode(&bytes, limits).expect("bounded decode");
        assert_eq!(&decoded, value);
    }

    fn maximum_edge() -> EdgeInput {
        EdgeInput {
            source: u64::MAX,
            target: u64::MAX,
            relation: u32::MAX,
            weight: u32::MAX,
        }
    }

    fn maximum_measurement() -> api::Measurement {
        api::Measurement {
            body_instructions: u64::MAX,
            reads: u64::MAX,
            writes: u64::MAX,
            read_bytes: u64::MAX,
            write_bytes: u64::MAX,
        }
    }

    #[test]
    fn every_small_request_admits_its_hard_count_bound_and_maximum_scalar_widths() {
        roundtrip(&(), SMALL);
        roundtrip(&(3u8, 65536u64, true, false), SMALL);
        roundtrip(&(65536u64, false), SMALL);
        roundtrip(&(vec![maximum_edge(); 128],), SMALL);
        let change = api::EdgeChange {
            remove: true,
            edge: maximum_edge(),
        };
        roundtrip(&(vec![change; 128], false), SMALL);
        roundtrip(&(vec![u64::MAX; 64], true, Some(u32::MAX), 65536u32), SMALL);
        roundtrip(
            &(
                u64::MAX,
                true,
                Some(u32::MAX),
                Some(api::Key {
                    relation: u32::MAX,
                    target: u64::MAX,
                }),
                1024u16,
            ),
            SMALL,
        );
        // bfs_start and intersection have the same scalar carrier shape.
        roundtrip(&(u64::MAX, u64::MAX, true, Some(u32::MAX), 65536u32), SMALL);
        roundtrip(&(65536u32, 256u32, 65536u32), SMALL);
    }

    #[test]
    fn every_response_admits_its_hard_count_bound_and_maximum_scalar_widths() {
        roundtrip(&(), OUTPUT);
        roundtrip(
            &api::State {
                collection_policy: [255; 32],
                kind: 3,
                vertices: u64::MAX,
                edges: u64::MAX,
                revision: u64::MAX,
                blocks: u64::MAX,
                root_blocks: u64::MAX,
                reverse: true,
                bfs_pending: true,
            },
            OUTPUT,
        );
        roundtrip(
            &api::Changed {
                previous: vec![Some(u32::MAX); 128],
                revision: u64::MAX,
                measurement: maximum_measurement(),
            },
            OUTPUT,
        );
        roundtrip(
            &api::Lookups {
                values: vec![Some(u32::MAX); 128],
                revision: u64::MAX,
                measurement: maximum_measurement(),
            },
            OUTPUT,
        );
        roundtrip(
            &api::Neighbors {
                edges: vec![
                    api::Edge {
                        target: u64::MAX,
                        relation: u32::MAX,
                        weight: u32::MAX
                    };
                    1024
                ],
                has_more: true,
                revision: u64::MAX,
                measurement: maximum_measurement(),
            },
            NEIGHBOR_OUTPUT,
        );
        roundtrip(
            &api::Scans {
                checksum: u64::MAX,
                edges: u32::MAX,
                pages: u32::MAX,
                revision: u64::MAX,
                measurement: maximum_measurement(),
            },
            OUTPUT,
        );
        roundtrip(
            &api::Traversal {
                status: 2,
                distance: Some(u64::MAX),
                work: u32::MAX,
                batches: u32::MAX,
                edges_loaded: u32::MAX,
                edges_examined: u32::MAX,
                visited: u32::MAX,
                frontier: u32::MAX,
                measurement: maximum_measurement(),
            },
            OUTPUT,
        );
        let common = || api::Common {
            target: u64::MAX,
            relation: u32::MAX,
            left_weight: u32::MAX,
            right_weight: u32::MAX,
        };
        roundtrip(
            &api::Intersection {
                entries: (0..128).map(|_| common()).collect(),
                complete: true,
                work: u32::MAX,
                batches: u32::MAX,
                edges_loaded: u32::MAX,
                measurement: maximum_measurement(),
            },
            OUTPUT,
        );
        for value in [None, Some(0), Some(u32::MAX)] {
            roundtrip(
                &api::Changed {
                    previous: vec![value; 128],
                    revision: 0,
                    measurement: maximum_measurement(),
                },
                OUTPUT,
            );
            roundtrip(
                &api::Lookups {
                    values: vec![value; 128],
                    revision: 0,
                    measurement: maximum_measurement(),
                },
                OUTPUT,
            );
        }
        for (status, distance) in [(0, None), (1, Some(0)), (1, Some(u64::MAX)), (2, None)] {
            roundtrip(
                &api::Traversal {
                    status,
                    distance,
                    work: u32::MAX,
                    batches: u32::MAX,
                    edges_loaded: u32::MAX,
                    edges_examined: u32::MAX,
                    visited: u32::MAX,
                    frontier: u32::MAX,
                    measurement: maximum_measurement(),
                },
                OUTPUT,
            );
        }
    }

    #[test]
    fn build_wire_admits_all_65536_max_width_edges_under_its_finite_limits() {
        let edge = EdgeInput {
            source: u64::MAX,
            target: u64::MAX,
            relation: u32::MAX,
            weight: u32::MAX,
        };
        // Max-width values exercise the decoder allowance, independently of the
        // business vertex-domain validation that runs after decoding.
        let args = (u64::MAX, true, vec![edge; 65536], false);
        // The standalone producer sizes and writes the sparse payload. Its
        // allowance is independent of the endpoint's single decode.
        let producer = cdk_rsx::wire::Limits {
            allocation: BUILD.bytes + 16 * (65536 * 64 + 164),
            nodes: 8 * (65536 * 5 + 7),
            ..BUILD
        };
        let bytes = cdk_rsx::wire::encode(&args, producer).expect("maximum bounded build encode");
        assert_eq!(bytes.len(), 65536 * 30 + 16);
        assert!(bytes.len() < BUILD.bytes);
        let decoded: (u64, bool, Vec<EdgeInput>, bool) =
            cdk_rsx::wire::decode(&bytes, BUILD).expect("maximum bounded build decode");
        assert_eq!(decoded, args);

        let insufficient_heap = cdk_rsx::wire::Limits {
            allocation: BUILD.bytes + 1024,
            ..BUILD
        };
        assert!(matches!(
            cdk_rsx::wire::decode::<(u64, bool, Vec<EdgeInput>, bool)>(&bytes, insufficient_heap),
            Err(cdk_rsx::wire::Error::Limit(
                cdk_rsx::wire::LimitKind::Allocation
            ))
        ));
        let insufficient_nodes = cdk_rsx::wire::Limits {
            nodes: 65536,
            ..BUILD
        };
        assert!(matches!(
            cdk_rsx::wire::decode::<(u64, bool, Vec<EdgeInput>, bool)>(&bytes, insufficient_nodes),
            Err(cdk_rsx::wire::Error::Limit(cdk_rsx::wire::LimitKind::Nodes))
        ));
    }
}
