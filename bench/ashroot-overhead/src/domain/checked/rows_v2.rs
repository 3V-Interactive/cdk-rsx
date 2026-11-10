//! Target-only fields and ownership; excluded from source-generation policy.
#[cfg(not(feature = "minima"))]
use super::rows::{Body, body_digest};
use super::rows::{Data, Input};
use crate::{
    api,
    model::{Row, VersionedRow},
};
use cdk_rsx_ashroot::Result;
#[cfg(feature = "hylix")]
use cdk_rsx_collections::hylix::{
    OwnedRecord,
    ownership::{Owned, Owners},
};
impl Data for VersionedRow {
    fn base(&self) -> &Row {
        &self.base
    }
    fn output(&self) -> api::Row {
        self.output()
    }
    fn observe(out: &mut api::Outcome, id: u64, row: Option<&Self>, kind: u8) -> bool {
        out.row_versioned(id, row, kind)
    }
}

#[cfg(not(feature = "hylix"))]
impl Input for VersionedRow {
    fn make(row: &api::Row, _: &[u8]) -> Result<Self> {
        Ok(Self {
            base: Row::from_input(row)?,
            bonus: row.bonus,
        })
    }
}

#[cfg(feature = "hylix")]
impl Input for VersionedRow {
    fn make<'s>(row: &api::Row, _: &[u8], owners: &'s Owners) -> Result<Owned<'s, Self>> {
        let value = Self {
            base: Row::from_input(row)?,
            bonus: row.bonus,
        };
        // SAFETY: VersionedRow contains only resource-free Record fields/u64.
        Ok(unsafe { owners.__produce(|| value) })
    }
}

#[cfg(not(feature = "minima"))]
#[cfg_attr(not(feature = "hylix"), derive(cdk_rsx_engine_nyxus::NyxusData))]
#[cfg_attr(
    feature = "hylix",
    derive(
        cdk_rsx_engine_hylix::Codec,
        cdk_rsx_engine_hylix::HylixValue,
        OwnedRecord
    )
)]
#[cfg(not(feature = "minima"))]
pub struct OwnedV2 {
    pub base: Row,
    pub body: Body,
    pub bonus: u64,
}

#[cfg(not(feature = "minima"))]
impl Data for OwnedV2 {
    fn base(&self) -> &Row {
        &self.base
    }
    fn output(&self) -> api::Row {
        let mut out = self.base.output();
        out.bonus = self.bonus;
        out
    }
    fn observe(out: &mut api::Outcome, id: u64, row: Option<&Self>, kind: u8) -> bool {
        let accepted = out.row(id, row.map(|r| &r.base), kind);
        if accepted {
            if let Some(row) = row {
                if kind != 0 {
                    out.mix(row.bonus)
                }
                if kind == 2 {
                    body_digest(&row.body, out)
                }
            }
        }
        accepted
    }
}

#[cfg(all(not(feature = "hylix"), not(feature = "minima")))]
impl Input for OwnedV2 {
    fn make(row: &api::Row, payload: &[u8]) -> Result<Self> {
        Ok(Self {
            base: Row::from_input(row)?,
            body: payload.iter().copied().collect(),
            bonus: row.bonus,
        })
    }
}

#[cfg(feature = "hylix")]
impl Input for OwnedV2 {
    fn make<'s>(row: &api::Row, payload: &[u8], owners: &'s Owners) -> Result<Owned<'s, Self>> {
        Ok(Self::from_owned_fields(
            owners,
            OwnedV2Fields {
                base: Row::from_input(row)?.into_stable(owners),
                body: owners.blob(payload),
                bonus: owners.plain(row.bonus),
            },
        ))
    }
}
