pub mod v1;
#[cfg(feature = "v2")]
pub mod v2;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(feature = "v2")]
pub use v2 as current;

#[cfg(feature = "v2")]
pub(super) fn upgrade(
    source: cdk_rsx_store::Actor<v1::Memory>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Actor<v2::Memory>> {
    source.upgrade(
        &v1::KEY,
        &v2::KEY,
        |_, ()| Ok(v2::Data::default()),
        |upgrade, old, new| {
            let child = old
                .scores
                .take(upgrade.scope())?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            new.scores.attach(upgrade.scope(), child)?;
            Ok(())
        },
    )
}
