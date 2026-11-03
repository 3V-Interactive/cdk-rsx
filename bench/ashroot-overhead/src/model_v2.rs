//! Target-only row meaning; excluded from the V1 helper recipe.
#[cfg(feature = "minima")]
use super::Record;
use super::Row;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, cdk_rsx_engine_nyxus::NyxusData)]
#[cfg_attr(
    feature = "hylix",
    derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)
)]
pub struct VersionedRow {
    pub base: Row,
    pub bonus: u64,
}
impl VersionedRow {
    pub fn output(&self) -> crate::api::Row {
        let mut row = self.base.output();
        row.bonus = self.bonus;
        row
    }
    pub fn digest(&self, out: &mut crate::api::Outcome, kind: u8) {
        self.base.digest(out, kind);
        if kind != 0 {
            out.mix(self.bonus)
        }
    }
}
#[cfg(feature = "minima")]
impl cdk_rsx_engine_minima::Fixed for VersionedRow {
    const WIDTH: usize = <Row as cdk_rsx_engine_minima::Fixed>::WIDTH + 8;
    const CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
        "overhead-row-bonus-v1",
        &[],
        &[Record::ASHROOT_POLICY],
    );
    fn encode(&self, out: &mut [u8]) {
        let at = <Row as cdk_rsx_engine_minima::Fixed>::WIDTH;
        self.base.encode(&mut out[..at]);
        out[at..].copy_from_slice(&self.bonus.to_le_bytes())
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_minima::Result<Self> {
        let at = <Row as cdk_rsx_engine_minima::Fixed>::WIDTH;
        if bytes.len() != at + 8 {
            return Err(cdk_rsx_engine_minima::Error::Bounds);
        }
        Ok(Self {
            base: Row::decode(&bytes[..at])?,
            bonus: u64::from_le_bytes(bytes[at..].try_into().unwrap()),
        })
    }
}
