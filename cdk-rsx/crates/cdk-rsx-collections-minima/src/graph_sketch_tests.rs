use super::*;
use crate::{Arena, NodeBuffer};
use cdk_rsx_platform::memory::{Memory, VecMemory};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

fn update(u: u32, v: u32, change: EdgeChange) -> EdgeUpdate {
    EdgeUpdate { u, v, change }
}
fn drain(g: &mut ExternalGraphSketch, a: &mut dyn Storage, w: &mut Workspace<'_>) {
    loop {
        let p = g.flush(a, 1, w).unwrap();
        assert!(p.groups_visited <= 1);
        if p.done {
            break;
        }
    }
}
fn query(
    g: &ExternalGraphSketch,
    a: &dyn Storage,
    vertices: &[u32],
    w: &mut Workspace<'_>,
) -> CutSample {
    g.sample_cut(a, vertices, &mut CutScratch::new(), w)
        .unwrap()
        .sample
}

#[test]
fn singleton_cut_internal_cancellation_and_deletion() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut g = ExternalGraphSketch::new(&mut a, 12, 500).unwrap();
    assert_eq!(query(&g, &a, &[0, 1], &mut w), CutSample::NoSample);
    g.ingest(
        &mut a,
        &[
            update(1, 0, EdgeChange::Insert),
            update(1, 2, EdgeChange::Insert),
            update(7, 9, EdgeChange::Insert),
        ],
        &mut w,
    )
    .unwrap();
    assert!(
        g.sample_cut(&a, &[0, 1], &mut CutScratch::new(), &mut w)
            .is_err()
    );
    drain(&mut g, &mut a, &mut w);
    assert_eq!(
        query(&g, &a, &[0, 1], &mut w),
        CutSample::Edge { u: 1, v: 2 }
    );
    assert_eq!(query(&g, &a, &[0, 1, 2], &mut w), CutSample::NoSample);
    assert_eq!(query(&g, &a, &[7], &mut w), CutSample::Edge { u: 7, v: 9 });
    g.ingest(&mut a, &[update(2, 1, EdgeChange::Delete)], &mut w)
        .unwrap();
    drain(&mut g, &mut a, &mut w);
    assert_eq!(query(&g, &a, &[0, 1], &mut w), CutSample::NoSample);
    assert_eq!(g.revision(), 2);
}

// Independent short-key XXH64 algorithm from the published specification.
fn oracle_hash(edge: u64, seed: u64) -> u64 {
    let mut h = seed.wrapping_add(0x27d4_eb2f_1656_67c5).wrapping_add(8);
    h ^= edge
        .wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        .rotate_left(31)
        .wrapping_mul(0x9e37_79b1_85eb_ca87);
    h = h
        .rotate_left(27)
        .wrapping_mul(0x9e37_79b1_85eb_ca87)
        .wrapping_add(0x85eb_ca77_c2b2_ae63);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    h ^= h >> 29;
    h = h.wrapping_mul(0x1656_67b1_9e37_79f9);
    h ^ (h >> 32)
}
fn oracle_vertex(vertex: u32, edges: &BTreeSet<(u32, u32)>, seed: u64) -> Vec<u64> {
    let mut cells = vec![0; 256];
    for &(u, v) in edges {
        if u != vertex && v != vertex {
            continue;
        }
        let edge = (u64::from(u) << 32) + u64::from(v);
        let check = oracle_hash(edge, seed ^ 0xa409_3822_299f_31d0);
        for (row, salt) in [
            0x243f_6a88_85a3_08d3,
            0x1319_8a2e_0370_7344,
            0x082e_fa98_ec4e_6c89,
            0x4528_21e6_38d0_1377,
        ]
        .into_iter()
        .enumerate()
        {
            let bits = oracle_hash(edge, seed ^ salt);
            for level in 0..32 {
                if level == 0 || bits & ((1u64 << level) - 1) == 0 {
                    cells[(row * 32 + level) * 2] ^= edge;
                    cells[(row * 32 + level) * 2 + 1] ^= check;
                }
            }
        }
    }
    cells
}
#[test]
fn all_stable_vertex_measurements_match_independent_graph_model() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut g = ExternalGraphSketch::new(&mut a, 37, 1234).unwrap();
    let mut edges = BTreeSet::new();
    for turn in 0..8 {
        let mut changes = Vec::new();
        for u in 0..37 {
            for v in u + 1..37 {
                if (u * 173 + v * 97 + turn * 31) % 23 == 0 {
                    let change = if edges.remove(&(u, v)) {
                        EdgeChange::Delete
                    } else {
                        edges.insert((u, v));
                        EdgeChange::Insert
                    };
                    changes.push(update(u, v, change));
                }
            }
        }
        g.ingest(&mut a, &changes, &mut w).unwrap();
        drain(&mut g, &mut a, &mut w);
        for vertex in 0..37 {
            let mut actual = vec![0u8; 2048];
            let group = vertex / 2;
            if u64::from(group) < g.sketches.node_capacity() {
                g.sketches
                    .read_at(
                        &a,
                        u64::from(group) * 4096 + u64::from(vertex % 2) * 2048,
                        &mut actual,
                    )
                    .unwrap();
            }
            let actual: Vec<_> = actual
                .chunks_exact(8)
                .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
                .collect();
            assert_eq!(actual, oracle_vertex(vertex, &edges, 1234));
        }
        for pattern in 0..24 {
            let cut: Vec<_> = (0..37)
                .filter(|v| (v * 107 + pattern * 17) % 13 < 6)
                .collect();
            let mut scratch = CutScratch::new();
            let sample = g.sample_cut(&a, &cut, &mut scratch, &mut w).unwrap().sample;
            let mut expected = vec![0; GRAPH_VERTEX_BYTES / 8];
            for &vertex in &cut {
                for (word, value) in expected.iter_mut().zip(oracle_vertex(vertex, &edges, 1234)) {
                    *word ^= value;
                }
            }
            assert_eq!(scratch.cells.as_slice(), expected);
            if let CutSample::Edge { u, v } = sample {
                assert!(edges.contains(&(u, v)));
                assert!(cut.contains(&u) ^ cut.contains(&v));
            }
        }
    }
}
#[test]
fn grouped_updates_equal_scalar_ingestion_and_pending_work_survives_reopen() {
    fn retained<T: NyxusData>() {}
    retained::<ExternalGraphSketch>();
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut x = ExternalGraphSketch::new(&mut a, 67, 1).unwrap();
    let mut y = ExternalGraphSketch::new(&mut a, 67, 1).unwrap();
    let edges: Vec<_> = (1..67).map(|v| update(0, v, EdgeChange::Insert)).collect();
    let stats = x.ingest(&mut a, &edges, &mut w).unwrap();
    assert_eq!(stats.endpoint_updates, 132);
    assert!(stats.groups_flushed >= 4);
    for e in &edges {
        y.ingest(&mut a, &[*e], &mut w).unwrap();
    }
    let p = x.flush(&mut a, 1, &mut w).unwrap();
    assert!(!p.done);
    assert!(x.ingest(&mut a, &[], &mut w).is_err());
    let root = a.root();
    let memory = a.into_memory().unwrap();
    let mut a = Arena::open(memory, root).unwrap();
    drain(&mut x, &mut a, &mut w);
    drain(&mut y, &mut a, &mut w);
    for vertex in 0u32..67 {
        let mut left = vec![0; 2048];
        let mut right = vec![0; 2048];
        let pos = u64::from(vertex / 2) * 4096 + u64::from(vertex % 2) * 2048;
        x.sketches.read_at(&a, pos, &mut left).unwrap();
        y.sketches.read_at(&a, pos, &mut right).unwrap();
        assert_eq!(left, right);
    }
    assert_eq!(
        query(&x, &a, &[66], &mut w),
        CutSample::Edge { u: 0, v: 66 }
    );
}
#[test]
fn input_bounds_foreign_owners_and_capacity_reject_before_mutation() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut b = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    assert!(ExternalGraphSketch::new(&mut a, 0, 1).is_err());
    assert!(ExternalGraphSketch::new(&mut a, GRAPH_MAX_VERTICES + 1, 1).is_err());
    let mut g = ExternalGraphSketch::new(&mut a, 12, 10).unwrap();
    for changes in [
        vec![update(0, 0, EdgeChange::Insert)],
        vec![update(0, 12, EdgeChange::Insert)],
        vec![update(0, 1, EdgeChange::Insert); 257],
    ] {
        assert!(g.ingest(&mut a, &changes, &mut w).is_err());
        assert_eq!(g.pending_endpoints(), 0);
        assert_eq!(g.allocated_blocks(), 0);
        assert_eq!(g.revision(), 0);
    }
    assert!(
        g.ingest_with_scratch(
            &mut a,
            &[update(0, 1, EdgeChange::Insert)],
            &mut [GraphBatchEntry::default(); 1],
            &mut w
        )
        .is_err()
    );
    assert!(
        g.ingest(&mut b, &[update(0, 1, EdgeChange::Insert)], &mut w)
            .is_err()
    );
    assert!(g.flush(&mut a, 0, &mut w).is_err());
    assert!(g.flush(&mut a, 129, &mut w).is_err());
    for cut in [vec![3, 2], vec![1, 1], vec![12]] {
        assert!(
            g.sample_cut(&a, &cut, &mut CutScratch::new(), &mut w)
                .is_err()
        );
    }
    assert!(
        g.sample_cut(&b, &[0], &mut CutScratch::new(), &mut w)
            .is_err()
    );
    assert_eq!(g.allocated_blocks(), 0);
    assert_eq!(g.revision(), 0);
}

#[derive(Default)]
struct Calls {
    reads: Vec<(u64, usize)>,
    writes: Vec<(u64, usize)>,
}
struct Counted {
    bytes: VecMemory,
    calls: Rc<RefCell<Calls>>,
}

#[test]
fn immediate_flush_reads_only_saved_prefix_and_reports_actual_provider_traffic() {
    for prefix in [0usize, 3, 15] {
        let calls = Rc::new(RefCell::new(Calls::default()));
        let mut arena = Arena::format(Counted {
            bytes: VecMemory::new(),
            calls: calls.clone(),
        })
        .unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let mut graph = ExternalGraphSketch::new(&mut arena, 32, 123).unwrap();
        let edges: Vec<_> = (2..18).map(|v| update(0, v, EdgeChange::Insert)).collect();
        if prefix != 0 {
            graph.ingest(&mut arena, &edges[..prefix], &mut w).unwrap();
        }
        *calls.borrow_mut() = Calls::default();
        let stats = graph.ingest(&mut arena, &edges[prefix..], &mut w).unwrap();
        assert_eq!(stats.groups_flushed, 1);
        assert_eq!(stats.endpoint_updates, ((16 - prefix) * 2) as u32);
        assert_eq!(graph.counts[0], 0);
        assert_eq!(graph.pending_endpoints(), 16);
        let observed = calls.borrow();
        assert_eq!(stats.read_calls as usize, observed.reads.len());
        assert_eq!(stats.write_calls as usize, observed.writes.len());
        assert_eq!(
            stats.bytes_read,
            observed.reads.iter().map(|&(_, n)| n as u64).sum::<u64>()
        );
        assert_eq!(
            stats.bytes_written,
            observed.writes.iter().map(|&(_, n)| n as u64).sum::<u64>()
        );
        let expected_reads = if prefix == 0 {
            vec![NODE_BYTES]
        } else {
            vec![prefix * ENDPOINT_BYTES, NODE_BYTES]
        };
        assert_eq!(
            observed.reads.iter().map(|&(_, n)| n).collect::<Vec<_>>(),
            expected_reads
        );
        assert!(
            !observed
                .writes
                .iter()
                .any(|&(at, n)| at % 65536 == 0 && n == (16 - prefix) * ENDPOINT_BYTES)
        );
        drop(observed);
        drain(&mut graph, &mut arena, &mut w);
        for vertex in 2..18 {
            assert_eq!(
                query(&graph, &arena, &[vertex], &mut w),
                CutSample::Edge { u: 0, v: vertex }
            );
        }
    }
}
// SAFETY: unique provider; shared observation logs never expose byte mutation.
unsafe impl Memory for Counted {
    fn len(&self) -> u64 {
        self.bytes.len()
    }
    fn grow_to(&mut self, n: u64) -> Result<()> {
        self.bytes.grow_to(n)
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        self.calls.borrow_mut().reads.push((at, out.len()));
        self.bytes.read(at, out)
    }
    fn write(&mut self, at: u64, bytes: &[u8]) -> Result<()> {
        self.calls.borrow_mut().writes.push((at, bytes.len()));
        self.bytes.write(at, bytes)
    }
}
#[test]
fn extraction_uses_one_bounding_span_per_group_and_drop_releases_owners() {
    let calls = Rc::new(RefCell::new(Calls::default()));
    let mut a = Arena::format(Counted {
        bytes: VecMemory::new(),
        calls: calls.clone(),
    })
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut g = ExternalGraphSketch::new(&mut a, 12, 2).unwrap();
    g.ingest(
        &mut a,
        &[
            update(0, 1, EdgeChange::Insert),
            update(1, 2, EdgeChange::Insert),
        ],
        &mut w,
    )
    .unwrap();
    drain(&mut g, &mut a, &mut w);
    *calls.borrow_mut() = Calls::default();
    let result = g
        .sample_cut(&a, &[0, 1, 2], &mut CutScratch::new(), &mut w)
        .unwrap();
    assert_eq!(result.groups_read, 2);
    assert_eq!(result.bytes_read, 6144);
    let calls_ref = calls.borrow();
    assert_eq!(calls_ref.reads.len(), 2);
    assert_eq!(calls_ref.reads[0].0 % 4096, 0);
    assert_eq!(calls_ref.reads[0].1, 4096);
    assert_eq!(calls_ref.reads[1].0 % 4096, 0);
    assert_eq!(calls_ref.reads[1].1, 2048);
    assert!(calls_ref.writes.is_empty());
    drop(calls_ref);
    let root = a.root();
    assert_eq!(root.allocated_blocks(), 2);
    drop(g);
    assert_eq!(root.allocated_blocks(), 0);
}

struct FailWrite<'a> {
    inner: &'a mut dyn Storage,
}
impl Storage for FailWrite<'_> {
    fn root(&self) -> crate::Root {
        self.inner.root()
    }
    fn allocate(&mut self, id: crate::CollectionId) -> Result<crate::Block> {
        self.inner.allocate(id)
    }
    fn validate(&self, id: crate::CollectionId) -> Result<()> {
        self.inner.validate(id)
    }
    fn read(&self, block: crate::BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(block, at, out)
    }
    fn write(&mut self, _block: crate::BlockRef<'_>, _at: u64, _bytes: &[u8]) -> Result<()> {
        Err(Error::Capacity)
    }
    fn read_collection(
        &self,
        block: crate::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.inner.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        _block: crate::CollectionBlockRef<'_>,
        _at: u64,
        _bytes: &[u8],
    ) -> Result<()> {
        Err(Error::Capacity)
    }
}
#[test]
fn mutation_fault_traps_instead_of_returning_a_partial_success() {
    let mut a = Arena::format(VecMemory::new()).unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut g = ExternalGraphSketch::new(&mut a, 4, 8).unwrap();
    let trapped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        g.ingest(
            &mut FailWrite { inner: &mut a },
            &[update(0, 1, EdgeChange::Insert)],
            &mut w,
        )
    }));
    assert!(trapped.is_err());
    // An aborted native image is discarded; this does not simulate IC rollback.
}

#[test]
fn prefix_cuts_equal_scalar_samples_for_arbitrary_graphs_and_vertices() {
    for seed in [0, 1, 57, u64::MAX] {
        let mut a = Arena::format(VecMemory::new()).unwrap();
        let mut buffer = NodeBuffer::new();
        let mut w = buffer.workspace();
        let mut g = ExternalGraphSketch::new(&mut a, 97, seed).unwrap();
        let mut edges = BTreeSet::new();
        for u in 0..79u32 {
            for v in [(u * 17 + 13) % 79, (u * 19 + 3) % 79] {
                if u != v {
                    edges.insert((u.min(v), u.max(v)));
                }
            }
        }
        let updates: Vec<_> = edges
            .iter()
            .map(|&(u, v)| update(u, v, EdgeChange::Insert))
            .collect();
        for batch in updates.chunks(GRAPH_MAX_BATCH) {
            g.ingest(&mut a, batch, &mut w).unwrap();
        }
        drain(&mut g, &mut a, &mut w);
        for phase in 0..2 {
            for vertices in [
                (0..97).collect::<Vec<_>>(),
                (0..97).filter(|v| v % 3 != 0).collect(),
                vec![1, 2, 7, 8, 18, 30, 78, 79, 95, 96],
                vec![],
            ] {
                let prefixes: Vec<_> = (0..=vertices.len() as u32).flat_map(|n| [n, n]).collect();
                let expected: Vec<_> = prefixes
                    .iter()
                    .map(|&n| query(&g, &a, &vertices[..n as usize], &mut w))
                    .collect();
                let mut output = vec![CutSample::NoSample; prefixes.len()];
                let stats = g
                    .sample_prefixes(
                        &a,
                        &vertices,
                        &prefixes,
                        &mut output,
                        &mut CutScratch::new(),
                        &mut w,
                    )
                    .unwrap();
                assert_eq!(output, expected, "seed={seed}, phase={phase}");
                assert_eq!(stats.queries as usize, prefixes.len());
                assert_eq!(stats.revision, g.revision());
                assert!(stats.bytes_read <= vertices.len() as u64 * GRAPH_VERTEX_BYTES as u64);
            }
            if phase == 0 {
                let removals: Vec<_> = edges
                    .iter()
                    .step_by(3)
                    .map(|&(u, v)| update(u, v, EdgeChange::Delete))
                    .collect();
                g.ingest(&mut a, &removals, &mut w).unwrap();
                drain(&mut g, &mut a, &mut w);
            }
        }
    }
}

#[test]
fn prefix_cuts_read_each_group_once_and_reject_before_output_changes() {
    let calls = Rc::new(RefCell::new(Calls::default()));
    let mut a = Arena::format(Counted {
        bytes: VecMemory::new(),
        calls: calls.clone(),
    })
    .unwrap();
    let mut buffer = NodeBuffer::new();
    let mut w = buffer.workspace();
    let mut g = ExternalGraphSketch::new(&mut a, 12, 7).unwrap();
    let vertices = [0, 1, 2, 3, 7, 8, 11];
    let prefixes = [0, 1, 2, 2, 3, 4, 5, 6, 7];
    let mut output = [CutSample::NoSample; 9];
    g.ingest(
        &mut a,
        &[
            update(0, 1, EdgeChange::Insert),
            update(1, 2, EdgeChange::Insert),
        ],
        &mut w,
    )
    .unwrap();
    assert!(
        g.sample_prefixes(
            &a,
            &vertices,
            &prefixes,
            &mut output,
            &mut CutScratch::new(),
            &mut w
        )
        .is_err()
    );
    drain(&mut g, &mut a, &mut w);
    *calls.borrow_mut() = Calls::default();
    let stats = g
        .sample_prefixes(
            &a,
            &vertices,
            &prefixes,
            &mut output,
            &mut CutScratch::new(),
            &mut w,
        )
        .unwrap();
    assert_eq!(stats.groups_read, 5);
    assert_eq!(stats.bytes_read, 7 * GRAPH_VERTEX_BYTES as u64);
    let calls_ref = calls.borrow();
    assert_eq!(calls_ref.reads.len(), 5);
    assert_eq!(
        calls_ref.reads.iter().map(|r| r.1).collect::<Vec<_>>(),
        vec![4096, 4096, 2048, 2048, 2048]
    );
    assert!(calls_ref.writes.is_empty());
    drop(calls_ref);
    let sentinel = CutSample::Edge { u: u32::MAX, v: 0 };
    let mut invalid_output = [sentinel; 2];
    for (vertices, prefixes) in [
        (&[2, 1][..], &[0, 1][..]),
        (&[1, 1][..], &[0, 1][..]),
        (&[12][..], &[0, 1][..]),
        (&[0, 1][..], &[2, 1][..]),
        (&[0, 1][..], &[0, 3][..]),
    ] {
        assert!(
            g.sample_prefixes(
                &a,
                vertices,
                prefixes,
                &mut invalid_output,
                &mut CutScratch::new(),
                &mut w
            )
            .is_err()
        );
        assert_eq!(invalid_output, [sentinel; 2]);
    }
    let foreign = Arena::format(VecMemory::new()).unwrap();
    assert!(
        g.sample_prefixes(
            &foreign,
            &vertices,
            &prefixes[..2],
            &mut invalid_output,
            &mut CutScratch::new(),
            &mut w
        )
        .is_err()
    );
    assert_eq!(invalid_output, [sentinel; 2]);
    assert!(
        g.sample_prefixes(
            &a,
            &vertices,
            &prefixes[..1],
            &mut invalid_output,
            &mut CutScratch::new(),
            &mut w
        )
        .is_err()
    );
    assert_eq!(
        g.sample_prefixes(&a, &[], &[], &mut [], &mut CutScratch::new(), &mut w)
            .unwrap()
            .queries,
        0
    );
}
