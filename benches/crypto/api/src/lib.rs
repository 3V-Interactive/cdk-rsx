//! Shared benchmark contract, independent of the SDK and algorithm crates.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Valid,
    Invalid,
    Mixed,
}

#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub message_len: usize,
    pub batch: usize,
    pub seed: u64,
    pub pattern: Pattern,
    pub distinct: bool,
}

pub trait Operation {
    /// A grouped verifier consumes several logical records in one run.
    /// The engine runs `Params::batch / operations_per_run()` groups.
    fn operations_per_run(&self) -> usize {
        1
    }
    /// Executes one operation. Black-box complete inputs and outputs in the
    /// driver. Return a small checksum; verification happens after the timer.
    fn run(&mut self, iteration: u64) -> u64;
    /// Check retained outputs against independent expected results, outside
    /// the algorithm timer. Do not silently accept an invalid result.
    fn check(&mut self) -> Result<(), String>;
}

#[derive(Clone, Copy)]
pub struct Case {
    pub id: &'static str,
    pub description: &'static str,
    pub prepare: fn(&Params) -> Result<Box<dyn Operation>, String>,
}
