//! Frozen namespace, admission bounds and shared-runtime configuration.
pub const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "cold-migration/configuration/v1",
    &[include_str!("v1.rs")],
);
pub const NAMESPACE: u64 = 41;
pub const READER_VERSION: u32 = 1;
pub fn workflow_settings() -> cdk_rsx_takt::Settings {
    cdk_rsx_takt::Settings {
        max_pending: 8,
        max_concurrent: 1,
        max_nodes: 4,
        max_results: 8,
        result_retention_nanos: 30 * 86_400_000_000_000,
        max_data_bytes: 16_384,
        max_error_bytes: 1_024,
        trace_events: 0,
    }
}
pub fn runtime_settings() -> cdk_rsx_takt::RuntimeSettings {
    cdk_rsx_takt::RuntimeSettings {
        max_pending: 8,
        max_concurrent: 1,
        max_physical: 1,
    }
}
pub fn reactor_settings() -> cdk_rsx_reactor::Settings {
    cdk_rsx_reactor::Settings {
        scheduler: cdk_rsx_reactor::SchedulerSettings {
            instruction_budget: 1_000_000_000,
            max_callbacks: 40,
            reserved_control: 4,
        },
        max_batch_items: 64,
        max_batch_bytes: 1_900_000,
        call_timeout_millis: 10_000,
        retry_millis: 1_000,
        max_retry_millis: 60_000,
    }
}
