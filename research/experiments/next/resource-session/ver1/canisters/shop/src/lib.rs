//! A cdk-rsx canister with typed endpoints and a versioned, nested Store root.
//! Prepare the wasm64 artifact with `tools/wasm-retain/build-apps.sh`.
//! The root marker owns installation and upgrades; typed endpoints generate Candid metadata.

pub mod api;
pub mod branches;
mod checkout;
pub mod inventory;
pub mod pricing;
pub mod root;
pub mod settings;

pub use inventory::ListingView;
pub use root::Root;

#[cfg(test)]
mod tests;

use cdk_rsx::{query, update};

#[query]
fn currency() -> String {
    root::read(|shop| shop.pricing().currency())
}

#[update(guard = cdk_rsx::guards::controller)]
fn set_currency(currency: String) {
    root::with(|shop| shop.pricing().set_currency(&currency));
}

#[query]
fn name() -> String {
    root::read(|shop| shop.settings().name())
}

#[query]
fn banner() -> String {
    root::read(|shop| shop.settings().banner())
}

#[query]
fn listing(id: u64) -> Option<api::Listing> {
    root::read(|shop| Ok(shop.inventory().listing(id)?.map(api::Listing::from)))
}

#[query]
fn description(id: u64, offset: u64, length: u32) -> Vec<u8> {
    root::read(|shop| {
        if length > 16 * 1024 {
            return Err(cdk_rsx_store::Error::InvalidInput(
                "description read exceeds 16 KiB",
            ));
        }
        let mut bytes = vec![0; length as usize];
        let count = shop.inventory().description(id, offset, &mut bytes)?;
        bytes.truncate(count);
        Ok(bytes)
    })
}

#[update(guard = cdk_rsx::guards::controller)]
fn add_listing(args: api::AddListing) {
    root::with(|shop| {
        shop.inventory().add(
            args.id,
            &args.name,
            args.price,
            args.available,
            &args.description,
        )
    });
}

#[update(guard = cdk_rsx::guards::controller)]
fn reserve(id: u64, count: u32) {
    root::with(|shop| shop.inventory().reserve(id, count));
}

#[update(guard = cdk_rsx::guards::controller)]
fn set_price(id: u64, price: u64) {
    root::with(|shop| shop.inventory().set_price(id, price));
}

#[update(guard = cdk_rsx::guards::controller)]
fn set_featured(id: u64, featured: bool) {
    root::with(|shop| shop.inventory().set_featured(id, featured));
}

#[update(guard = cdk_rsx::guards::controller)]
fn set_banner(banner: String) {
    root::with(|shop| shop.settings().set_banner(&banner));
}

#[update(guard = cdk_rsx::guards::controller)]
fn remove(id: u64) -> bool {
    root::with(|shop| shop.inventory().remove(id))
}

#[update(guard = cdk_rsx::guards::controller)]
fn reclaim(budget: u32) -> u32 {
    root::with(|shop| {
        if !(1..=64).contains(&budget) {
            return Err(cdk_rsx_store::Error::InvalidInput(
                "reclamation budget must be 1..=64",
            ));
        }
        Ok(shop.inventory().reclaim(budget as usize)? as u32)
    })
}

#[query]
fn build_revision() -> u32 {
    if cfg!(feature = "revision-two") { 2 } else { 1 }
}

#[update(guard = cdk_rsx::guards::controller)]
fn purchase(id: u64, quantity: u32) -> u64 {
    root::with(|app| app.checkout().purchase(id, quantity))
}
#[update(guard = cdk_rsx::guards::controller)]
fn create_branch(id: u64) {
    root::with(|app| app.branches().create(id));
}
#[update(guard = cdk_rsx::guards::controller)]
fn move_branch(from: u64, to: u64) {
    root::with(|app| app.branches().move_to(from, to));
}
#[update(guard = cdk_rsx::guards::controller)]
fn remove_branch(id: u64) -> bool {
    root::with(|app| app.branches().remove(id))
}
#[query]
fn branch_listing(branch: u64, id: u64) -> Option<api::Listing> {
    root::read(|app| {
        app.branches().inventory(branch, |inventory| {
            Ok(inventory.listing(id)?.map(api::Listing::from))
        })
    })
}

/// Two independent module instances, one synchronous execution scope.
#[update(guard = cdk_rsx::guards::controller)]
fn add_to_main_and_branch(branch_id: u64, args: api::AddListing) {
    root::with(|app| {
        app.inventory().add(
            args.id,
            &args.name,
            args.price,
            args.available,
            &args.description,
        )?;
        app.branches().inventory(branch_id, |branch| {
            branch.add(
                args.id,
                &args.name,
                args.price,
                args.available,
                &args.description,
            )
        })
    });
}
