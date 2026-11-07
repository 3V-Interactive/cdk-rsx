//! Native operation-sequence fuzzing against actual SDK implementations.
pub mod input;
pub mod targets {
    pub mod heap;
    pub mod hylix;
    pub mod hylix_faults;
    pub mod page_pool;
    pub mod tripwire;
    pub mod vec_memory;
    pub mod wire;
}

pub const TARGETS: &[&str] = &[
    "page_pool",
    "heap",
    "vec_memory",
    "hylix",
    "wire",
    "tripwire",
    "hylix_faults",
];
pub const MAX_STEPS: usize = 128;

pub fn run(target: &str, data: &[u8]) {
    match target {
        "page_pool" => targets::page_pool::run(data),
        "heap" => targets::heap::run(data),
        "vec_memory" => targets::vec_memory::run(data),
        "hylix" => targets::hylix::run(data),
        "hylix_faults" => targets::hylix_faults::run(data),
        "wire" => targets::wire::run(data),
        "tripwire" => targets::tripwire::run(data),
        _ => panic!("unknown fuzz target: {target}"),
    }
}
