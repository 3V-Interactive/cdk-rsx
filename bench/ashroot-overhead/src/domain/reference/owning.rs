use super::storage::Value;
use crate::{
    api,
    model::{self, Row},
};

#[cfg(not(any(feature = "hylix", feature = "minima")))]
#[derive(cdk_rsx_engine_nyxus::NyxusData)]
pub struct Body(cdk_rsx_collections::nyxus::Vec<u8>);
#[cfg(feature = "hylix")]
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Body(cdk_rsx_collections::hylix::Blob);
#[cfg(not(feature = "minima"))]
impl Body {
    pub fn new(bytes: &[u8]) -> Self {
        #[cfg(not(feature = "hylix"))]
        {
            Self(bytes.iter().copied().collect())
        }
        #[cfg(feature = "hylix")]
        {
            Self(cdk_rsx_collections::hylix::Blob::from_slice(bytes))
        }
    }
    fn digest(&self, out: &mut api::Outcome) {
        #[cfg(not(feature = "hylix"))]
        {
            model::counts::add(model::counts::BODY_BYTES, self.0.len() as u64);
            out.mix(self.0.len() as u64);
            for &byte in self.0.iter() {
                out.mix(byte as u64)
            }
        }
        #[cfg(feature = "hylix")]
        {
            let bytes = self.0.to_transient();
            model::counts::add(model::counts::BODY_BYTES, bytes.len() as u64);
            out.mix(bytes.len() as u64);
            for byte in bytes {
                out.mix(byte as u64)
            }
        }
    }
}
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
pub struct OwnedRow {
    pub base: Row,
    pub body: Body,
}
#[cfg(not(feature = "minima"))]
impl OwnedRow {
    pub fn new(base: Row, bytes: &[u8]) -> Self {
        Self {
            base,
            body: Body::new(bytes),
        }
    }
}
#[cfg(not(feature = "minima"))]
impl Value for OwnedRow {
    fn base(&self) -> &Row {
        &self.base
    }
    fn from_input(row: &api::Row, payload: &[u8]) -> ashroot::Result<Self> {
        Ok(Self::new(Row::from_input(row)?, payload))
    }
    fn body(&self, out: &mut api::Outcome) {
        self.body.digest(out)
    }
}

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
    fn from_input(row: &api::Row, payload: &[u8]) -> ashroot::Result<Self> {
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

pub struct Pending<R: super::storage::Stored>(Option<R>);
impl<R: super::storage::Stored> Pending<R> {
    pub fn new(row: R) -> Self {
        Self(Some(row))
    }
    pub fn row(&self) -> &R {
        self.0.as_ref().unwrap()
    }
    pub fn take(mut self) -> R {
        self.0.take().unwrap()
    }
}
impl<R: super::storage::Stored> Drop for Pending<R> {
    fn drop(&mut self) {
        #[cfg(feature = "hylix")]
        if let Some(row) = self.0.take() {
            cdk_rsx_collections::hylix::retire(row)
        }
    }
}
