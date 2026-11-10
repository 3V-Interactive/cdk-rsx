//! Buffered external vertex sketches with bounded cut-edge extraction.
//!
//! This implements a fixed-width GF(2) cutset-sampling instance of the
//! vertex-based transformation in Bender et al., *The Case for External Graph
//! Sketching*, sections 4.1–4.2 and 5:
//! <https://arxiv.org/html/2504.17563v1>. Each edge contributes only to its two
//! endpoint sketches; summing a vertex subset cancels every internal edge.
//! Four domain-seeded rows and 32 geometric sampling levels use
//! XOR edge IDs and XOR 64-bit checksums. A verified singleton yields an edge
//! crossing the requested cut. No adjacency list or complete edge set is stored.
//!
//! The stream is a strict simple undirected graph: insert an absent edge or
//! delete a present edge exactly once. The caller authorizes this against its
//! exact graph. As in the paper's transformation, this sketch cannot check edge
//! multiplicities. Insert/delete are the same GF(2) toggle; duplicates violate
//! the contract. Self loops, out-of-range vertices and oversized batches reject.
//!
//! Endpoint copies are sorted into bounded group batches. Two 2 KiB vertex
//! sketches occupy one aligned 4 KiB node. Each group has a durable 16-endpoint
//! update buffer; full buffers flush immediately, and remaining buffers drain
//! with explicit bounded progress. Counts, flushing cursors and immutable hash
//! configuration are retained with the two owning Minima collections.
//!
//! This supports cutset sampling, not the paper's complete Boruvka connectivity,
//! MST, sparsification or external sorting algorithms. Online bounded routing
//! is not the paper's unbounded external permutation and inherits no asymptotic
//! I/O optimality claim. NoSample means no verified singleton was found, not
//! that the cut is empty. Seeded XXH64 is noncryptographic; no malicious-input
//! probability guarantee is claimed. See `graph_sketch_provenance.md`.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("graph_sketch.rs");

use crate::hash::{XXH64_POLICY, Xxh64Word};
use crate::{Collection, Error, Fixed, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

pub const GRAPH_MAX_VERTICES: u32 = 4096;
pub const GRAPH_ROWS: usize = 4;
pub const GRAPH_LEVELS: usize = 32;
pub const GRAPH_VERTEX_BYTES: usize = GRAPH_ROWS * GRAPH_LEVELS * 16;
pub const GRAPH_VERTICES_PER_GROUP: usize = NODE_BYTES / GRAPH_VERTEX_BYTES;
pub const GRAPH_MAX_BATCH: usize = 256;
pub const GRAPH_BUFFER_ENDPOINTS: usize = 16;
pub const GRAPH_MAX_FLUSH_GROUPS: u32 = 128;
pub const GRAPH_MAX_PREFIX_QUERIES: usize = 4096;
const MAX_GROUPS: usize = GRAPH_MAX_VERTICES as usize / GRAPH_VERTICES_PER_GROUP;
const BUFFER_STRIDE: u64 = 256;
const ENDPOINT_BYTES: usize = 12;
const BUFFER_BYTES: usize = GRAPH_BUFFER_ENDPOINTS * ENDPOINT_BYTES;
const CHECKSUM_DOMAIN: u64 = 0xa409_3822_299f_31d0;
const ROW_DOMAINS: [u64; GRAPH_ROWS] = [
    0x243f_6a88_85a3_08d3,
    0x1319_8a2e_0370_7344,
    0x082e_fa98_ec4e_6c89,
    0x4528_21e6_38d0_1377,
];
const _: () = {
    assert!(GRAPH_VERTEX_BYTES == 2048);
    assert!(GRAPH_VERTICES_PER_GROUP == 2);
    assert!(BUFFER_BYTES <= BUFFER_STRIDE as usize);
    assert!(NODE_BYTES.is_multiple_of(BUFFER_STRIDE as usize));
};

pub const GRAPH_SKETCH_POLICY: [u8; 32] = crate::contract(
    "MinimaExternalVertexCutset/gf2/4x32/u32-pairs/v1",
    &[],
    &[crate::MINIMA_POLICY, SOURCE_POLICY, XXH64_POLICY],
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeChange {
    Insert,
    Delete,
}

/// The caller must authorize each change against its exact simple graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeUpdate {
    pub u: u32,
    pub v: u32,
    pub change: EdgeChange,
}

/// Transient caller-owned grouping scratch. Contents confer no retained access.
#[derive(Clone, Copy, Debug, Default)]
pub struct GraphBatchEntry {
    vertex: u32,
    edge: u64,
}

/// Provider traffic excluding allocator initialization and zeroing. These are
/// byte/call counts, not metered pages or IC instructions. Buffers are read in
/// exact occupied spans and sketches are read/written as aligned 4 KiB nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphIoStats {
    pub endpoint_updates: u32,
    pub groups_flushed: u32,
    pub read_calls: u32,
    pub write_calls: u32,
    pub bytes_read: u64,
    pub bytes_written: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphFlushProgress {
    pub done: bool,
    pub groups_visited: u32,
    pub pending_endpoints: u32,
    pub io: GraphIoStats,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutSample {
    Edge {
        u: u32,
        v: u32,
    },
    /// Random sampling found no verified singleton. This is not an empty-cut
    /// certificate; callers may use an independently seeded sketch or exact data.
    NoSample,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutQueryResult {
    pub sample: CutSample,
    pub revision: u64,
    pub groups_read: u32,
    pub bytes_read: u64,
}

/// Actual provider traffic for a batch of nested vertex-prefix cuts. This
/// counts shared reads once, rather than summing hypothetical scalar reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CutPrefixStats {
    pub queries: u32,
    pub revision: u64,
    pub groups_read: u32,
    pub bytes_read: u64,
}

/// Borrowed query scratch, 2 KiB of transient inline XOR accumulators.
pub struct CutScratch {
    cells: [u64; GRAPH_VERTEX_BYTES / 8],
}
impl CutScratch {
    pub const fn new() -> Self {
        Self {
            cells: [0; GRAPH_VERTEX_BYTES / 8],
        }
    }
}
impl Default for CutScratch {
    fn default() -> Self {
        Self::new()
    }
}

/// Move-only descriptor. Keep this and the shared Root in private root-attached
/// Nyxus Data. All counts/progress are inline; no Global Vec, provider, borrowed
/// workspace or callback is retained. Buffers and sketches own disjoint blocks
/// through the same Minima authority. Drop retires only these two owners.
#[repr(C)]
pub struct ExternalGraphSketch {
    sketches: Collection,
    buffers: Collection,
    seed: u64,
    revision: u64,
    vertices: u32,
    pending: u32,
    flush_cursor: u32,
    flushing: bool,
    counts: [u8; MAX_GROUPS],
}
// SAFETY: two retained Collection owners plus complete inline interpretation
// and bounded buffer progress. No transient or externally owned storage.
unsafe impl NyxusData for ExternalGraphSketch {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl ExternalGraphSketch {
    pub const CONTRACT: [u8; 32] = GRAPH_SKETCH_POLICY;
    /// Lazy payloads; at 4,096 vertices, maximum allocated sketch capacity is
    /// 8 MiB plus 512 KiB of update buffers, in separate 64 KiB owner blocks.
    pub fn new(storage: &mut dyn Storage, vertices: u32, seed: u64) -> Result<Self> {
        if vertices == 0 || vertices > GRAPH_MAX_VERTICES {
            return Err(Error::Capacity);
        }
        Ok(Self {
            sketches: Collection::new(storage)?,
            buffers: Collection::new(storage)?,
            seed,
            revision: 0,
            vertices,
            pending: 0,
            flush_cursor: 0,
            flushing: false,
            counts: [0; MAX_GROUPS],
        })
    }
    pub fn vertices(&self) -> u32 {
        self.vertices
    }
    pub fn seed(&self) -> u64 {
        self.seed
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn pending_endpoints(&self) -> u32 {
        self.pending
    }
    pub fn allocated_blocks(&self) -> usize {
        self.sketches.block_count() + self.buffers.block_count()
    }
    fn groups(&self) -> u32 {
        self.vertices.div_ceil(GRAPH_VERTICES_PER_GROUP as u32)
    }
    fn validate(&self, storage: &dyn Storage) -> Result<()> {
        self.sketches.validate(storage)?;
        self.buffers.validate(storage)
    }
    pub fn batch_scratch_len(updates: usize) -> Result<usize> {
        if updates > GRAPH_MAX_BATCH {
            Err(Error::Capacity)
        } else {
            Ok(updates * 2)
        }
    }

    /// Convenience bounded transient allocation (at most 512 16-byte entries).
    /// Use ingest_with_scratch to supply reusable scratch explicitly.
    pub fn ingest(
        &mut self,
        storage: &mut dyn Storage,
        updates: &[EdgeUpdate],
        w: &mut Workspace<'_>,
    ) -> Result<GraphIoStats> {
        let n = Self::batch_scratch_len(updates.len())?;
        let mut scratch = Vec::new();
        scratch.try_reserve_exact(n).map_err(|_| Error::Capacity)?;
        scratch.resize(n, GraphBatchEntry::default());
        self.ingest_with_scratch(storage, updates, &mut scratch, w)
    }

    /// Preflight complete external bounds before mutation. Endpoint copies are
    /// permuted by group/vertex, appended as contiguous spans to durable group
    /// buffers and applied when full. Changes commute over GF(2); the caller's
    /// authoritative graph supplies the exactly-once validity of each toggle.
    /// Payload allocation may initialize a bounded prefix of the configured
    /// owner image; allocation cost is additional to returned traffic counts.
    pub fn ingest_with_scratch(
        &mut self,
        storage: &mut dyn Storage,
        updates: &[EdgeUpdate],
        scratch: &mut [GraphBatchEntry],
        w: &mut Workspace<'_>,
    ) -> Result<GraphIoStats> {
        let n = Self::batch_scratch_len(updates.len())?;
        if scratch.len() < n {
            return Err(Error::Bounds);
        }
        if self.flushing {
            return Err(Error::InvalidInput("Graph flush in progress"));
        }
        if updates
            .iter()
            .any(|e| e.u == e.v || e.u >= self.vertices || e.v >= self.vertices)
        {
            return Err(Error::InvalidInput(
                "Graph requires distinct in-range endpoints",
            ));
        }
        let next_revision = if updates.is_empty() {
            self.revision
        } else {
            self.revision.checked_add(1).ok_or(Error::Overflow)?
        };
        self.validate(storage)?;
        if updates.is_empty() {
            return Ok(GraphIoStats::default());
        }
        for (i, e) in updates.iter().enumerate() {
            let edge = edge_id(e.u, e.v);
            scratch[i * 2] = GraphBatchEntry { vertex: e.u, edge };
            scratch[i * 2 + 1] = GraphBatchEntry { vertex: e.v, edge };
        }
        let scratch = &mut scratch[..n];
        scratch.sort_unstable_by_key(|e| {
            (e.vertex / GRAPH_VERTICES_PER_GROUP as u32, e.vertex, e.edge)
        });
        self.buffers
            .ensure_nodes(
                storage,
                (u64::from(self.groups()) * BUFFER_STRIDE).div_ceil(NODE_BYTES as u64),
            )
            .expect("Graph admitted buffer allocation");
        let mut stats = GraphIoStats::default();
        let mut at = 0;
        while at < n {
            let group = scratch[at].vertex / GRAPH_VERTICES_PER_GROUP as u32;
            let mut end = at + 1;
            while end < n && scratch[end].vertex / GRAPH_VERTICES_PER_GROUP as u32 == group {
                end += 1;
            }
            while at < end {
                let count = self.counts[group as usize] as usize;
                let take = (GRAPH_BUFFER_ENDPOINTS - count).min(end - at);
                if count + take == GRAPH_BUFFER_ENDPOINTS {
                    // A full buffer is consumed in this same synchronous call.
                    // Keep its admitted suffix in scratch instead of appending
                    // bytes that would immediately be read back and discarded.
                    let mut updates = [0u8; BUFFER_BYTES];
                    if count != 0 {
                        self.buffers
                            .read_at(
                                storage,
                                u64::from(group) * BUFFER_STRIDE,
                                &mut updates[..count * ENDPOINT_BYTES],
                            )
                            .expect("Graph admitted update buffer read");
                        stats.read_calls += 1;
                        stats.bytes_read += (count * ENDPOINT_BYTES) as u64;
                    }
                    for (entry, encoded) in scratch[at..at + take]
                        .iter()
                        .zip(updates[count * ENDPOINT_BYTES..].chunks_exact_mut(ENDPOINT_BYTES))
                    {
                        entry.vertex.encode(&mut encoded[..4]);
                        entry.edge.encode(&mut encoded[4..]);
                    }
                    self.apply_group(storage, group, &updates, w, &mut stats);
                    self.counts[group as usize] = 0;
                    self.pending -= count as u32;
                    stats.endpoint_updates += take as u32;
                    at += take;
                    continue;
                }
                let bytes = &mut w.bytes_mut()[..take * ENDPOINT_BYTES];
                for (i, entry) in scratch[at..at + take].iter().enumerate() {
                    let out = &mut bytes[i * ENDPOINT_BYTES..(i + 1) * ENDPOINT_BYTES];
                    entry.vertex.encode(&mut out[..4]);
                    entry.edge.encode(&mut out[4..]);
                }
                self.buffers
                    .write_at(
                        storage,
                        u64::from(group) * BUFFER_STRIDE + (count * ENDPOINT_BYTES) as u64,
                        &w.bytes()[..take * ENDPOINT_BYTES],
                    )
                    .expect("Graph admitted buffer append");
                self.counts[group as usize] += take as u8;
                self.pending += take as u32;
                stats.endpoint_updates += take as u32;
                stats.write_calls += 1;
                stats.bytes_written += (take * ENDPOINT_BYTES) as u64;
                at += take;
            }
        }
        self.revision = next_revision;
        Ok(stats)
    }

    fn flush_group(
        &mut self,
        storage: &mut dyn Storage,
        group: u32,
        w: &mut Workspace<'_>,
        stats: &mut GraphIoStats,
    ) {
        let count = self.counts[group as usize] as usize;
        if count == 0 {
            return;
        }
        let mut updates = [0u8; BUFFER_BYTES];
        self.buffers
            .read_at(
                storage,
                u64::from(group) * BUFFER_STRIDE,
                &mut updates[..count * ENDPOINT_BYTES],
            )
            .expect("Graph admitted update buffer read");
        stats.read_calls += 1;
        stats.bytes_read += (count * ENDPOINT_BYTES) as u64;
        self.apply_group(storage, group, &updates[..count * ENDPOINT_BYTES], w, stats);
        self.counts[group as usize] = 0;
        self.pending -= count as u32;
    }

    fn apply_group(
        &mut self,
        storage: &mut dyn Storage,
        group: u32,
        updates: &[u8],
        w: &mut Workspace<'_>,
        stats: &mut GraphIoStats,
    ) {
        self.sketches
            .ensure_nodes(storage, u64::from(group) + 1)
            .expect("Graph admitted sketch allocation");
        self.sketches
            .read_node(storage, u64::from(group), w)
            .expect("Graph admitted sketch read");
        for encoded in updates.chunks_exact(ENDPOINT_BYTES) {
            let vertex = u32::decode(&encoded[..4]).expect("Graph stored endpoint");
            let edge = u64::decode(&encoded[4..]).expect("Graph stored edge");
            let vertex_at = vertex as usize % GRAPH_VERTICES_PER_GROUP * GRAPH_VERTEX_BYTES;
            let hash = Xxh64Word::new(edge);
            let check = hash.hash(self.seed ^ CHECKSUM_DOMAIN);
            for (row, domain) in ROW_DOMAINS.iter().enumerate() {
                let last =
                    (hash.hash(self.seed ^ domain).trailing_zeros() as usize).min(GRAPH_LEVELS - 1);
                for level in 0..=last {
                    let at = vertex_at + (row * GRAPH_LEVELS + level) * 16;
                    xor_word(&mut w.bytes_mut()[at..at + 8], edge);
                    xor_word(&mut w.bytes_mut()[at + 8..at + 16], check);
                }
            }
        }
        self.sketches
            .write_node(storage, u64::from(group), w.bytes())
            .expect("Graph admitted sketch write");
        stats.groups_flushed += 1;
        stats.read_calls += 1;
        stats.write_calls += 1;
        stats.bytes_read += NODE_BYTES as u64;
        stats.bytes_written += NODE_BYTES as u64;
    }

    /// Drain at most max_groups group positions, including empty positions.
    /// The cursor and occupied buffer counts persist across calls/reopen. No
    /// ingestion or extraction interleaves an unfinished drain. Each visited
    /// populated group uses one occupied-buffer read, one 4 KiB sketch read and
    /// one 4 KiB sketch write, plus bounded allocation initialization if needed.
    pub fn flush(
        &mut self,
        storage: &mut dyn Storage,
        max_groups: u32,
        w: &mut Workspace<'_>,
    ) -> Result<GraphFlushProgress> {
        if max_groups == 0 || max_groups > GRAPH_MAX_FLUSH_GROUPS {
            return Err(Error::Capacity);
        }
        self.validate(storage)?;
        if !self.flushing && self.pending == 0 {
            return Ok(GraphFlushProgress {
                done: true,
                groups_visited: 0,
                pending_endpoints: 0,
                io: GraphIoStats::default(),
            });
        }
        if !self.flushing {
            self.flushing = true;
            self.flush_cursor = 0;
        }
        let mut stats = GraphIoStats::default();
        let start = self.flush_cursor;
        let end = (start + max_groups).min(self.groups());
        while self.flush_cursor < end {
            self.flush_group(storage, self.flush_cursor, w, &mut stats);
            self.flush_cursor += 1;
        }
        if self.flush_cursor == self.groups() {
            self.flushing = false;
            assert_eq!(self.pending, 0);
        }
        Ok(GraphFlushProgress {
            done: !self.flushing,
            groups_visited: end - start,
            pending_endpoints: self.pending,
            io: stats,
        })
    }

    /// Query one bounded vertex subset after all admitted updates are flushed.
    /// Vertices must be strictly sorted and within the configured <=4096
    /// universe. Each selected group is read once, using 2 KiB for one vertex
    /// or a complete 4 KiB node for both. Output is at most one cut edge.
    /// NoSample is inconclusive; a returned candidate is checksum/sampling
    /// verified and has exactly one endpoint in the requested vertex subset.
    pub fn sample_cut(
        &self,
        storage: &dyn Storage,
        vertices: &[u32],
        scratch: &mut CutScratch,
        w: &mut Workspace<'_>,
    ) -> Result<CutQueryResult> {
        if self.pending != 0 || self.flushing {
            return Err(Error::InvalidInput(
                "Graph updates must be flushed before extraction",
            ));
        }
        if vertices.len() > self.vertices as usize
            || vertices.last().is_some_and(|v| *v >= self.vertices)
            || vertices.windows(2).any(|p| p[0] >= p[1])
        {
            return Err(Error::InvalidInput(
                "Graph cut vertices must be strictly sorted and in range",
            ));
        }
        self.validate(storage)?;
        scratch.cells.fill(0);
        let mut at = 0;
        let mut groups_read = 0;
        let mut bytes_read = 0;
        while at < vertices.len() {
            let group = vertices[at] / GRAPH_VERTICES_PER_GROUP as u32;
            let first = vertices[at] as usize % GRAPH_VERTICES_PER_GROUP;
            let mut end = at + 1;
            while end < vertices.len() && vertices[end] / GRAPH_VERTICES_PER_GROUP as u32 == group {
                end += 1;
            }
            let count = end - at;
            if u64::from(group) < self.sketches.node_capacity() {
                let span = count * GRAPH_VERTEX_BYTES;
                self.sketches.read_at(
                    storage,
                    u64::from(group) * NODE_BYTES as u64 + (first * GRAPH_VERTEX_BYTES) as u64,
                    &mut w.bytes_mut()[..span],
                )?;
                let (first, second) = w.bytes()[..span].split_at(GRAPH_VERTEX_BYTES);
                if count == 2 {
                    // Combine both vertices before touching the accumulator:
                    // exactly the same GF(2) sum, with one scratch update per
                    // word instead of two. Both source vertices are consumed.
                    for ((cell, a), b) in scratch
                        .cells
                        .iter_mut()
                        .zip(first.chunks_exact(8))
                        .zip(second.chunks_exact(8))
                    {
                        *cell ^= u64::from_le_bytes(a.try_into().unwrap())
                            ^ u64::from_le_bytes(b.try_into().unwrap());
                    }
                } else {
                    for (cell, encoded) in scratch.cells.iter_mut().zip(first.chunks_exact(8)) {
                        *cell ^= u64::from_le_bytes(encoded.try_into().unwrap());
                    }
                }
                groups_read += 1;
                bytes_read += span as u64;
            }
            at = end;
        }
        Ok(CutQueryResult {
            sample: self.extract_cut(vertices, scratch),
            revision: self.revision,
            groups_read,
            bytes_read,
        })
    }

    /// Sample cuts for nondecreasing prefix lengths of one strictly sorted
    /// vertex list. Repeats and zero are allowed. Results use the same row/level
    /// candidate order as `sample_cut` for each prefix, in request order.
    /// At most 4096 requests and equally many caller-owned output slots are
    /// admitted. Each source group is fetched once in its needed bounding span;
    /// each vertex is XORed once into the shared accumulator. No graph data or
    /// keys are cached between calls. Caller sorting/preparation is separate
    /// work that must be included in complete-call measurements.
    pub fn sample_prefixes(
        &self,
        storage: &dyn Storage,
        vertices: &[u32],
        prefixes: &[u32],
        output: &mut [CutSample],
        scratch: &mut CutScratch,
        w: &mut Workspace<'_>,
    ) -> Result<CutPrefixStats> {
        if self.pending != 0 || self.flushing {
            return Err(Error::InvalidInput(
                "Graph updates must be flushed before extraction",
            ));
        }
        if prefixes.len() > GRAPH_MAX_PREFIX_QUERIES || output.len() != prefixes.len() {
            return Err(Error::Capacity);
        }
        if vertices.len() > self.vertices as usize
            || vertices.last().is_some_and(|v| *v >= self.vertices)
            || vertices.windows(2).any(|p| p[0] >= p[1])
            || prefixes
                .last()
                .is_some_and(|n| *n as usize > vertices.len())
            || prefixes.windows(2).any(|p| p[0] > p[1])
        {
            return Err(Error::InvalidInput("Graph cut prefixes or vertices"));
        }
        self.validate(storage)?;
        let mut stats = CutPrefixStats {
            queries: prefixes.len() as u32,
            revision: self.revision,
            ..CutPrefixStats::default()
        };
        if prefixes.is_empty() {
            return Ok(stats);
        }
        scratch.cells.fill(0);
        let mut query = 0;
        while query < prefixes.len() && prefixes[query] == 0 {
            output[query] = CutSample::NoSample;
            query += 1;
        }
        let limit = *prefixes.last().unwrap() as usize;
        let mut at = 0;
        while at < limit {
            let group = vertices[at] / GRAPH_VERTICES_PER_GROUP as u32;
            let first = vertices[at] as usize % GRAPH_VERTICES_PER_GROUP;
            let mut end = at + 1;
            while end < limit && vertices[end] / GRAPH_VERTICES_PER_GROUP as u32 == group {
                end += 1;
            }
            let loaded = u64::from(group) < self.sketches.node_capacity();
            if loaded {
                let span = (end - at) * GRAPH_VERTEX_BYTES;
                self.sketches.read_at(
                    storage,
                    u64::from(group) * NODE_BYTES as u64 + (first * GRAPH_VERTEX_BYTES) as u64,
                    &mut w.bytes_mut()[..span],
                )?;
                stats.groups_read += 1;
                stats.bytes_read += span as u64;
            }
            let group_start = at;
            while at < end {
                if loaded {
                    let offset = (at - group_start) * GRAPH_VERTEX_BYTES;
                    for (cell, encoded) in scratch
                        .cells
                        .iter_mut()
                        .zip(w.bytes()[offset..offset + GRAPH_VERTEX_BYTES].chunks_exact(8))
                    {
                        *cell ^= u64::from_le_bytes(encoded.try_into().unwrap());
                    }
                }
                at += 1;
                if query < prefixes.len() && prefixes[query] as usize == at {
                    let sample = self.extract_cut(&vertices[..at], scratch);
                    while query < prefixes.len() && prefixes[query] as usize == at {
                        output[query] = sample;
                        query += 1;
                    }
                }
            }
        }
        Ok(stats)
    }

    fn extract_cut(&self, vertices: &[u32], scratch: &CutScratch) -> CutSample {
        for (row, domain) in ROW_DOMAINS.iter().enumerate() {
            for level in 0..GRAPH_LEVELS {
                let at = (row * GRAPH_LEVELS + level) * 2;
                let edge = scratch.cells[at];
                let check = scratch.cells[at + 1];
                let hash = Xxh64Word::new(edge);
                if edge == 0 || hash.hash(self.seed ^ CHECKSUM_DOMAIN) != check {
                    continue;
                }
                if hash.hash(self.seed ^ domain).trailing_zeros() < level as u32 {
                    continue;
                }
                let u = (edge >> 32) as u32;
                let v = edge as u32;
                if u >= v || v >= self.vertices {
                    continue;
                }
                if vertices.binary_search(&u).is_ok() ^ vertices.binary_search(&v).is_ok() {
                    return CutSample::Edge { u, v };
                }
            }
        }
        CutSample::NoSample
    }
}

fn edge_id(u: u32, v: u32) -> u64 {
    (u64::from(u.min(v)) << 32) | u64::from(u.max(v))
}
fn xor_word(bytes: &mut [u8], value: u64) {
    let next = u64::from_le_bytes(bytes.try_into().unwrap()) ^ value;
    bytes.copy_from_slice(&next.to_le_bytes());
}

#[cfg(test)]
#[path = "graph_sketch_tests.rs"]
mod tests;
