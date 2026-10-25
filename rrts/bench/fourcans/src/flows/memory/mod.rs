pub mod v1;
pub use v1::Memory;
pub fn new<'s>(
    scope: &cdk_rsx_store::Scope<'s>,
    concurrent: u32,
) -> cdk_rsx_store::Result<cdk_rsx_store::Detached<'s, Memory>> {
    let root = cdk_rsx_store::hylix::create(scope, &v1::KEY, v1::Data { concurrent })?;
    let children = root.reference().children(scope, &v1::KEY)?;
    children
        .runtime
        .attach(scope, cdk_rsx_takt::memory::v1::RuntimeMemory::create(scope)?)?;
    children.local.attach(
        scope,
        crate::workflows::local::memory::v1::Memory::create(scope)?,
    )?;
    children.parallel.attach(
        scope,
        crate::workflows::parallel::memory::v1::Memory::create(scope)?,
    )?;
    children.sequence.attach(
        scope,
        crate::workflows::sequence::memory::v1::Memory::create(scope)?,
    )?;
    children.scheduled.attach(
        scope,
        crate::workflows::scheduled::memory::v1::Memory::create(scope)?,
    )?;
    children.child.attach(
        scope,
        crate::workflows::child::memory::v1::Memory::create(scope)?,
    )?;
    children.fanout.attach(
        scope,
        crate::workflows::fanout::memory::v1::Memory::create(scope)?,
    )?;
    children.relay.attach(
        scope,
        crate::workflows::relay::memory::v1::Memory::create(scope)?,
    )?;
    drop(children);
    Ok(root)
}
