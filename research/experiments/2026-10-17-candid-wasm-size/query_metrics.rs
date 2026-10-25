//! Wire contract for the opt-in actual-query codec probes.
//! `reply` contains the original endpoint's Candid reply. Encoding this outer
//! report is outside the measured intervals.
#[derive(candid::CandidType, serde::Deserialize)]
pub struct QueryCodecReport {
    pub reply: Vec<u8>,
    pub sequence: u64,
    pub decode_instructions: u64,
    pub encode_instructions: u64,
    pub counter_read_instructions: u64,
    pub argument_bytes: u64,
    pub reply_bytes: u64,
}
