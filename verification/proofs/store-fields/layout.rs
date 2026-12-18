// Named primitives have no owning edges. repr(C) puts 7 bytes of padding
// before the nested pair on x86_64. The positional encoding omits it.
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
#[repr(C)]
struct Metrics {
    entered: u64,
    completed: u64,
}

#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
#[repr(C)]
struct Row {
    tag: u8,
    metrics: Metrics,
}
