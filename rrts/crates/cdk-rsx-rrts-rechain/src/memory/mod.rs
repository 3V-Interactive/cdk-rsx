//! Owner-private state construction and projection. Parents attach Memory only.
pub mod v1;
use crate::{ChainConfig, Result};
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};
pub use v1::Memory;
use v1::KEY;

pub(crate) fn limits(value: crate::Limits) -> v1::SavedLimits {
    v1::SavedLimits {
        record: value.record,
        max_payload_bytes: value.max_payload_bytes,
        max_local_records: value.max_local_records,
        max_local_bytes: value.max_local_bytes,
    }
}
/// Construct a detached library module inside the caller's shared root frame.
/// The parent must attach this ticket before the frame ends.
pub fn new<'s>(scope: &Scope<'s>, configs: &[ChainConfig<'_>]) -> Result<Detached<'s, Memory>> {
    crate::validate_configs(configs)?;
    let entries = configs
        .iter()
        .map(|c| {
            (
                c.id,
                v1::ChainState {
                    name: c.name.into(),
                    description: c.description.into(),
                    limits: limits(c.limits),
                    history: cdk_rsx_common::hylix::Queue::new(),
                    first: 0,
                    next: 0,
                    phash: v1::ParentHash::default(),
                    local_bytes: 0,
                },
            )
        })
        ;
    let mut chains=cdk_rsx_common::hylix::Map::new();
    for (key,value) in entries { chains.insert(key,value); }
    cdk_rsx_store::hylix::create(scope, &KEY, v1::Data { chains }).map_err(Into::into)
}
pub(crate) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &KEY)
}

/// Reconcile installation configuration before constructing the actor's one
/// Runtime binding. Existing chains retain every block and their counters;
/// declarations may add chains or change admission limits and descriptions.
/// A live Runtime must not be reused after this startup operation.
pub fn configure(scope: &Scope<'_>, module: ModuleRef<Memory>, configs: &[ChainConfig<'_>]) -> Result<()> {
    crate::validate_configs(configs)?;
    let binding = bind(module);
    let view = binding.view(scope);
    {
        let saved = view.read()?;
        for id in 0u8..=255 {
            let Some(old) = saved.chains.get(&id) else { continue };
            let Some(new) = configs.iter().find(|c| c.id == id) else {
                return Err(cdk_rsx_common::Error::InvalidInput("cannot remove a Rechain chain"));
            };
            if (old.next > 0 && old.limits.record != new.limits.record)
                || new.limits.max_local_records < old.history.len() as u64
                || new.limits.max_local_bytes < old.local_bytes {
                return Err(cdk_rsx_common::Error::InvalidInput("Rechain configuration would violate retained history"));
            }
        }
    }
    // All expected rejections precede the first mutation.
    let mut saved = view.write()?;
    for c in configs {
        if let Some(mut old) = saved.chains.get_mut(&c.id) {
            cdk_rsx_common::hylix::replace(&mut old.name, c.name.into());
            cdk_rsx_common::hylix::replace(&mut old.description, c.description.into());
            old.limits = limits(c.limits);
        } else {
            saved.chains.insert(c.id, v1::ChainState {
                name: c.name.into(), description: c.description.into(), limits: limits(c.limits),
                history: cdk_rsx_common::hylix::Queue::new(), first: 0, next: 0,
                phash: v1::ParentHash::default(), local_bytes: 0,
            });
        }
    }
    Ok(())
}
