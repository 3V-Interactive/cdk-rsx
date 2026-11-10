mod graph_support;

use cdk_rsx_collections_minima::{
    Block, CollectionId, Error, NodeBuffer, Result, Root, Storage,
    graph::{Direction, EdgeKey, GraphEdge, GraphMut, GraphRead, delta::DeltaGraph},
};
use cdk_rsx_engine_minima::{BlockRef, CollectionBlockRef};
use core::cell::Cell;
use graph_support::{Oracle, assert_graph, neighbors, storage};

#[test]
fn shared_independent_oracle() -> Result<()> {
    graph_support::exercise_mutable(DeltaGraph::new)
}

#[test]
fn matched_topology_traffic_matrix() -> Result<()> {
    graph_support::traffic_matrix("delta", DeltaGraph::new)
}

fn edge(target: u64, weight: u32) -> GraphEdge {
    GraphEdge {
        target,
        relation: 0,
        weight,
    }
}

struct RejectRead<'a> {
    inner: &'a mut dyn Storage,
    reads: Cell<usize>,
    fail_at: usize,
    writes: usize,
}

impl RejectRead<'_> {
    fn before_read(&self) -> Result<()> {
        let reads = self.reads.get() + 1;
        self.reads.set(reads);
        if reads == self.fail_at {
            return Err(Error::Corrupt("injected preflight read failure"));
        }
        Ok(())
    }
}

impl Storage for RejectRead<'_> {
    fn root(&self) -> Root {
        self.inner.root()
    }
    fn allocate(&mut self, owner: CollectionId) -> Result<Block> {
        self.inner.allocate(owner)
    }
    fn validate(&self, owner: CollectionId) -> Result<()> {
        self.inner.validate(owner)
    }
    fn read(&self, block: BlockRef<'_>, at: u64, out: &mut [u8]) -> Result<()> {
        self.before_read()?;
        self.inner.read(block, at, out)
    }
    fn write(&mut self, block: BlockRef<'_>, at: u64, bytes: &[u8]) -> Result<()> {
        self.writes += 1;
        self.inner.write(block, at, bytes)
    }
    fn read_collection(
        &self,
        block: CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.before_read()?;
        self.inner.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        block: CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> Result<()> {
        self.writes += 1;
        self.inner.write_collection(block, at, bytes)
    }
}

#[test]
fn reverse_preflight_read_failure_precedes_all_mutation() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = DeltaGraph::new(&mut arena, 8, true)?;
    graph.upsert(&mut arena, 0, edge(1, 7), &mut workspace)?;
    let revision = graph.revision();
    let blocks = graph.block_count();
    // Outgoing root/leaf and incoming root/leaf are all read before changing
    // either index. This specifically injects the final reverse preflight read.
    for fail_at in 1..=4 {
        counter.reset();
        let mut fault = RejectRead {
            inner: &mut arena,
            reads: Cell::new(0),
            fail_at,
            writes: 0,
        };
        assert!(
            graph
                .upsert(&mut fault, 0, edge(1, 99), &mut workspace)
                .is_err()
        );
        assert_eq!(fault.writes, 0);
        assert_eq!(graph.revision(), revision);
        assert_eq!(graph.block_count(), blocks);
        assert_eq!(graph.edge_count(), 1);
        assert!(counter.counts().writes.is_empty());
        assert_eq!(
            graph.edge(&arena, 0, edge(1, 0).key(), &mut workspace)?,
            Some(7)
        );
    }
    let incoming = neighbors(
        &graph,
        &arena,
        1,
        Direction::Incoming,
        None,
        None,
        &mut workspace,
    )?;
    assert_eq!(incoming, [edge(0, 7)]);
    Ok(())
}

#[test]
fn branched_reverse_preflight_read_failures_precede_all_mutation() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = DeltaGraph::new(&mut arena, 256, true)?;
    let mut oracle = Oracle::default();
    for vertex in 0..256 {
        for (source, value) in [(0, edge(vertex, 7)), (vertex, edge(1, 17))] {
            graph.upsert(&mut arena, source, value, &mut workspace)?;
            oracle.upsert(source, value);
        }
    }
    counter.reset();
    assert_eq!(
        graph.edge(&arena, 0, edge(1, 0).key(), &mut workspace)?,
        Some(7)
    );
    let outgoing_reads = counter.counts().reads.len();
    counter.reset();
    let mut output = [GraphEdge::default(); 1];
    let page = graph.neighbors_into(
        &arena,
        1,
        Direction::Incoming,
        None,
        None,
        &mut output,
        &mut workspace,
    )?;
    assert_eq!(page.written, 1);
    assert_eq!(output[0], edge(0, 7));
    let incoming_reads = counter.counts().reads.len();
    assert!(outgoing_reads > 3 && incoming_reads > 3);
    let revision = graph.revision();
    let blocks = graph.block_count();
    for fail_at in 1..=outgoing_reads + incoming_reads {
        counter.reset();
        let mut fault = RejectRead {
            inner: &mut arena,
            reads: Cell::new(0),
            fail_at,
            writes: 0,
        };
        assert!(
            graph
                .upsert(&mut fault, 0, edge(1, 99), &mut workspace)
                .is_err()
        );
        assert_eq!(fault.writes, 0, "preflight read {fail_at}");
        assert!(counter.counts().writes.is_empty());
        assert_eq!(graph.revision(), revision);
        assert_eq!(graph.block_count(), blocks);
        assert_eq!(graph.edge_count(), oracle.edges.len() as u64);
    }
    assert_graph(&graph, &arena, &oracle, &mut workspace)
}

#[test]
fn compact_pending_subtree_scan_reads_each_directory_branch_once() -> Result<()> {
    assert_eq!(DeltaGraph::PATH_SCRATCH_BYTES, 776);
    assert_eq!(DeltaGraph::MERGE_SCRATCH_BYTES, 512);
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = DeltaGraph::new(&mut arena, 2_048, false)?;
    let mut expected = Vec::new();
    for step in 0..2_048 {
        let target = step * 641 % 2_048;
        let value = GraphEdge {
            target,
            relation: target as u32 % 7,
            weight: !target as u32,
        };
        graph.upsert(&mut arena, 0, value, &mut workspace)?;
        expected.push(value);
    }
    expected.sort_unstable_by_key(|edge| edge.key());
    let mut output = vec![GraphEdge::default(); expected.len()];
    counter.reset();
    let page = graph.neighbors_into(
        &arena,
        0,
        Direction::Outgoing,
        None,
        None,
        &mut output,
        &mut workspace,
    )?;
    assert_eq!(page.written, expected.len());
    assert!(!page.has_more);
    assert_eq!(output, expected);
    let traffic = counter.counts();
    let segments = graph.segment_count() as usize;
    assert!(segments > 64);
    assert_eq!(
        traffic.reads.iter().filter(|(_, len)| *len == 32).count(),
        segments - 1
    );
    assert_eq!(
        traffic.reads.iter().filter(|(_, len)| *len == 512).count(),
        segments
    );
    assert_eq!(traffic.reads.len(), 1 + (segments - 1) + segments);
    assert!(traffic.writes.is_empty());
    Ok(())
}

#[test]
fn bounded_delta_traffic_and_tombstones_keep_all_weight_bits() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = DeltaGraph::new(&mut arena, 64, false)?;
    let mut oracle = Oracle::default();
    for target in 0..20 {
        let value = edge(target, target as u32);
        assert_eq!(
            graph.upsert(&mut arena, 0, value, &mut workspace)?,
            oracle.upsert(0, value)
        );
    }
    let mut cursor = graph.begin_compaction(0, Direction::Outgoing)?;
    graph.compact_step(&mut arena, &mut cursor, 1, &mut workspace)?;
    let revision = graph.revision();

    counter.reset();
    let value = edge(7, 700);
    assert_eq!(
        graph.upsert(&mut arena, 0, value, &mut workspace)?,
        oracle.upsert(0, value)
    );
    let traffic = counter.counts();
    assert_eq!(
        traffic
            .reads
            .iter()
            .map(|(_, len)| *len)
            .collect::<Vec<_>>(),
        [8, 512]
    );
    assert_eq!(
        traffic
            .writes
            .iter()
            .map(|(_, len)| *len)
            .collect::<Vec<_>>(),
        [16, 8]
    );
    assert_eq!(traffic.grows, 0);
    println!(
        "delta-initial overwrite reads={} read_bytes={} writes={} write_bytes={} blocks={} descriptor={}",
        traffic.reads.len(),
        traffic.read_bytes(),
        traffic.writes.len(),
        traffic.write_bytes(),
        graph.block_count(),
        core::mem::size_of::<DeltaGraph>()
    );

    // Overwriting the same identity occupies the same update slot.
    for weight in [0, u32::MAX, 77] {
        counter.reset();
        let value = edge(7, weight);
        assert_eq!(
            graph.upsert(&mut arena, 0, value, &mut workspace)?,
            oracle.upsert(0, value)
        );
        assert_eq!(counter.counts().write_bytes(), 24);
    }
    for target in 1..=3 {
        let value = edge(target, 1_000 + target as u32);
        assert_eq!(
            graph.upsert(&mut arena, 0, value, &mut workspace)?,
            oracle.upsert(0, value)
        );
    }
    // A fifth distinct change consolidates only this one fixed segment.
    counter.reset();
    let value = edge(4, 1004);
    assert_eq!(
        graph.upsert(&mut arena, 0, value, &mut workspace)?,
        oracle.upsert(0, value)
    );
    assert_eq!(counter.counts().write_bytes(), DeltaGraph::SEGMENT_BYTES);
    assert_eq!(counter.counts().writes.len(), 1);
    assert_eq!(graph.revision(), revision + 8);

    for weight in [0, u32::MAX] {
        let value = edge(7, weight);
        assert_eq!(
            graph.upsert(&mut arena, 0, value, &mut workspace)?,
            oracle.upsert(0, value)
        );
        assert_eq!(
            graph.remove(&mut arena, 0, value.key(), &mut workspace)?,
            oracle.remove(0, value.key())
        );
        assert_eq!(graph.edge(&arena, 0, value.key(), &mut workspace)?, None);
    }
    let value = edge(7, 0);
    assert_eq!(
        graph.upsert(&mut arena, 0, value, &mut workspace)?,
        oracle.upsert(0, value)
    );
    let revision = graph.revision();
    counter.reset();
    assert_eq!(graph.upsert(&mut arena, 0, value, &mut workspace)?, Some(0));
    assert_eq!(
        graph.remove(&mut arena, 0, edge(50, 0).key(), &mut workspace)?,
        None
    );
    assert_eq!(graph.revision(), revision);
    assert!(counter.counts().writes.is_empty());
    assert_graph(&graph, &arena, &oracle, &mut workspace)
}

#[test]
fn compaction_budget_and_revision_bound_cursors() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = DeltaGraph::new(&mut arena, 512, true)?;
    let mut oracle = Oracle::default();
    for target in (0..400).rev() {
        let value = edge(target, target as u32);
        graph.upsert(&mut arena, 0, value, &mut workspace)?;
        oracle.upsert(0, value);
    }
    for target in (0..400).step_by(7) {
        let value = edge(target, !target as u32);
        graph.upsert(&mut arena, 0, value, &mut workspace)?;
        oracle.upsert(0, value);
    }
    let identity = graph.identity();
    let revision = graph.revision();
    let mut cursor = graph.begin_compaction(0, Direction::Outgoing)?;
    counter.reset();
    let zero = graph.compact_step(&mut arena, &mut cursor, 0, &mut workspace)?;
    assert_eq!(zero.examined, 0);
    assert!(!zero.done);
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    let mut examined = 0;
    loop {
        counter.reset();
        let progress = graph.compact_step(&mut arena, &mut cursor, 1, &mut workspace)?;
        examined += progress.examined;
        let traffic = counter.counts();
        assert!(progress.examined <= 1);
        assert!(progress.consolidated <= progress.examined);
        assert_eq!(
            traffic.reads.iter().filter(|(_, len)| *len == 512).count(),
            progress.examined
        );
        assert_eq!(traffic.write_bytes(), progress.consolidated * 512);
        assert_eq!(graph.identity(), identity);
        assert_eq!(graph.revision(), revision);
        if progress.done {
            break;
        }
    }
    assert!(examined > 10);
    assert_graph(&graph, &arena, &oracle, &mut workspace)?;

    let mut cursor = graph.begin_compaction(0, Direction::Outgoing)?;
    // Equal replay remains compatible with an in-progress maintenance cursor.
    let value = edge(1, oracle.edges[&(0, 0, 1)]);
    graph.upsert(&mut arena, 0, value, &mut workspace)?;
    graph.compact_step(&mut arena, &mut cursor, 1, &mut workspace)?;
    graph.upsert(&mut arena, 0, edge(1, 123_456), &mut workspace)?;
    counter.reset();
    assert!(matches!(
        graph.compact_step(&mut arena, &mut cursor, 1, &mut workspace),
        Err(Error::InvalidInput(_))
    ));
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());

    let mut other = DeltaGraph::new(&mut arena, 512, true)?;
    let mut foreign = graph.begin_compaction(0, Direction::Outgoing)?;
    counter.reset();
    assert!(
        other
            .compact_step(&mut arena, &mut foreign, 1, &mut workspace)
            .is_err()
    );
    assert!(counter.counts().writes.is_empty());
    let mut growth_cursor = graph.begin_compaction(0, Direction::Outgoing)?;
    graph.grow_vertices(&mut arena, 513, &mut workspace)?;
    assert!(
        graph
            .compact_step(&mut arena, &mut growth_cursor, 1, &mut workspace)
            .is_err()
    );
    Ok(())
}

#[test]
fn empty_segments_and_directory_nodes_are_reused_across_churn() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = DeltaGraph::new(&mut arena, 1_025, true)?;
    let mut populated_blocks = None;
    for round in 0..4 {
        let mut oracle = Oracle::default();
        counter.reset();
        for step in 0..1_024u64 {
            // Permuted keys exercise both AVL rotation directions, not just a
            // monotonic append path. Relation labels include the full u32 range.
            let target = step * 641 % 1_024;
            let value = GraphEdge {
                target,
                relation: if target % 2 == 0 { 0 } else { u32::MAX },
                weight: round,
            };
            assert_eq!(
                graph.upsert(&mut arena, 0, value, &mut workspace)?,
                oracle.upsert(0, value)
            );
        }
        if let Some(blocks) = populated_blocks {
            assert_eq!(graph.block_count(), blocks);
            assert_eq!(counter.counts().grows, 0, "freed slots must be reused");
        } else {
            populated_blocks = Some(graph.block_count());
        }
        assert_graph(&graph, &arena, &oracle, &mut workspace)?;
        for step in 0..1_024u64 {
            let target = step * 389 % 1_024;
            let key = EdgeKey {
                target,
                relation: if target % 2 == 0 { 0 } else { u32::MAX },
            };
            assert_eq!(
                graph.remove(&mut arena, 0, key, &mut workspace)?,
                oracle.remove(0, key)
            );
        }
        assert_eq!(graph.edge_count(), 0);
        assert_eq!(graph.segment_count(), 0);
        assert!(
            neighbors(
                &graph,
                &arena,
                0,
                Direction::Outgoing,
                None,
                None,
                &mut workspace
            )?
            .is_empty()
        );
        assert_graph(&graph, &arena, &oracle, &mut workspace)?;
    }
    Ok(())
}

#[test]
fn arbitrary_anchors_zero_output_growth_and_rejections_precede_mutation() -> Result<()> {
    let (mut arena, counter) = storage();
    let mut buffer = NodeBuffer::new();
    let mut workspace = buffer.workspace();
    let mut graph = DeltaGraph::new(&mut arena, 16, false)?;
    for target in 0..16 {
        for relation in [0, 7, u32::MAX] {
            graph.upsert(
                &mut arena,
                0,
                GraphEdge {
                    target,
                    relation,
                    weight: 0,
                },
                &mut workspace,
            )?;
        }
    }
    assert!(
        graph
            .neighbors_into(
                &arena,
                0,
                Direction::Outgoing,
                Some(0),
                None,
                &mut [],
                &mut workspace
            )?
            .has_more
    );
    let mut output = [GraphEdge::default(); 32];
    let page = graph.neighbors_into(
        &arena,
        0,
        Direction::Outgoing,
        Some(7),
        Some(EdgeKey {
            relation: 1,
            target: u64::MAX,
        }),
        &mut output,
        &mut workspace,
    )?;
    assert_eq!(page.written, 16);
    assert_eq!(output[0].target, 0);
    assert!(!page.has_more);
    let page = graph.neighbors_into(
        &arena,
        0,
        Direction::Outgoing,
        None,
        Some(EdgeKey {
            relation: u32::MAX,
            target: u64::MAX,
        }),
        &mut [],
        &mut workspace,
    )?;
    assert!(!page.has_more);

    let revision = graph.revision();
    counter.reset();
    for target in [16, u64::MAX] {
        assert!(
            graph
                .upsert(&mut arena, 0, edge(target, 0), &mut workspace)
                .is_err()
        );
        assert!(
            graph
                .remove(&mut arena, target, edge(0, 0).key(), &mut workspace)
                .is_err()
        );
    }
    assert!(graph.grow_vertices(&mut arena, 15, &mut workspace).is_err());
    assert!(
        graph
            .grow_vertices(&mut arena, u64::MAX, &mut workspace)
            .is_err()
    );
    assert!(
        graph
            .neighbors_into(
                &arena,
                0,
                Direction::Incoming,
                None,
                None,
                &mut output,
                &mut workspace
            )
            .is_err()
    );
    assert_eq!(graph.revision(), revision);
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    assert_eq!(counter.counts().grows, 0);

    // New vertex roots in an existing block need no initialization reads or
    // writes and cannot cause a graph rebuild.
    graph.grow_vertices(&mut arena, 4_096, &mut workspace)?;
    assert_eq!(graph.revision(), revision + 1);
    assert!(counter.counts().reads.is_empty());
    assert!(counter.counts().writes.is_empty());
    assert_eq!(counter.counts().grows, 0);
    assert_eq!(
        graph.edge(&arena, 0, edge(0, 0).key(), &mut workspace)?,
        Some(0)
    );
    assert_eq!(
        graph.edge(&arena, 4_095, edge(0, 0).key(), &mut workspace)?,
        None
    );
    graph.grow_vertices(&mut arena, 4_097, &mut workspace)?;
    assert_eq!(
        graph.edge(&arena, 4_096, edge(0, 0).key(), &mut workspace)?,
        None
    );
    Ok(())
}
