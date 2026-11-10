//! Sole physical authority, opaque domain attachment and transient bindings.
#[cfg_attr(not(feature = "v2"), cdk_rsx::root(state = App, error = cdk_rsx_ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY, memory::current::HYLIX_CONTRACT]))]
#[cfg_attr(all(feature = "v2",not(feature="v3")), cdk_rsx::root(state = App, error = cdk_rsx_ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY, memory::current::HYLIX_CONTRACT], previous = [memory::v1::Memory]))]
#[cfg_attr(feature="v3", cdk_rsx::root(state = App, error = cdk_rsx_ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY, memory::current::HYLIX_CONTRACT], previous = [memory::v1::Memory,memory::v2::Memory]))]
pub mod memory;
mod storage;
use crate::fleet::{self, Probe};
use cdk_rsx_ashroot::{Result, backend::Resources};
use cdk_rsx_store::{Actor, Store};
use memory::current as Mem;

const ROOT_POLICY: [u8; 32] = if cfg!(feature = "reject-contract") {
    [0xa2; 32]
} else {
    [0xa1; 32]
};

#[cdk_rsx::service(actor = actor, error = cdk_rsx_ashroot::Error)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    probe: Probe,
}
impl App {
    fn bind(actor: Actor<Mem::Memory>, resources: Resources) -> Result<Self> {
        let probe = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .fleet
                .reference(scope)?
                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
            Probe::bind(scope, reference, resources).map_err(|_| cdk_rsx_store::Error::Conversion)
        })?;
        Ok(Self::new(actor, probe))
    }
}

fn install((): ()) -> Result<()> {
    let (store, resources) = storage::install()?;
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        let fleet =
            fleet::create(scope, &resources).map_err(|_| cdk_rsx_store::Error::Conversion)?;
        root.reference()
            .children(scope, &Mem::KEY)?
            .fleet
            .attach(scope, fleet)?;
        Ok(root)
    })?;
    save(App::bind(actor, resources)?);
    Ok(())
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: canonical startup admitted the complete exact root catalog.
        let store = unsafe { Store::reopen() }?;
        #[cfg(feature = "v2")]
        let source_version = {
            use cdk_rsx_store::ModuleMemory;
            let contract = store.root_contract()?;
            if contract == <memory::v1::Memory as ModuleMemory>::CONTRACT {
                1u8
            } else {
                #[cfg(feature = "v3")]
                {
                    if contract == <memory::v2::Memory as ModuleMemory>::CONTRACT {
                        2u8
                    } else {
                        3u8
                    }
                }
                #[cfg(not(feature = "v3"))]
                {
                    2u8
                }
            }
        };
        #[cfg(not(feature = "v2"))]
        let source_version = 1u8;
        let (store, resources) = storage::reopen(store, source_version)?;
        #[cfg(all(feature = "v2", not(feature = "v3")))]
        let actor = if source_version == 1 {
            memory::v2::upgrade(store.open(&memory::v1::KEY)?, &resources)?
        } else {
            store.open(&Mem::KEY)?
        };
        #[cfg(feature = "v3")]
        let actor = match source_version {
            1 => memory::v3::from_v1(store.open(&memory::v1::KEY)?, &resources)?,
            2 => memory::v3::from_v2(store.open(&memory::v2::KEY)?, &resources)?,
            _ => store.open(&Mem::KEY)?,
        };
        #[cfg(not(feature = "v2"))]
        let actor = store.open(&Mem::KEY)?;
        save(App::bind(actor, resources)?);
        #[cfg(feature = "trap-upgrade")]
        {
            with(|app| app.probe().change_then_trap());
        }
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(cdk_rsx_store::Error::NotInstalled.into())
    }
}
