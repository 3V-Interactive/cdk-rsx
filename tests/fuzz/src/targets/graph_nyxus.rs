//! NyxusGraph against ordered maps, in both directions.
//!
//! Header: (flags >> 1)%32 + 1 vertices, bit 0 enables reverse. Operations
//! (op,a,b,c,d), normally op modulo 6: 0 upsert; 1 remove; 2 grow or refused shrink; 3 batch of
//! c%64 changes (crossing the bulk path at 32), sequential semantics with repeated
//! identities; 4 all pages for one vertex through relation and anchor filters;
//! 5 edge lookup and out-of-range refusals. Special opcodes fe/ff insert/remove
//! a range of relations between a and b. In the little-endian word (c,d), bits
//! 0..10 give the count, 11..14 the first label, and bit 15 reverses traversal.
//! Up to 5120 expanded edits per input can grow both directions past a full leaf.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_graph_nyxus::{Direction, EdgeChange, EdgeKey, Error, GraphEdge, NyxusGraph};
use std::collections::BTreeMap;

type Rows = BTreeMap<(u64, u32, u64), u32>;
fn set(out: &mut Rows, inc: &mut Rows, source: u64, e: GraphEdge) -> Option<u32> {
    inc.insert((e.target, e.relation, source), e.weight);
    out.insert((source, e.relation, e.target), e.weight)
}
fn clear(out: &mut Rows, inc: &mut Rows, source: u64, k: EdgeKey) -> Option<u32> {
    inc.remove(&(k.target, k.relation, source));
    out.remove(&(source, k.relation, k.target))
}
fn page_check(graph: &NyxusGraph, rows: &Rows, v: u64, d: Direction, rel: Option<u32>, after: Option<EdgeKey>, width: usize) {
    let want: Vec<GraphEdge> = rows
        .range((v, 0, 0)..=(v, u32::MAX, u64::MAX))
        .map(|((_, relation, target), weight)| GraphEdge { target: *target, relation: *relation, weight: *weight })
        .filter(|e| rel.is_none_or(|r| r == e.relation))
        .filter(|e| after.is_none_or(|a| e.key() > a))
        .collect();
    let iter = graph.neighbors(v, d, rel, after).unwrap();
    assert_eq!(iter.len(), want.len(), "neighbor ranks {v} {rel:?} {after:?}");
    let via: Vec<GraphEdge> = iter.collect();
    assert_eq!(via, want, "neighbors {v} {rel:?} {after:?}");
    let mut anchor = after;
    let mut got = Vec::new();
    let mut output = vec![GraphEdge::default(); width];
    loop {
        let page = graph.neighbors_into(v, d, rel, anchor, &mut output).unwrap();
        assert!(got.len() + page.written <= want.len(), "page repeated or overran row");
        got.extend_from_slice(&output[..page.written]);
        assert!(page.written <= width);
        if !page.has_more {
            break;
        }
        assert!(page.written > 0 || width == 0, "has_more without progress");
        if width == 0 {
            assert!(!want.is_empty());
            return;
        }
        anchor = Some(output[page.written - 1].key());
    }
    assert_eq!(got, want, "paged neighbors {v}");
}
pub fn run(data: &[u8]) {
    drive(data, |_, _| {});
}

/// Check the intended transitions on the authored programs only. Mutations
/// still run all graph assertions, but may legitimately skip these commands.
pub fn check_seed(name: &str, data: &[u8]) {
    let mut commands = Vec::new();
    let mut degrees = Vec::new();
    drive(data, |op, graph| {
        commands.push(op);
        assert!(graph.has_reverse());
        let out = graph.neighbors(0, Direction::Outgoing, None, None).unwrap().len();
        let inc = graph.neighbors(1, Direction::Incoming, None, None).unwrap().len();
        degrees.push((out, inc));
    });
    match name.trim_end_matches(".hex") {
        "batch_and_pages" => {
            assert_eq!(commands.iter().map(|op| op.0).collect::<Vec<_>>(), [0, 0, 3, 4, 5, 2]);
            assert_eq!(commands[2], (3, 40, 1), "bulk batch and refusal");
            assert_eq!(commands[3], (4, 1, 13), "anchored relation page");
        }
        "hub_split_merge" => {
            // Full leaf, interior split, merge below 250, demotion at 256,
            // then fresh monotonic growth across the end of a full leaf.
            let expected = [1000, 1001, 749, 257, 256, 0, 1001];
            assert_eq!(degrees, expected.map(|n| (n, n)));
            assert_eq!(commands[0], (0xfe, 0xe8, 0x0b), "full leaf excluding relation zero");
            assert_eq!(commands[1], (0xfe, 1, 0), "insert before the full leaf's first key");
        }
        _ => panic!("missing Nyxus graph seed expectations for {name}"),
    }
}

fn drive(data: &[u8], mut observe: impl FnMut((u8, u8, u8), &NyxusGraph)) {
    let mut input = Input::new(data);
    let flags = input.byte();
    let reverse = flags & 1 != 0;
    let mut vertices = 1 + (flags >> 1) as u64 % 32;
    let mut graph = NyxusGraph::new(vertices, reverse).unwrap();
    let (mut out, mut inc) = (Rows::new(), Rows::new());
    let mut revision = graph.revision();
    let mut remaining = 5120;
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let (a, b, c, d) = (input.byte(), input.byte(), input.byte(), input.byte());
        let source = a as u64 % vertices;
        let edge = GraphEdge { target: b as u64 % vertices, relation: c as u32 % 3, weight: d as u32 };
        let command = if op >= 0xfe { op } else { op % 6 };
        match command {
            0xfe | 0xff => {
                let count = u32::from(u16::from_le_bytes([c, d]) & 0x7ff).min(remaining);
                remaining -= count;
                let first = u32::from(d >> 3 & 15);
                for i in 0..count {
                    let relation = first + if d & 128 == 0 { i } else { count - 1 - i };
                    let edge = GraphEdge { relation, weight: i, ..edge };
                    if command == 0xfe {
                        assert_eq!(graph.upsert(source, edge).unwrap(), set(&mut out, &mut inc, source, edge));
                    } else {
                        assert_eq!(graph.remove(source, edge.key()).unwrap(), clear(&mut out, &mut inc, source, edge.key()));
                    }
                }
                page_check(&graph, &out, source, Direction::Outgoing, None, None, 31);
                if reverse {
                    page_check(&graph, &inc, edge.target, Direction::Incoming, None, None, 31);
                }
            }
            0 => assert_eq!(graph.upsert(source, edge).unwrap(), set(&mut out, &mut inc, source, edge)),
            1 => assert_eq!(
                graph.remove(source, edge.key()).unwrap(),
                clear(&mut out, &mut inc, source, edge.key())
            ),
            2 => {
                let next = vertices + a as u64 % 8;
                graph.grow_vertices(next).unwrap();
                vertices = next;
                if vertices > 1 {
                    assert_eq!(graph.grow_vertices(vertices - 1), Err(Error::Shrink));
                }
            }
            3 => {
                let mut changes = Vec::new();
                for _ in 0..c % 64 {
                    let (x, y, z) = (input.byte(), input.byte(), input.byte());
                    changes.push(EdgeChange {
                        source: x as u64 % vertices,
                        edge: GraphEdge { target: y as u64 % vertices, relation: z as u32 % 3, weight: z as u32 },
                        remove: z & 128 != 0,
                    });
                }
                if d & 1 != 0 && !changes.is_empty() {
                    // One bad vertex anywhere must refuse the batch before any write.
                    let mut bad = changes.clone();
                    let at = a as usize % bad.len();
                    bad[at].source = vertices;
                    let before = graph.revision();
                    assert_eq!(graph.apply_batch(&bad), Err(Error::Bounds));
                    assert_eq!(graph.revision(), before);
                    assert_eq!(graph.edge_count(), out.len() as u64);
                }
                let previous = graph.apply_batch(&changes).unwrap();
                assert_eq!(previous.len(), changes.len());
                for (change, old) in changes.iter().zip(previous) {
                    let expected = if change.remove {
                        clear(&mut out, &mut inc, change.source, change.edge.key())
                    } else {
                        set(&mut out, &mut inc, change.source, change.edge)
                    };
                    assert_eq!(old, expected, "batch previous value");
                }
            }
            4 => {
                let rel = (c & 3 != 3).then_some(c as u32 & 3);
                let after = (d & 1 != 0).then_some(EdgeKey { relation: d as u32 % 3, target: b as u64 % (vertices + 1) });
                let width = d as usize >> 2;
                page_check(&graph, &out, source, Direction::Outgoing, rel, after, width);
                if reverse {
                    page_check(&graph, &inc, source, Direction::Incoming, rel, after, width);
                } else {
                    assert_eq!(graph.neighbors(source, Direction::Incoming, rel, after).err(), Some(Error::ReverseDisabled));
                }
            }
            _ => {
                assert_eq!(
                    graph.edge(source, edge.key()).unwrap(),
                    out.get(&(source, edge.relation, edge.target)).copied()
                );
                assert_eq!(graph.edge(vertices, edge.key()), Err(Error::Bounds));
                assert_eq!(graph.remove(vertices, edge.key()), Err(Error::Bounds));
                let outside = GraphEdge { target: vertices, ..edge };
                assert_eq!(graph.upsert(source, outside), Err(Error::Bounds));
            }
        }
        assert_eq!(graph.edge_count(), out.len() as u64);
        assert_eq!(graph.vertex_count(), vertices);
        assert!(graph.revision() >= revision, "revision moved backward");
        revision = graph.revision();
        observe((command, c, d), &graph);
    }
    for v in 0..vertices {
        page_check(&graph, &out, v, Direction::Outgoing, None, None, 7);
        if reverse {
            page_check(&graph, &inc, v, Direction::Incoming, None, None, 7);
        }
    }
}
