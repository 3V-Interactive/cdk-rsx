#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::stable) values:
        cdk_rsx_collections::hylix::Map<u64, cdk_rsx_collections::hylix::Blob>,
}
#[cdk_rsx_store::memory(owner = crate::stable, hylix)]
pub struct Memory;
