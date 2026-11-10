//! One physical authority; target-version restoration remains explicit.
#[cfg(all(feature = "mixed", target_family = "wasm"))]
use crate::fleet;
use cdk_rsx_ashroot::{Result, backend::Resources};
use cdk_rsx_store::Store;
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
    let arena = cdk_rsx_engine_minima::Arena::format(physical)
        .map_err(|_| cdk_rsx_ashroot::Error::Resource)?;
    attach_resources(store, arena, true)
}

#[cfg(feature = "mixed")]
fn attach_resources(
    store: Store,
    arena: cdk_rsx_engine_minima::Arena<Physical>,
    fresh: bool,
) -> Result<(Store, Resources)> {
    let hylix = if fresh {
        cdk_rsx_engine_hylix::Arena::format(arena.hylix_memory(), super::Mem::HYLIX_CONTRACT)
    } else {
        cdk_rsx_engine_hylix::Arena::open(arena.hylix_memory(), super::Mem::HYLIX_CONTRACT)
    }
    .map_err(|_| cdk_rsx_ashroot::Error::Resource)?;
    let root = arena.root();
    let provider = std::rc::Rc::new(std::cell::RefCell::new(arena));
    let resources = Resources::minima(root, provider)?;
    Ok((store.with_hylix(hylix)?, resources))
}

pub(super) fn install() -> Result<(Store, Resources)> {
    let store = fresh_store()?;
    #[cfg(feature = "mixed")]
    {
        install_resources(store)
    }
    #[cfg(not(feature = "mixed"))]
    {
        Ok((store, Resources::default()))
    }
}

#[cfg(target_family = "wasm")]
pub(super) fn reopen(store: Store, _source_version: u8) -> Result<(Store, Resources)> {
    #[cfg(feature = "mixed")]
    let (store, resources) = {
        #[cfg(feature = "v2")]
        let source_descriptor = if _source_version == 1 {
            let actor = store.open(&super::memory::v1::KEY)?;
            Some(actor.read(|scope, root| {
                let fleet = root
                    .children(scope, &super::memory::v1::KEY)?
                    .fleet
                    .reference(scope)?
                    .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                cdk_rsx_ashroot::Database::<crate::fleet::memory::v1::Fleet>::minima_root(
                    scope, fleet,
                )
                .map_err(|_| cdk_rsx_store::Error::Conversion)
            })?)
        } else {
            #[cfg(feature = "v3")]
            {
                if _source_version == 2 {
                    let actor = store.open(&super::memory::v2::KEY)?;
                    Some(actor.read(|scope, root| {
                        let fleet = root
                            .children(scope, &super::memory::v2::KEY)?
                            .fleet
                            .reference(scope)?
                            .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                        cdk_rsx_ashroot::Database::<crate::fleet::memory::v2::Fleet>::minima_root(
                            scope, fleet,
                        )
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
                let actor = store.open(&super::Mem::KEY)?;
                actor.read(|scope, root| {
                    let fleet = root
                        .children(scope, &super::Mem::KEY)?
                        .fleet
                        .reference(scope)?
                        .ok_or(cdk_rsx_store::Error::NotInstalled)?;
                    fleet::minima_root(scope, fleet).map_err(|_| cdk_rsx_store::Error::Conversion)
                })?
            }
        }
        .ok_or(cdk_rsx_ashroot::Error::Resource)?;
        // SAFETY: old-code generated shutdown dropped the previous providers.
        let arena = cdk_rsx_engine_minima::Arena::open(unsafe { Physical::acquire() }, descriptor)
            .map_err(|_| cdk_rsx_ashroot::Error::Resource)?;
        attach_resources(store, arena, false)?
    };
    #[cfg(not(feature = "mixed"))]
    let resources = Resources::default();
    Ok((store, resources))
}
