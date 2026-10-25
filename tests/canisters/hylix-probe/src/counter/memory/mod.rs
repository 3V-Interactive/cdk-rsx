pub mod v1;
pub mod v2;
#[cfg(not(feature = "v2"))]
pub use v1 as current;
#[cfg(feature = "v2")]
pub use v2 as current;
pub(crate) fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, current::Memory>> {
    #[cfg(not(feature = "v2"))]
    let data = current::Data {
        value: 0,
        #[cfg(feature = "bad-codec")]
        unexpected: 0,
    };
    #[cfg(feature = "v2")]
    let data = current::Data {
        value: 0,
        doubled: 0,
    };
    let counter = cdk_rsx_store::hylix::create(scope, &current::KEY, data)?;
    counter
        .reference()
        .children(scope, &current::KEY)?
        .leaf
        .attach(scope, crate::leaf::memory::new(scope)?)?;
    Ok(counter)
}
