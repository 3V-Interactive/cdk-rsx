//! Stateless behavior composes already-bound services in the caller's frame.
//! `#[service]` intentionally exposes a public borrowed dependency accessor:
//! ```
//! use shop_canister::checkout::View;
//! use cdk_rsx_store::{Access, Result};
//! fn configured_tax<A: Access>(view: View<'_, A>) -> Result<u32> {
//!     view.settings().tax()
//! }
//! ```
use crate::{branches, settings};
use cdk_rsx_store::{Result, Scope};
#[cdk_rsx::service(view = View)]
pub struct Checkout {
    #[service]
    branches: std::rc::Rc<branches::Branches>,
    #[service]
    settings: std::rc::Rc<settings::Settings>,
}
impl View<'_, Scope<'_>> {
    pub fn buy(&self, branch: u64, item: u64, units: u32) -> Result<Option<u64>> {
        let Some(subtotal) = self.branches().quote(branch, item, units)? else {
            return Ok(None);
        };
        let Some(taxed) = u128::from(subtotal)
            .checked_mul(10_000 + u128::from(self.settings().tax()?))
            .and_then(|value| u64::try_from(value / 10_000).ok())
        else {
            return Ok(None);
        };
        if !self.branches().sell(branch, item, units)? {
            return Ok(None);
        }
        Ok(Some(taxed))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn generated_dependency_views_borrow_shared_services_without_cloning_rc() {
        let store = cdk_rsx_store::Store::default();
        let app = crate::root::App::install(&store).unwrap();
        app.with(|root| {
            let checkout = root.checkout();
            assert_eq!(std::rc::Rc::strong_count(&checkout.service.branches), 2);
            let _first = checkout.branches();
            let _second = checkout.branches();
            let _settings = checkout.settings();
            assert_eq!(std::rc::Rc::strong_count(&checkout.service.branches), 2);
            assert_eq!(std::rc::Rc::strong_count(&checkout.service.settings), 2);
            Ok(())
        })
        .unwrap();
    }
}
