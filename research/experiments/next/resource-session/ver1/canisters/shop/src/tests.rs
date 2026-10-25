use super::*;
use cdk_rsx_store::{Error, HybridMemory, Result, Store, VecMemory};
fn args() -> (api::InitArgs,) {
    (api::InitArgs {
        name: "Mountain market".into(),
        banner: "Welcome".into(),
    },)
}
#[test]
fn bound_services_share_inventory_and_reopen_from_one_root() -> Result<()> {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
    let app = root::create(&mut store, args())?;
    app.update(&mut store, |shop| {
        shop.inventory()
            .add(7, "Copper sword", 50, 8, b"Forged in the mountain village.")?;
        shop.inventory()
            .add(8, "Travel ration", 3, 50, b"Keeps for a long journey.")?;
        shop.inventory().set_price(7, 55)?;
        assert_eq!(shop.checkout().purchase(7, 2)?, 110);
        #[cfg(feature = "revision-two")]
        shop.inventory().set_featured(7, true)?;
        assert_eq!(shop.inventory().reserve(7, 100), Err(Error::Capacity));
        assert_eq!(shop.inventory().listing(7)?.unwrap().available, 6);
        shop.settings().set_banner("Winter market")
    })?;
    let mut store = Store::open(store.into_memory())?;
    let app = root::open(&store)?;
    app.read(&store, |shop| {
        let listing = shop.inventory().listing(7)?.unwrap();
        assert_eq!((listing.price, listing.available), (55, 6));
        assert_eq!(listing.featured, cfg!(feature = "revision-two"));
        let mut prefix = [0; 6];
        assert_eq!(shop.inventory().description(7, 0, &mut prefix)?, 6);
        assert_eq!(&prefix, b"Forged");
        assert_eq!(shop.settings().banner()?, "Winter market");
        Ok(())
    })?;
    app.update(&mut store, |s| s.inventory().remove(8))?;
    for _ in 0..128 {
        if store.stats()?.retired_resources == 0 {
            break;
        }
        app.update(&mut store, |s| s.inventory().reclaim(8))?;
    }
    assert_eq!(store.stats()?.retired_resources, 0);
    assert!(app.read(&store, |s| s.inventory().listing(8))?.is_none());
    Ok(())
}
