pub mod data;
pub mod operations;
pub mod rules;
pub mod generated {
    include!(concat!(env!("OUT_DIR"), "/scheduled.rs"));
}
