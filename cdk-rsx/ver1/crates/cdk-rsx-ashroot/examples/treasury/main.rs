//! Hylix-only native example of managed tables plus a raw private owner.
//! Run: cargo run --manifest-path cdk-rsx/ver1/Cargo.toml -p cdk-rsx-ashroot --example treasury --features hylix
#![feature(allocator_ext, core_intrinsics, rustc_attrs, type_info)]
#![allow(internal_features)]
mod wallet;
use cdk_rsx_store::{Actor, Store};
use wallet::{Rejection, Transfer, Wallet};

mod root {
    use super::*;
    pub const HEADER: [u8; 32] = [0x71; 32];
    cdk_rsx_store::module_memory! {
        owner = crate::root, data = (), dependencies = [HEADER];
        pub struct Memory;
        pub struct Children { wallet: wallet::memory::v1::Memory }
    }
    pub fn install() -> (Actor<Memory>, Wallet) {
        // One physical Hylix provider; this example needs no Minima feature.
        let arena =
            cdk_rsx_engine_hylix::Arena::format(cdk_rsx_platform::memory::VecMemory::new(), HEADER)
                .unwrap();
        let actor = Store::default()
            .with_hylix(arena)
            .unwrap()
            .install(&KEY, |scope| {
                let root = scope.create(&KEY, ())?;
                root.reference()
                    .children(scope, &KEY)?
                    .wallet
                    .attach(scope, wallet::create(scope).expect("create wallet"))?;
                Ok(root)
            })
            .unwrap();
        let wallet = actor
            .read(|scope, root| {
                let reference = root
                    .children(scope, &KEY)?
                    .wallet
                    .reference(scope)?
                    .unwrap();
                Ok(Wallet::bind(scope, reference).expect("bind wallet"))
            })
            .unwrap();
        (actor, wallet)
    }
}
fn main() {
    let (actor, wallet) = root::install();
    actor
        .with(|scope, _| {
            wallet.add_account(scope, 1, 100).unwrap();
            wallet.add_account(scope, 2, 0).unwrap();
            assert_eq!(
                wallet.transfer(scope, 1, 2, 25).unwrap(),
                Transfer::Applied(1)
            );
            assert_eq!(
                wallet.transfer(scope, 1, 2, 100).unwrap(),
                Transfer::Rejected(Rejection::InsufficientFunds)
            );
            Ok(())
        })
        .unwrap();
    actor
        .read(|scope, _| {
            assert_eq!(wallet.balance(scope, 1).unwrap(), Some(75));
            assert_eq!(wallet.balance(scope, 2).unwrap(), Some(25));
            assert_eq!(wallet.summary(scope).unwrap(), (2, 25, 1));
            Ok(())
        })
        .unwrap();
    println!("transfer, indexed receipt and raw counters agree; refusal changed nothing");
    // Native panic is not rollback. Actual IC trap/KEEP/migration checks belong
    // to the canonical canister fixtures; do not catch a panic and reuse this Store.
}
