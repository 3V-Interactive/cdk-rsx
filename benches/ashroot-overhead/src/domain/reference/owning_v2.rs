//! Target-only owning row and interpretation, excluded from the V1 recipe.
use super::{owning::Body, storage::Value};
use crate::{api, model::Row};

#[cfg(not(feature = "minima"))]
#[cfg_attr(not(feature = "hylix"), derive(cdk_rsx_engine_nyxus::NyxusData))]
#[cfg_attr(
    feature = "hylix",
    derive(
        cdk_rsx_engine_hylix::Codec,
        cdk_rsx_engine_hylix::HylixValue,
        cdk_rsx_collections::hylix::OwnedRecord
    )
)]
pub struct OwnedRowV2 {
    pub base: Row,
    pub body: Body,
    pub bonus: u64,
}
#[cfg(not(feature = "minima"))]
impl OwnedRowV2 {
    pub fn new(base: Row, bytes: &[u8]) -> Self {
        Self {
            base,
            body: Body::new(bytes),
            bonus: 42,
        }
    }
}
#[cfg(not(feature = "minima"))]
impl Value for OwnedRowV2 {
    fn base(&self) -> &Row {
        &self.base
    }
    fn from_input(row: &api::Row, payload: &[u8]) -> cdk_rsx_ashroot::Result<Self> {
        Ok(Self::new(Row::from_input(row)?, payload))
    }
    fn body(&self, out: &mut api::Outcome) {
        self.body.digest(out)
    }
    fn output(&self) -> api::Row {
        let mut row = self.base.output();
        row.bonus = self.bonus;
        row
    }
    fn bonus(&self) -> Option<u64> {
        Some(self.bonus)
    }
}
