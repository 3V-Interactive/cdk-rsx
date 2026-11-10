//! The fixture owns its graph; the root never opens its private Data.
pub mod memory;
use crate::{
    api,
    diagnostics::{GraphDiagnostics, Reduction, TraversalScratch},
};
use cdk_rsx_graph_nyxus::{Direction, EdgeChange, EdgeKey, GRAPH_POLICY, GraphEdge, NyxusGraph};
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
#[cdk_rsx::service(memory=Mem,view=View)]
pub struct Lab;
fn counter() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
fn state(graph: &NyxusGraph) -> api::State {
    api::State {
        graph_policy: GRAPH_POLICY,
        vertices: graph.vertex_count(),
        edges: graph.edge_count(),
        revision: graph.revision(),
        reverse: graph.has_reverse(),
    }
}
fn seed_edge(shape: u8, vertices: u64, i: u64) -> EdgeChange {
    let (source, slot) = if shape == 1 {
        if i < vertices * 5 {
            (i / 5, i % 5)
        } else {
            ((i - vertices * 5) % 16, 5 + (i - vertices * 5) / 16)
        }
    } else {
        (i / 10, i % 10)
    };
    let (target, relation) = if shape == 2 {
        ((source + 1).min(vertices - 1), slot as u32)
    } else {
        ((source + slot * 97 + 1) % vertices, (slot % 3) as u32)
    };
    EdgeChange {
        source,
        edge: GraphEdge {
            target,
            relation,
            weight: i.wrapping_mul(13) as u32,
        },
        remove: false,
    }
}
fn mixed_change(vertices: u64, seed: u32, i: u64) -> EdgeChange {
    let distinct = i % 128;
    EdgeChange {
        source: seed as u64 % 16,
        edge: GraphEdge {
            target: (distinct * 97 + seed as u64 * 13) % vertices,
            relation: (distinct % 3) as u32,
            weight: (seed as u64 + i) as u32,
        },
        remove: i % 4 == 0,
    }
}
impl<A: Access> View<'_, A> {
    pub fn status(&self) -> Result<api::State> {
        Ok(state(&self.memory.read()?.graph))
    }
    pub fn neighbors(
        &self,
        vertex: u64,
        incoming: bool,
        relation: Option<u32>,
        after: Option<api::Key>,
        limit: u16,
    ) -> Result<api::Page> {
        assert!(limit <= 128);
        let data = self.memory.read()?;
        let graph = &data.graph;
        let mut output = vec![GraphEdge::default(); limit as usize];
        let page = graph
            .neighbors_into(
                vertex,
                if incoming {
                    Direction::Incoming
                } else {
                    Direction::Outgoing
                },
                relation,
                after.map(|k| EdgeKey {
                    relation: k.relation,
                    target: k.target,
                }),
                &mut output,
            )
            .unwrap();
        Ok(api::Page {
            edges: output[..page.written]
                .iter()
                .map(|e| api::Edge {
                    target: e.target,
                    relation: e.relation,
                    weight: e.weight,
                })
                .collect(),
            has_more: page.has_more,
            revision: graph.revision(),
        })
    }
}
impl View<'_, Scope<'_>> {
    pub fn reset(&self, vertices: u64, reverse: bool, trap: bool) -> Result<api::State> {
        assert!(vertices <= 100000);
        let graph = NyxusGraph::new(vertices, reverse).unwrap();
        self.memory.write()?.graph = graph;
        if trap {
            panic!("Nyxus graph replacement rollback probe");
        }
        self.status()
    }
    pub fn grow(&self, vertices: u64) -> Result<api::State> {
        assert!(vertices <= 100000);
        self.memory.write()?.graph.grow_vertices(vertices).unwrap();
        self.status()
    }
    pub fn seed(&self, shape: u8, begin: u64, count: u32) -> Result<api::State> {
        assert!(shape <= 2 && count <= 8192);
        let mut data = self.memory.write()?;
        let graph = &mut data.graph;
        let vertices = graph.vertex_count();
        assert!(vertices >= 32 && begin + count as u64 <= vertices * 10);
        let changes: Vec<_> = (begin..begin + count as u64)
            .map(|i| seed_edge(shape, vertices, i))
            .collect();
        graph.apply_batch(&changes).unwrap();
        Ok(state(graph))
    }
    pub fn run(
        &self,
        kind: u8,
        seed: u32,
        amount: u16,
        hops: u32,
        budget: u64,
    ) -> Result<api::Work> {
        assert!(kind <= 3 && amount <= 4096 && hops <= 100000);
        let start = counter();
        let mut data = self.memory.write()?;
        let graph = &mut data.graph;
        let vertices = graph.vertex_count();
        assert!(vertices >= 32);
        let mut previous_checksum = 0u64;
        let mut scratch_bytes = 0;
        let result = match kind {
            0 => {
                let reference = seed as u64 % 16;
                let peers: Vec<_> = (0..amount as u64)
                    .map(|i| (seed as u64 + i * 17) % vertices)
                    .collect();
                graph
                    .candidates(reference, &peers, Direction::Outgoing, None, budget)
                    .unwrap()
            }
            1 => {
                let mut total = Reduction {
                    complete: true,
                    ..Reduction::default()
                };
                let mut scratch = TraversalScratch::new();
                for i in 0..amount as u64 {
                    let result = graph
                        .impact(
                            (seed as u64 + i * 17) % vertices,
                            Direction::Outgoing,
                            None,
                            hops,
                            budget,
                            vertices as usize,
                            &mut scratch,
                        )
                        .unwrap();
                    total.count += result.count;
                    total.checksum = total.checksum.wrapping_add(result.checksum);
                    total.work += result.work;
                    total.complete &= result.complete;
                }
                scratch_bytes = scratch.capacity_bytes() as u64;
                total
            }
            2 => {
                let requested: Vec<_> = (0..amount as u64)
                    .map(|i| (seed as u64 + i % 16) % 16)
                    .collect();
                graph
                    .reduce_neighbors(&requested, Direction::Outgoing, None, budget)
                    .unwrap()
            }
            3 => {
                let changes: Vec<_> = (0..amount as u64)
                    .map(|i| mixed_change(vertices, seed, i))
                    .collect();
                let previous = graph.apply_batch(&changes).unwrap();
                for (i, value) in previous.iter().enumerate() {
                    previous_checksum = previous_checksum
                        .wrapping_add(value.map_or(0, |v| v as u64 + 1).wrapping_mul(i as u64 + 1));
                }
                let requested: Vec<_> = (0..32).map(|i| (seed as u64 + i) % 16).collect();
                graph
                    .reduce_neighbors(&requested, Direction::Outgoing, None, budget)
                    .unwrap()
            }
            _ => unreachable!(),
        };
        Ok(api::Work {
            count: result.count,
            checksum: result.checksum,
            work: result.work,
            complete: result.complete,
            previous_checksum,
            scratch_bytes,
            body_instructions: counter() - start,
            revision: graph.revision(),
        })
    }
    pub fn mutate_trap(&self) -> Result<()> {
        self.memory
            .write()?
            .graph
            .upsert(
                0,
                GraphEdge {
                    target: 0,
                    relation: 0,
                    weight: 777777,
                },
            )
            .unwrap();
        panic!("Nyxus graph mutation rollback probe");
    }
}
