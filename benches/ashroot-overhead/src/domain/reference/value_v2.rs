//! Target-only value adapter, excluded from the V1 interpretation recipe.
use super::storage::Value;
use crate::model::Row;
use cdk_rsx_ashroot::Result;

impl Value for crate::model::VersionedRow {
    fn base(&self) -> &Row {
        &self.base
    }
    fn from_input(row: &crate::api::Row, _: &[u8]) -> Result<Self> {
        Ok(Self {
            base: Row::from_input(row)?,
            bonus: row.bonus,
        })
    }
    fn output(&self) -> crate::api::Row {
        self.output()
    }
    fn bonus(&self) -> Option<u64> {
        Some(self.bonus)
    }
}
