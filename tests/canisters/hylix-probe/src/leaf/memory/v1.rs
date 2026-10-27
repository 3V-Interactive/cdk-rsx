#[cfg_attr(not(feature = "bad-semantics"), derive(cdk_rsx_engine_hylix::Codec))]
#[derive(cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::leaf) value: u64,
}
// Deliberately incompatible interpretation with identical source text, field
// types and encoded size across builds. The active configuration is an explicit
// semantic dependency, because reflection cannot establish encoder equivalence.
#[cfg(feature = "bad-semantics")]
impl cdk_rsx_engine_hylix::Codec for Data {
    const __CODEC_POLICY: [u8; 32] = [0xfe; 32];
    const SIZE: usize = 8;
    fn encode(&self, out: &mut [u8]) {
        cdk_rsx_engine_hylix::Codec::encode(&self.value.rotate_left(1), out);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Ok(Self {
            value: <u64 as cdk_rsx_engine_hylix::Codec>::decode(bytes)?.rotate_right(1),
        })
    }
}
#[cdk_rsx_store::memory(owner = crate::leaf, hylix, dependencies = [if cfg!(feature = "bad-semantics") { [0xfe; 32] } else { [0; 32] }])]
pub struct Memory;
