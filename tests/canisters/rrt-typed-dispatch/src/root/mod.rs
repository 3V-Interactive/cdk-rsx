#[cdk_rsx::root(state = App, init = install, restore = reopen, arguments = crate::Snapshot)]
pub mod memory;
use crate::accounts::{self, Owner};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    source: Owner,
    #[service]
    destination: Owner,
}

fn bind(actor: Actor<Mem::Memory>) -> Result<()> {
    let (source, destination) = actor.read(|scope, root| {
        let slots = root.children(scope, &Mem::KEY)?;
        Ok((
            slots.source.reference(scope)?.ok_or(Error::NotInstalled)?,
            slots
                .destination
                .reference(scope)?
                .ok_or(Error::NotInstalled)?,
        ))
    })?;
    save(App::new(
        actor,
        Owner::bind(source),
        Owner::bind(destination),
    ));
    Ok(())
}

fn install((from, to, from_tag, to_tag): crate::Snapshot) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    bind(store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        let slots = root.reference().children(scope, &Mem::KEY)?;
        slots
            .source
            .attach(scope, accounts::create(scope, from, from_tag)?)?;
        slots
            .destination
            .attach(scope, accounts::create(scope, to, to_tag)?)?;
        Ok(root)
    })?)
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the generated lifecycle admitted the complete catalog first.
        bind(unsafe { Store::reopen()? }.open(&Mem::KEY)?)
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}
