//! Resource-free portable row semantics. Generated declarations own codecs.
use crate::api;
use cdk_rsx_ashroot::{Error, Key, Result, backend::RowStorage};
#[cfg(feature = "hylix")] pub type Engine = cdk_rsx_ashroot::backend::Hylix;
#[cfg(feature = "minima")] pub type Engine = cdk_rsx_ashroot::backend::Minima;
#[cfg(not(any(feature = "hylix", feature = "minima")))] pub type Engine = cdk_rsx_ashroot::backend::Nyxus;
/// Every implementor is a generated Copy record composed entirely of Key fields.
/// It owns no heap/stable edges; getters/clear are pure field operations.
pub unsafe trait Model: Copy + RowStorage<Engine> {
    type Name: Key;
    fn make(input: api::Input) -> Result<Self>;
    fn seed(&self) -> u64;
    fn score(&self) -> u64;
    fn country(&self) -> u32;
    fn name(&self) -> Self::Name;
    fn parent(&self) -> Option<u64>;
    fn set_parent(&mut self, parent: Option<u64>);
    fn active(&self) -> bool;
    fn revision(&self) -> u64;
    fn digest(&self) -> u64;
    fn summary(&self, id: u64) -> api::Row;
    fn validate(&self) -> Result<()> {
        if self.parent() == Some(0) { Err(Error::InvalidKey) } else { Ok(()) }
    }
}
#[cfg(not(feature = "hylix"))]
pub trait Input: Model + for<'s> RowStorage<Engine, Input<'s> = Self> {}
#[cfg(not(feature = "hylix"))]
impl<T> Input for T where T: Model + for<'s> RowStorage<Engine, Input<'s> = Self> {}
#[cfg(feature = "hylix")]
pub trait Input: Model + cdk_rsx_engine_hylix::HylixValue + for<'s> RowStorage<Engine, Input<'s> = cdk_rsx_collections::hylix::ownership::Owned<'s, Self>> {}
#[cfg(feature = "hylix")]
impl<T> Input for T where T: Model + cdk_rsx_engine_hylix::HylixValue + for<'s> RowStorage<Engine, Input<'s> = cdk_rsx_collections::hylix::ownership::Owned<'s, Self>> {}
#[cfg(feature = "hylix")]
pub(crate) fn owned<'s, R: Input>(row: R, owners: &'s cdk_rsx_collections::hylix::ownership::Owners) -> cdk_rsx_collections::hylix::ownership::Owned<'s, R> {
    // SAFETY: Model is implemented only for the generated resource-free records.
    unsafe { owners.__produce(|| row) }
}
pub(crate) fn digest<K: Key>(state: &mut u64, value: K) {
    let mut bytes = [0u8; 256];
    assert!(K::WIDTH <= bytes.len());
    value.encode(&mut bytes[..K::WIDTH]);
    for byte in &bytes[..K::WIDTH] { api::mix(state, *byte as u64); }
}
include!("generated_rows.rs");
