//! Sole physical authority, opaque domain attachment and transient bindings.
#[cfg_attr(not(feature = "v2"), cdk_rsx::root(state = App, error = ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY]))]
#[cfg_attr(all(feature = "v2",not(feature="v3")), cdk_rsx::root(state = App, error = ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY], previous = [memory::v1::Memory]))]
#[cfg_attr(feature="v3", cdk_rsx::root(state = App, error = ashroot::Error, init = install, restore = reopen, policies = [ROOT_POLICY], previous = [memory::v1::Memory,memory::v2::Memory]))]
pub mod memory;
use crate::driver::{self, Probe};
use ashroot::{Result, backend::Resources};
use cdk_rsx_store::{Actor, Store};
use memory::current as Mem;

const ROOT_POLICY: [u8; 32] = if cfg!(feature = "reject-contract") {
    [0xa2; 32]
} else {
    [0xa1; 32]
};
#[cfg(feature = "mixed")]
const HYLIX_CONTRACT: [u8; 32] = [0x91; 32];

#[cdk_rsx::service(actor = actor, error = ashroot::Error)]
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

fn fresh_store() -> Result<Store> {
    #[cfg(target_family = "wasm")]
    {
        Ok(Store::initialize()?)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Ok(Store::default())
    }
}

#[cfg(feature = "mixed")]
#[cfg(target_family = "wasm")]
type Physical = cdk_rsx_platform::StableMemory;
#[cfg(feature = "mixed")]
#[cfg(not(target_family = "wasm"))]
type Physical = cdk_rsx_platform::memory::VecMemory;

#[cfg(feature = "mixed")]
fn install_resources(store: Store) -> Result<(Store, Resources)> {
    #[cfg(target_family = "wasm")]
    let physical = unsafe { Physical::acquire() };
    #[cfg(not(target_family = "wasm"))]
    let physical = Physical::new();
    let arena =
        cdk_rsx_engine_minima::Arena::format(physical).map_err(|_| ashroot::Error::Resource)?;
    attach_resources(store, arena, true)
}

#[cfg(feature = "mixed")]
fn attach_resources(
    store: Store,
    arena: cdk_rsx_engine_minima::Arena<Physical>,
    fresh: bool,
) -> Result<(Store, Resources)> {
    let hylix = if fresh {
        cdk_rsx_engine_hylix::Arena::format(arena.hylix_memory(), HYLIX_CONTRACT)
    } else {
        cdk_rsx_engine_hylix::Arena::open(arena.hylix_memory(), HYLIX_CONTRACT)
    }
    .map_err(|_| ashroot::Error::Resource)?;
    let root = arena.root();
    let provider = std::rc::Rc::new(std::cell::RefCell::new(arena));
    let resources = Resources::minima(root, provider)?;
    Ok((store.with_hylix(hylix)?, resources))
}

fn install((): ()) -> Result<()> {
    let store = fresh_store()?;
    #[cfg(feature = "mixed")]
    let (store, resources) = install_resources(store)?;
    #[cfg(not(feature = "mixed"))]
    let resources = Resources::default();
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        let fleet =
            driver::create(scope, &resources).map_err(|_| cdk_rsx_store::Error::Conversion)?;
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
        #[cfg(feature = "mixed")]
        let (store, resources) = {
            #[cfg(feature = "v2")]
            let source_descriptor = if source_version == 1 {
                let actor = store.open(&memory::v1::KEY)?;
                Some(actor.read(|scope, root| {
                    let fleet = root
                        .children(scope, &memory::v1::KEY)?
                        .fleet
                        .reference(scope)?
                        .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                    ashroot::Database::<crate::schema::v1::Fleet>::minima_root(scope, fleet)
                        .map_err(|_| cdk_rsx_store::Error::Conversion)
                })?)
            } else {
                #[cfg(feature = "v3")]
                {
                    if source_version == 2 {
                        let actor = store.open(&memory::v2::KEY)?;
                        Some(actor.read(|scope, root| {
                            let fleet = root
                                .children(scope, &memory::v2::KEY)?
                                .fleet
                                .reference(scope)?
                                .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                            ashroot::Database::<crate::schema::v2::Fleet>::minima_root(scope, fleet)
                                .map_err(|_| cdk_rsx_store::Error::Conversion)
                        })?)
                    } else {
                        None
                    }
                }
                #[cfg(not(feature = "v3"))]
                None
            };
            #[cfg(not(feature = "v2"))]
            let source_descriptor: Option<Option<cdk_rsx_engine_minima::Root>> = None;
            let descriptor = match source_descriptor {
                Some(descriptor) => descriptor,
                None => {
                    let actor = store.open(&Mem::KEY)?;
                    actor.read(|scope, root| {
                        let fleet = root
                            .children(scope, &Mem::KEY)?
                            .fleet
                            .reference(scope)?
                            .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                        driver::minima_root(scope, fleet)
                            .map_err(|_| cdk_rsx_store::Error::Conversion)
                    })?
                }
            }
            .ok_or(ashroot::Error::Resource)?;
            // SAFETY: old-code generated shutdown dropped the previous providers.
            let arena =
                cdk_rsx_engine_minima::Arena::open(unsafe { Physical::acquire() }, descriptor)
                    .map_err(|_| ashroot::Error::Resource)?;
            attach_resources(store, arena, false)?
        };
        #[cfg(not(feature = "mixed"))]
        let resources = Resources::default();
        #[cfg(all(feature = "v2", not(feature = "v3")))]
        let actor = if source_version == 1 {
            memory::upgrade(store.open(&memory::v1::KEY)?, &resources)?
        } else {
            store.open(&Mem::KEY)?
        };
        #[cfg(feature = "v3")]
        let actor = match source_version {
            1 => memory::upgrade_v1_v3(store.open(&memory::v1::KEY)?, &resources)?,
            2 => memory::upgrade_v2_v3(store.open(&memory::v2::KEY)?, &resources)?,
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
