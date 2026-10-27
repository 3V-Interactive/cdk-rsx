//! Benchmark count/checksum reductions with caller-owned transient scratch.
//! No scratch or graph loan crosses await; exhausted work is inconclusive.
use cdk_rsx_graph_nyxus::{Direction, NyxusGraph, Result};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reduction {
    pub count: u64,
    pub checksum: u64,
    pub work: u64,
    pub complete: bool,
}
fn edge_checksum(target: u64, relation: u32, weight: u32) -> u64 {
    target
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .wrapping_add((relation as u64).wrapping_mul(0x1000_0000_01b3))
        .wrapping_add(weight as u64)
}

/// Workload reductions over the SDK's public graph adjacency API.
pub(crate) trait GraphDiagnostics {
    fn intersection(
        &self,
        left: u64,
        right: u64,
        direction: Direction,
        relation: Option<u32>,
        budget: u64,
    ) -> Result<Reduction>;
    fn candidates(
        &self,
        reference: u64,
        candidates: &[u64],
        direction: Direction,
        relation: Option<u32>,
        budget_each: u64,
    ) -> Result<Reduction>;
    fn reduce_neighbors(
        &self,
        vertices: &[u64],
        direction: Direction,
        relation: Option<u32>,
        budget: u64,
    ) -> Result<Reduction>;
    fn impact(
        &self,
        source: u64,
        direction: Direction,
        relation: Option<u32>,
        max_hops: u32,
        edge_budget: u64,
        vertex_budget: usize,
        scratch: &mut TraversalScratch,
    ) -> Result<Reduction>;
}

impl GraphDiagnostics for NyxusGraph {
    /// Intersection on complete (relation,target) identities, including each
    /// side's exact weight. `work` counts consumed comparisons, not a time bound.
    fn intersection(
        &self,
        left: u64,
        right: u64,
        direction: Direction,
        relation: Option<u32>,
        budget: u64,
    ) -> Result<Reduction> {
        let mut left = self.neighbors(left, direction, relation, None)?.peekable();
        let mut right = self.neighbors(right, direction, relation, None)?.peekable();
        let mut out = Reduction::default();
        while let (Some(a), Some(b)) = (left.peek(), right.peek()) {
            if out.work == budget {
                return Ok(out);
            }
            out.work += 1;
            match a.key().cmp(&b.key()) {
                core::cmp::Ordering::Less => {
                    left.next();
                }
                core::cmp::Ordering::Greater => {
                    right.next();
                }
                core::cmp::Ordering::Equal => {
                    out.count += 1;
                    out.checksum = out.checksum.wrapping_add(
                        edge_checksum(a.target, a.relation, a.weight)
                            .wrapping_add((b.weight as u64).rotate_left(32)),
                    );
                    left.next();
                    right.next();
                }
            }
        }
        out.complete = true;
        Ok(out)
    }
    /// Candidate scoring includes one exact intersection per input, in order.
    /// An exhausted budget leaves a partial result and sets complete=false.
    fn candidates(
        &self,
        reference: u64,
        candidates: &[u64],
        direction: Direction,
        relation: Option<u32>,
        budget_each: u64,
    ) -> Result<Reduction> {
        let mut total = Reduction {
            complete: true,
            ..Reduction::default()
        };
        for &candidate in candidates {
            let result =
                self.intersection(reference, candidate, direction, relation, budget_each)?;
            total.count += result.count;
            total.work += result.work;
            total.checksum = total
                .checksum
                .wrapping_add(result.checksum.wrapping_mul(candidate.wrapping_add(1)));
            total.complete &= result.complete;
        }
        Ok(total)
    }
    fn reduce_neighbors(
        &self,
        vertices: &[u64],
        direction: Direction,
        relation: Option<u32>,
        budget: u64,
    ) -> Result<Reduction> {
        let mut result = Reduction::default();
        for &vertex in vertices {
            for edge in self.neighbors(vertex, direction, relation, None)? {
                if result.work == budget {
                    return Ok(result);
                }
                result.work += 1;
                result.count += 1;
                result.checksum = result.checksum.wrapping_add(
                    edge_checksum(edge.target, edge.relation, edge.weight)
                        .wrapping_mul(vertex.wrapping_add(1)),
                );
            }
        }
        result.complete = true;
        Ok(result)
    }
    /// BFS to at most max_hops. Exhausting either explicit bound is inconclusive.
    /// Vertices are discovered once, in sorted adjacency order, including cycles.
    /// The start vertex is included in count/checksum. Scratch initialization,
    /// queue growth and visited operations are part of the caller's execution.
    fn impact(
        &self,
        source: u64,
        direction: Direction,
        relation: Option<u32>,
        max_hops: u32,
        edge_budget: u64,
        vertex_budget: usize,
        scratch: &mut TraversalScratch,
    ) -> Result<Reduction> {
        self.neighbors(source, direction, relation, None)?;
        scratch.seen.clear();
        scratch.current.clear();
        scratch.next.clear();
        if vertex_budget == 0 {
            return Ok(Reduction::default());
        }
        // Dense logical IDs permit exact membership in one bit each. Reset is
        // part of every search, and all reusable backing remains transient.
        scratch
            .seen
            .resize((self.vertex_count() as usize).div_ceil(64), 0);
        scratch.mark(source);
        scratch.current.push(source);
        let mut result = Reduction {
            count: 1,
            checksum: source,
            ..Reduction::default()
        };
        let mut depth = 0;
        while !scratch.current.is_empty() && depth < max_hops {
            scratch.next.clear();
            for index in 0..scratch.current.len() {
                let vertex = scratch.current[index];
                for edge in self.neighbors(vertex, direction, relation, None)? {
                    if result.work == edge_budget {
                        return Ok(result);
                    }
                    result.work += 1;
                    if scratch.contains(edge.target) {
                        continue;
                    }
                    if result.count == vertex_budget as u64 {
                        return Ok(result);
                    }
                    scratch.mark(edge.target);
                    scratch.next.push(edge.target);
                    result.count += 1;
                    result.checksum =
                        result
                            .checksum
                            .wrapping_add(edge_checksum(edge.target, depth + 1, 0));
                }
            }
            scratch.current.clear();
            core::mem::swap(&mut scratch.current, &mut scratch.next);
            depth += 1;
        }
        result.complete = true;
        Ok(result)
    }
}
#[derive(Default)]
pub(crate) struct TraversalScratch {
    seen: std::vec::Vec<u64>,
    current: std::vec::Vec<u64>,
    next: std::vec::Vec<u64>,
}
impl TraversalScratch {
    pub(crate) fn new() -> Self {
        Self::default()
    }
    fn contains(&self, vertex: u64) -> bool {
        self.seen[vertex as usize / 64] & (1u64 << (vertex % 64)) != 0
    }
    fn mark(&mut self, vertex: u64) {
        self.seen[vertex as usize / 64] |= 1u64 << (vertex % 64);
    }
    pub(crate) fn capacity_bytes(&self) -> usize {
        (self.seen.capacity() + self.current.capacity() + self.next.capacity())
            * core::mem::size_of::<u64>()
    }
}

#[cfg(test)]
mod tests;
