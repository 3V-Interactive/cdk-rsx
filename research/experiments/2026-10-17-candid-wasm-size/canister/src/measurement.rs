//! Opt-in instrumentation for the exact SDK codecs used by ordinary endpoints.
//! These counters are transient benchmark observations, not application state.
use candid::CandidType;
use serde::Deserialize;
use std::cell::Cell;

#[derive(Clone, Copy)]
struct CodecMetrics {
    sequence: u64,
    decode_instructions: u64,
    encode_instructions: u64,
    counter_read_instructions: u64,
    argument_bytes: u64,
    reply_bytes: u64,
}

thread_local! {
    static LAST: Cell<CodecMetrics> = const { Cell::new(CodecMetrics {
        sequence: 0,
        decode_instructions: 0,
        encode_instructions: 0,
        counter_read_instructions: 0,
        argument_bytes: 0,
        reply_bytes: 0,
    }) };
}

pub fn decode<T: CandidType + for<'de> Deserialize<'de>>(bytes: Vec<u8>) -> T {
    let control_before = cdk_rsx::api::performance_counter(0);
    let before = cdk_rsx::api::performance_counter(0);
    let (value,): (T,) = cdk_rsx::decode_arguments(&bytes).unwrap();
    let after = cdk_rsx::api::performance_counter(0);
    LAST.with(|last| {
        last.set(CodecMetrics {
            sequence: last.get().sequence + 1,
            decode_instructions: after - before,
            encode_instructions: 0,
            counter_read_instructions: before - control_before,
            argument_bytes: bytes.len() as u64,
            reply_bytes: 0,
        });
    });
    value
}

pub fn encode<T: CandidType>(value: T) -> Vec<u8> {
    let before = cdk_rsx::api::performance_counter(0);
    let bytes = cdk_rsx::encode_reply((value,)).unwrap();
    let after = cdk_rsx::api::performance_counter(0);
    LAST.with(|last| {
        let mut metrics = last.get();
        metrics.encode_instructions = after - before;
        metrics.reply_bytes = bytes.len() as u64;
        last.set(metrics);
    });
    bytes
}

/// Read the scratch observations in the same query that produced them. Query
/// writes are discarded, so a later `codec_metrics` call cannot retrieve them.
#[cfg(feature = "measure-queries")]
pub fn query_report<T: CandidType>(value: T) -> crate::query_metrics::QueryCodecReport {
    let reply = encode(value);
    let metrics = LAST.with(Cell::get);
    crate::query_metrics::QueryCodecReport {
        reply,
        sequence: metrics.sequence,
        decode_instructions: metrics.decode_instructions,
        encode_instructions: metrics.encode_instructions,
        counter_read_instructions: metrics.counter_read_instructions,
        argument_bytes: metrics.argument_bytes,
        reply_bytes: metrics.reply_bytes,
    }
}

#[cdk_rsx::query]
pub fn codec_metrics() -> (u64, u64, u64, u64, u64, u64) {
    crate::root::read(|_| {
        let metrics = LAST.with(Cell::get);
        Ok((
            metrics.sequence,
            metrics.decode_instructions,
            metrics.encode_instructions,
            metrics.counter_read_instructions,
            metrics.argument_bytes,
            metrics.reply_bytes,
        ))
    })
}
