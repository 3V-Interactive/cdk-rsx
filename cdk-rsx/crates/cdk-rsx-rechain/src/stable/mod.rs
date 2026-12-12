//! Direct, bounded, local history in Hylix. Attach [Memory] instead of
//! [crate::memory::Memory] and bind with [crate::Runtime::bind_stable].
//! Stable blocks are immediately readable without an archive coordinator.
//! Logical limits still apply. Allow additional space for the index and
//! allocator, and handle expected capacity pressure before dispatch.
pub mod memory {
    pub mod v1;
}
use crate::{ChainConfig, block, memory as metadata};
use cdk_rsx_collections::hylix::{Blob, Map, retire};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Access, Detached, ModuleRef, Scope, hylix};
pub use memory::v1::Memory;
use memory::v1::{Data, KEY, Stored};

/// Construct the owner and its private chain metadata in the same frame.
/// The parent must attach the returned ticket before the frame ends.
pub fn new<'s>(scope: &Scope<'s>, configs: &[ChainConfig<'_>]) -> Result<Detached<'s, Memory>> {
    let child = metadata::new(scope, configs)?;
    let owner = hylix::create(scope, &KEY, Data { chains: Map::new() })?;
    owner
        .reference()
        .children(scope, &KEY)?
        .metadata
        .attach(scope, child)?;
    Ok(owner)
}

pub(crate) fn metadata(
    access: &impl Access,
    module: ModuleRef<Memory>,
) -> Result<ModuleRef<metadata::Memory>> {
    module
        .children(access, &KEY)?
        .metadata
        .reference(access)?
        .ok_or(Error::Corrupt("missing stable Rechain metadata"))
}

/// Reconcile settings before binding at startup. Existing records keep
/// their original index, content and commitment.
pub fn configure(
    scope: &Scope<'_>,
    module: ModuleRef<Memory>,
    configs: &[ChainConfig<'_>],
) -> Result<()> {
    metadata::configure(scope, metadata(scope, module)?, configs)
}

pub(crate) struct History(hylix::binding::Memory<Memory>);

impl History {
    pub(crate) fn bind(module: ModuleRef<Memory>) -> Self {
        Self(hylix::binding::Memory::bind(module, &KEY))
    }

    pub(crate) fn count(&self, access: &impl Access, id: u8) -> Result<u64> {
        let data = self.0.view(access).read()?;
        Ok(data.chains.get(&id).map_or(0, |chain| chain.len() as u64))
    }

    /// The caller has completed all business rejections. Never recover
    /// locally from a failure while publishing an owner or a record.
    pub(crate) fn append(
        &self,
        scope: &Scope<'_>,
        id: u8,
        index: u64,
        header: &[u8],
        payload: &[u8],
        opening: block::Hash,
    ) -> Result<()> {
        let mut data = self.0.view(scope).write()?;
        if !data.chains.contains_key(&id) {
            data.chains.insert(id, Map::new());
        }
        let mut chain = data
            .chains
            .get_mut(&id)
            .ok_or(Error::Corrupt("missing stable chain"))?;
        let stored = Stored {
            header: store_bytes(header),
            payload: store_bytes(payload),
            opening,
        };
        if chain.insert(index, stored).is_some() {
            return Err(Error::Corrupt("duplicate stable Rechain index"));
        }
        Ok(())
    }

    /// A size refusal stops the range before fetching the immutable blobs.
    pub(crate) fn load(
        &self,
        access: &impl Access,
        id: u8,
        index: u64,
        budget: u64,
    ) -> Result<Option<metadata::Record<'static>>> {
        let data = self.0.view(access).read()?;
        let chain = data
            .chains
            .get(&id)
            .ok_or(Error::Corrupt("missing stable chain"))?;
        let record = chain
            .get(&index)
            .ok_or(Error::Corrupt("missing stable Rechain index"))?;
        if record.size() > budget {
            return Ok(None);
        }
        let header = block::decode_header(&record.header.to_transient())
            .map_err(|_| Error::Corrupt("stable Rechain header"))?;
        Ok(Some(metadata::Record {
            header,
            payload: record.payload.to_transient().into(),
            opening: record.opening,
            size: record.size(),
        }))
    }

    /// Called only for a verified archive acknowledgement. Moving a block
    /// out of the map transfers both blob owners, which must be retired.
    pub(crate) fn release(
        &self,
        scope: &Scope<'_>,
        id: u8,
        range: std::ops::Range<u64>,
    ) -> Result<u64> {
        let mut data = self.0.view(scope).write()?;
        let mut chain = data
            .chains
            .get_mut(&id)
            .ok_or(Error::Corrupt("missing stable chain"))?;
        let mut bytes = 0u64;
        for index in range {
            let record = chain
                .remove(&index)
                .ok_or(Error::Corrupt("missing stable Rechain index"))?;
            bytes = bytes
                .checked_add(record.size())
                .ok_or(Error::Corrupt("stable prefix size"))?;
            retire(record);
        }
        Ok(bytes)
    }
}

// A cross-segment Hylix edit materializes the full edited range. Bound
// each edit even for a megabyte payload. Small writes need no staging.
fn store_bytes(bytes: &[u8]) -> Blob {
    const CHUNK: usize = 4096;
    if bytes.len() <= CHUNK {
        return Blob::from_slice(bytes);
    }
    Blob::from_reader(bytes.len(), &mut [0; CHUNK], |at, chunk| {
        chunk.copy_from_slice(&bytes[at..at + chunk.len()]);
        Ok(())
    })
}

impl Stored {
    fn size(&self) -> u64 {
        self.header.len() as u64 + self.payload.len() as u64 + self.opening.len() as u64
    }
}
