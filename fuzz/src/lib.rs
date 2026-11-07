//! Native operation-sequence fuzzing against actual SDK implementations.
pub mod input;
pub mod targets {
    pub mod heap;
    pub mod hylix;
    pub mod page_pool;
    pub mod vec_memory;
}

pub const TARGETS: &[&str] = &["page_pool", "heap", "vec_memory", "hylix"];
pub const MAX_STEPS: usize = 128;

pub fn run(target: &str, data: &[u8]) {
    match target {
        "page_pool" => targets::page_pool::run(data),
        "heap" => targets::heap::run(data),
        "vec_memory" => targets::vec_memory::run(data),
        "hylix" => targets::hylix::run(data),
        _ => panic!("unknown fuzz target: {target}"),
    }
}
