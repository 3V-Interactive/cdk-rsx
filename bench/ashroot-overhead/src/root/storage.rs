//! Physical providers are restored before any owning domain bindings.
use cdk_rsx_ashroot::{Error, Result};
use cdk_rsx_store::Store;

#[cfg(all(any(feature = "hylix", feature = "minima"), target_family = "wasm"))]
type Physical = cdk_rsx_platform::StableMemory;
#[cfg(all(
    any(feature = "hylix", feature = "minima"),
    not(target_family = "wasm")
))]
type Physical = cdk_rsx_platform::memory::VecMemory;

#[derive(Clone)]
pub(super) struct Resources {
    pub domain: crate::domain::Resources,
    pub components: crate::components::Resources,
    #[cfg(feature = "minima")]
    pub root: cdk_rsx_engine_minima::Root,
    #[cfg(feature = "minima")]
    provider: std::rc::Rc<std::cell::RefCell<cdk_rsx_engine_minima::Arena<Physical>>>,
}
impl Resources {
    pub fn data(&self) -> super::memory::Data {
        super::memory::Data {
            config: Default::default(),
            #[cfg(feature = "minima")]
            minima: Some(self.root.clone()),
        }
    }
    pub fn reconstruct(&self) -> Result<()> {
        #[cfg(feature = "minima")]
        {
            let _ = crate::domain::Resources::minima(self.root.clone(), self.provider.clone())?;
            Ok(())
        }
        #[cfg(not(feature = "minima"))]
        Err(Error::Resource)
    }
}

pub(super) fn install() -> Result<(Store, Resources)> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    #[cfg(any(feature = "hylix", feature = "minima"))]
    {
        #[cfg(target_family = "wasm")]
        let physical = unsafe { Physical::acquire() };
        #[cfg(not(target_family = "wasm"))]
        let physical = Physical::new();
        #[cfg(feature = "hylix")]
        {
            let arena = cdk_rsx_engine_hylix::Arena::format(physical, super::Mem::HYLIX_CONTRACT)
                .map_err(|_| Error::Resource)?;
            Ok((
                store.with_hylix(arena)?,
                Resources {
                    domain: Default::default(),
                    components: Default::default(),
                },
            ))
        }
        #[cfg(feature = "minima")]
        {
            let arena =
                cdk_rsx_engine_minima::Arena::format(physical).map_err(|_| Error::Resource)?;
            attach_minima(store, arena)
        }
    }
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    Ok((
        store,
        Resources {
            domain: Default::default(),
            components: Default::default(),
        },
    ))
}

#[cfg(feature = "minima")]
fn attach_minima(
    store: Store,
    arena: cdk_rsx_engine_minima::Arena<Physical>,
) -> Result<(Store, Resources)> {
    let root = arena.root();
    let provider = std::rc::Rc::new(std::cell::RefCell::new(arena));
    let domain = crate::domain::Resources::minima(root.clone(), provider.clone())?;
    let components = crate::components::Resources::minima(root.clone(), provider.clone())?;
    Ok((
        store,
        Resources {
            domain,
            components,
            root,
            provider,
        },
    ))
}

#[cfg(target_family = "wasm")]
pub(super) fn reopen(store: Store, source_version: u8) -> Result<(Store, Resources)> {
    #[cfg(feature = "hylix")]
    {
        // SAFETY: generated shutdown retired the previous transient provider.
        let physical = unsafe { Physical::acquire() };
        let arena = cdk_rsx_engine_hylix::Arena::open(physical, super::Mem::HYLIX_CONTRACT)
            .map_err(|_| Error::Resource)?;
        let _ = source_version;
        Ok((
            store.with_hylix(arena)?,
            Resources {
                domain: Default::default(),
                components: Default::default(),
            },
        ))
    }
    #[cfg(feature = "minima")]
    {
        #[cfg(feature = "v2")]
        let root = if source_version == 1 {
            store
                .open(&super::memory::v1::KEY)?
                .read(|s, r| Ok(r.read(s, &super::memory::v1::KEY)?.minima.clone()))?
        } else {
            store
                .open(&super::Mem::KEY)?
                .read(|s, r| Ok(r.read(s, &super::Mem::KEY)?.minima.clone()))?
        };
        #[cfg(not(feature = "v2"))]
        let root = store
            .open(&super::Mem::KEY)?
            .read(|s, r| Ok(r.read(s, &super::Mem::KEY)?.minima.clone()))?;
        let root = root.ok_or(Error::Resource)?;
        // SAFETY: generated shutdown retired the previous transient provider.
        let physical = unsafe { Physical::acquire() };
        let arena =
            cdk_rsx_engine_minima::Arena::open(physical, root).map_err(|_| Error::Resource)?;
        attach_minima(store, arena)
    }
    #[cfg(not(any(feature = "hylix", feature = "minima")))]
    {
        let _ = source_version;
        Ok((
            store,
            Resources {
                domain: Default::default(),
                components: Default::default(),
            },
        ))
    }
}
