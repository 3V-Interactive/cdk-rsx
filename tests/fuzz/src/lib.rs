//! Native operation-sequence fuzzing against actual SDK implementations.
pub mod input;
pub mod targets {
    mod ashroot_support;
    mod hylix_collections_support;
    mod minima_support;
    mod store_support;
    pub mod ashroot_migration;
    pub mod ashroot_mutations;
    pub mod ashroot_relations;
    pub mod heap;
    pub mod hylix;
    pub mod hylix_api;
    pub mod hylix_codec;
    pub mod hylix_faults;
    pub mod hylix_handles;
    pub mod rechain_dispatch;
    pub mod rechain_reader;
    pub mod takt_calls;
    pub mod scratch;
    pub mod hylix_map;
    pub mod hylix_owners;
    pub mod hylix_tokens;
    pub mod hylix_transform;
    pub mod minima;
    pub mod executor;
    pub mod graph_nyxus;
    pub mod minima_collections;
    pub mod minima_filters;
    pub mod minima_graph;
    pub mod minima_hylix;
    pub mod minima_sketches;
    pub mod nyxus_shared;
    pub mod nyxus;
    pub mod page_pool;
    pub mod store_frames;
    pub mod store_migration;
    pub mod store_tree;
    pub mod tripwire;
    pub mod vec_memory;
    pub mod wire;
    pub mod wire_types;
}

pub const TARGETS: &[&str] = &[
    "page_pool",
    "heap",
    "vec_memory",
    "hylix",
    "wire",
    "tripwire",
    "hylix_faults",
    "nyxus",
    "minima",
    "minima_hylix",
    "store_tree",
    "store_frames",
    "store_migration",
    "hylix_map",
    "hylix_owners",
    "hylix_transform",
    "ashroot_mutations",
    "ashroot_relations",
    "ashroot_migration",
    "hylix_api",
    "hylix_tokens",
    "hylix_codec",
    "wire_types",
    "minima_collections",
    "minima_filters",
    "nyxus_shared",
    "graph_nyxus",
    "executor",
    "minima_graph",
    "minima_sketches",
    "hylix_handles",
    "rechain_reader",
    "takt_calls",
    "scratch",
    "rechain_dispatch",
];
pub const MAX_STEPS: usize = 128;
/// Slow targets check every survivor at this interval and throughout cleanup,
/// keeping each operation's own assertions. A fault still fails the same input,
/// only some operations later; a run's coverage per second is what buys depth.
pub const FULL_CHECK_INTERVAL: usize = 8;
pub const fn full_check(step: usize) -> bool {
    step % FULL_CHECK_INTERVAL == FULL_CHECK_INTERVAL - 1
}

pub fn run(target: &str, data: &[u8]) {
    match target {
        "page_pool" => targets::page_pool::run(data),
        "heap" => targets::heap::run(data),
        "vec_memory" => targets::vec_memory::run(data),
        "hylix" => targets::hylix::run(data),
        "hylix_faults" => targets::hylix_faults::run(data),
        "wire" => targets::wire::run(data),
        "tripwire" => targets::tripwire::run(data),
        "nyxus" => targets::nyxus::run(data),
        "minima" => targets::minima::run(data),
        "minima_hylix" => targets::minima_hylix::run(data),
        "store_tree" => targets::store_tree::run(data),
        "store_frames" => targets::store_frames::run(data),
        "store_migration" => targets::store_migration::run(data),
        "hylix_map" => targets::hylix_map::run(data),
        "hylix_owners" => targets::hylix_owners::run(data),
        "hylix_transform" => targets::hylix_transform::run(data),
        "ashroot_mutations" => targets::ashroot_mutations::run(data),
        "ashroot_relations" => targets::ashroot_relations::run(data),
        "ashroot_migration" => targets::ashroot_migration::run(data),
        "hylix_api" => targets::hylix_api::run(data),
        "hylix_tokens" => targets::hylix_tokens::run(data),
        "hylix_codec" => targets::hylix_codec::run(data),
        "wire_types" => targets::wire_types::run(data),
        "minima_collections" => targets::minima_collections::run(data),
        "minima_filters" => targets::minima_filters::run(data),
        "nyxus_shared" => targets::nyxus_shared::run(data),
        "graph_nyxus" => targets::graph_nyxus::run(data),
        "executor" => targets::executor::run(data),
        "minima_graph" => targets::minima_graph::run(data),
        "minima_sketches" => targets::minima_sketches::run(data),
        "hylix_handles" => targets::hylix_handles::run(data),
        "rechain_dispatch" => targets::rechain_dispatch::run(data),
        "rechain_reader" => targets::rechain_reader::run(data),
        "takt_calls" => targets::takt_calls::run(data),
        "scratch" => targets::scratch::run(data),
        _ => panic!("unknown fuzz target: {target}"),
    }
}
