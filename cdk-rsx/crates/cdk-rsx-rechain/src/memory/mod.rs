//! Owner-private state construction and projection. Parents attach Memory only.
pub mod v1;
use crate::{ChainConfig, Result};
use cdk_rsx_collections::nyxus::Vec as RetainedVec;
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
use v1::KEY;
pub use v1::Memory;

pub(crate) fn same_contract(saved: &v1::ChainState, config: &ChainConfig<'_>) -> bool {
    saved.source.as_slice() == config.source.as_slice()
        && saved.genesis == config.genesis
        && crate::block::encode(&config.contract)
            .is_ok_and(|bytes| bytes == saved.contract.as_slice())
        && saved.hook_data.as_slice() == config.hook_data
}
fn chain(config: &ChainConfig<'_>) -> Result<v1::ChainState> {
    Ok(v1::ChainState {
        name: config.name.into(),
        description: config.description.into(),
        limits: limits(config.limits),
        source: RetainedVec::from_transient(config.source.as_slice().to_vec()),
        genesis: config.genesis,
        contract: RetainedVec::from_transient(
            crate::block::encode(&config.contract)
                .map_err(|_| cdk_rsx_reactor::Error::InvalidInput("record contract encoding"))?,
        ),
        hook_data: RetainedVec::from_transient(config.hook_data.clone()),
        blinding: v1::BlindingKey {
            ready: false,
            epoch: 0,
            seed: [0; 32],
        },
        history: cdk_rsx_collections::nyxus::Queue::new(),
        first: 0,
        next: 0,
        phash: v1::ParentHash::default(),
        local_bytes: 0,
    })
}
pub(crate) fn save_block(header: Vec<u8>, block: crate::block::Block) -> v1::StoredBlock {
    v1::StoredBlock {
        header: RetainedVec::from_transient(header),
        payload: RetainedVec::from_transient(block.payload),
        opening: block.opening,
    }
}

/// A public read borrows retained payloads. Only a stable read or a request
/// for an owned original block needs a transient copy.
pub(crate) struct Record<'a> {
    pub header: crate::RecordHeader,
    pub payload: std::borrow::Cow<'a, [u8]>,
    pub opening: crate::block::Hash,
    pub size: u64,
}
impl Record<'_> {
    pub fn into_block(self) -> crate::block::Block {
        crate::block::Block {
            header: self.header,
            payload: self.payload.into_owned(),
            opening: self.opening,
        }
    }
}

pub(crate) fn load(saved: &v1::StoredBlock, budget: u64) -> Result<Option<Record<'_>>> {
    let size = stored_bytes(saved);
    if size > budget {
        return Ok(None);
    }
    let header = crate::block::decode_header(saved.header.as_slice())
        .map_err(|_| cdk_rsx_reactor::Error::Corrupt("retained record header"))?;
    Ok(Some(Record {
        header,
        payload: saved.payload.as_slice().into(),
        opening: saved.opening,
        size,
    }))
}
pub(crate) fn stored_bytes(saved: &v1::StoredBlock) -> u64 {
    (saved.header.len() + saved.payload.len() + 32) as u64
}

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
    let mut chains = cdk_rsx_collections::nyxus::Map::new();
    for config in configs {
        chains.insert(config.id, chain(config)?);
    }
    scope.create(&KEY, v1::Data { chains }).map_err(Into::into)
}
pub(crate) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &KEY)
}

/// Committed range length at startup. Disabled chains still advance next.
pub(crate) fn retained_count(chain: &v1::ChainState) -> Result<u64> {
    if !chain.limits.record {
        return Ok(0);
    }
    chain
        .next
        .checked_sub(chain.first)
        .ok_or(cdk_rsx_reactor::Error::Corrupt("Rechain range"))
}

/// Reconcile installation configuration before constructing the actor's one
/// Runtime binding. Existing chains retain every block and their counters;
/// declarations may add chains or change admission limits and descriptions.
/// A live Runtime must not be reused after this startup operation.
pub fn configure(
    scope: &Scope<'_>,
    module: ModuleRef<Memory>,
    configs: &[ChainConfig<'_>],
) -> Result<()> {
    crate::validate_configs(configs)?;
    let binding = bind(module);
    let view = binding.view(scope);
    {
        let saved = view.read()?;
        for id in 0u8..=255 {
            let Some(old) = saved.chains.get(&id) else {
                continue;
            };
            let Some(new) = configs.iter().find(|c| c.id == id) else {
                return Err(cdk_rsx_reactor::Error::InvalidInput(
                    "cannot remove a Rechain chain",
                ));
            };
            if (old.next > 0 && old.limits.record != new.limits.record)
                || ((old.next > 0 || old.blinding.ready) && !same_contract(old, new))
                || new.limits.max_local_records < retained_count(old)?
                || new.limits.max_local_bytes < old.local_bytes
            {
                return Err(cdk_rsx_reactor::Error::InvalidInput(
                    "Rechain configuration would violate retained history",
                ));
            }
        }
    }
    let mut additions = std::collections::BTreeMap::new();
    {
        let saved = view.read()?;
        for c in configs {
            if !saved.chains.contains_key(&c.id) {
                additions.insert(c.id, chain(c)?);
            }
        }
    }
    // All expected rejections precede the first mutation.
    let mut saved = view.write()?;
    for c in configs {
        if let Some(old) = saved.chains.get_mut(&c.id) {
            if old.next == 0 && !old.blinding.ready {
                old.source = RetainedVec::from_transient(c.source.as_slice().to_vec());
                old.genesis = c.genesis;
                old.contract = RetainedVec::from_transient(
                    crate::block::encode(&c.contract).expect("fixed bounded record contract"),
                );
                old.hook_data = RetainedVec::from_transient(c.hook_data.clone());
            }
            old.name = c.name.into();
            old.description = c.description.into();
            old.limits = limits(c.limits);
        } else {
            saved
                .chains
                .insert(c.id, additions.remove(&c.id).expect("prepared new chain"));
        }
    }
    Ok(())
}
