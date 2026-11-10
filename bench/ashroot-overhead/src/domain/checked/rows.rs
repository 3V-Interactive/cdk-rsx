//! Row ownership is deliberately explicit in each storage family.
use super::schema::Engine;
#[cfg(not(feature = "minima"))]
use crate::model;
use crate::{api, model::Row};
use cdk_rsx_ashroot::{Result, backend::RowStorage};
#[cfg(feature = "hylix")]
use cdk_rsx_collections::hylix::{
    OwnedRecord,
    ownership::{Owned, Owners},
};

pub trait Data: RowStorage<Engine> {
    fn base(&self) -> &Row;
    fn output(&self) -> api::Row;
    fn observe(out: &mut api::Outcome, id: u64, row: Option<&Self>, kind: u8) -> bool;
}
impl Data for Row {
    fn base(&self) -> &Row {
        self
    }
    fn output(&self) -> api::Row {
        self.output()
    }
    fn observe(out: &mut api::Outcome, id: u64, row: Option<&Self>, kind: u8) -> bool {
        out.row(id, row, kind)
    }
}
#[cfg(not(feature = "hylix"))]
pub trait Input: Data + for<'s> RowStorage<Engine, Input<'s> = Self> {
    fn make(row: &api::Row, payload: &[u8]) -> Result<Self>;
}
#[cfg(feature = "hylix")]
pub trait Input:
    Data + cdk_rsx_engine_hylix::HylixValue + for<'s> RowStorage<Engine, Input<'s> = Owned<'s, Self>>
{
    fn make<'s>(row: &api::Row, payload: &[u8], owners: &'s Owners) -> Result<Owned<'s, Self>>;
}
#[cfg(not(feature = "hylix"))]
impl Input for Row {
    fn make(row: &api::Row, _: &[u8]) -> Result<Self> {
        Self::from_input(row)
    }
}
#[cfg(feature = "hylix")]
impl Input for Row {
    fn make<'s>(row: &api::Row, _: &[u8], owners: &'s Owners) -> Result<Owned<'s, Self>> {
        Ok(Self::from_input(row)?.into_stable(owners))
    }
}
#[cfg(all(not(feature = "hylix"), not(feature = "minima")))]
pub(crate) type Body = cdk_rsx_collections::nyxus::Vec<u8>;
#[cfg(feature = "hylix")]
pub(crate) type Body = cdk_rsx_collections::hylix::Blob;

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
pub struct OwnedV1 {
    pub base: Row,
    pub body: Body,
}
#[cfg(not(feature = "minima"))]
pub(crate) fn body_digest(body: &Body, out: &mut api::Outcome) {
    #[cfg(feature = "hylix")]
    let bytes = body.to_transient();
    #[cfg(not(feature = "hylix"))]
    let bytes = body.as_slice();
    model::counts::add(model::counts::BODY_BYTES, bytes.len() as u64);
    out.mix(bytes.len() as u64);
    for &byte in bytes.iter() {
        out.mix(byte as u64)
    }
}
#[cfg(not(feature = "minima"))]
impl Data for OwnedV1 {
    fn base(&self) -> &Row {
        &self.base
    }
    fn output(&self) -> api::Row {
        self.base.output()
    }
    fn observe(out: &mut api::Outcome, id: u64, row: Option<&Self>, kind: u8) -> bool {
        let accepted = out.row(id, row.map(|r| &r.base), kind);
        if accepted && kind == 2 {
            if let Some(row) = row {
                body_digest(&row.body, out)
            }
        }
        accepted
    }
}
#[cfg(all(not(feature = "hylix"), not(feature = "minima")))]
impl Input for OwnedV1 {
    fn make(row: &api::Row, payload: &[u8]) -> Result<Self> {
        Ok(Self {
            base: Row::from_input(row)?,
            body: payload.iter().copied().collect(),
        })
    }
}
#[cfg(feature = "hylix")]
impl Input for OwnedV1 {
    fn make<'s>(row: &api::Row, payload: &[u8], owners: &'s Owners) -> Result<Owned<'s, Self>> {
        Ok(Self::from_owned_fields(
            owners,
            OwnedV1Fields {
                base: Row::from_input(row)?.into_stable(owners),
                body: owners.blob(payload),
            },
        ))
    }
}
