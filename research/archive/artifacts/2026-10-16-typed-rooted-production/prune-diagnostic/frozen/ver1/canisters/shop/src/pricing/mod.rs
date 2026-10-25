//! Pricing is a separately placed child with its own public operations.
#[cfg(feature = "revision-two")]
pub mod memory;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Error, Result};
#[cfg(feature = "revision-two")]
use cdk_rsx_store::{binding::Memory, codec::BoundedString};
#[cfg(feature = "revision-two")]
use memory::current as Mem;
#[derive(Bindings)]
pub struct Pricing {
    #[cfg(feature = "revision-two")]
    memory: Memory<Mem::Memory>,
}
#[cfg(not(feature = "revision-two"))]
impl Pricing {
    pub fn fixed() -> Self {
        Self {}
    }
}
impl<A: Access> PricingView<'_, A> {
    pub fn currency(&self) -> Result<String> {
        #[cfg(not(feature = "revision-two"))]
        {
            Ok("COIN".into())
        }
        #[cfg(feature = "revision-two")]
        {
            Ok(self.memory.policy()?.get()?.currency.into_string())
        }
    }
}
impl<A: MutAccess> PricingView<'_, A> {
    pub fn set_currency(&self, currency: &str) -> Result<()> {
        #[cfg(not(feature = "revision-two"))]
        {
            let _ = currency;
            Err(Error::InvalidInput(
                "configurable pricing requires shop memory V2",
            ))
        }
        #[cfg(feature = "revision-two")]
        {
            let currency = BoundedString::new(currency)?;
            if currency.as_str().is_empty() {
                return Err(Error::InvalidInput("currency must not be empty"));
            }
            self.memory.policy()?.edit(|p| {
                p.currency = currency;
                Ok(())
            })
        }
    }
}
