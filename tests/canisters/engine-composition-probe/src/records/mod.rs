pub mod memory;
use crate::api::{HylixSnapshot, ObsoleteGenerations};
use cdk_rsx_collections::hylix::{self, Blob};
use cdk_rsx_engine_hylix::{Block, Codec, Error, encode, with_storage_read};
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, binding = cdk_rsx_store::hylix::binding, view = View)]
pub(crate) struct Records;
const OBSOLETE: &[u8] = b"intentionally retired during V2 conversion";

fn obsolete_blocks(data: &memory::v1::Data) -> Vec<Block> {
    // The pinned Blob codec stores the nonowning Block followed by the length.
    // Never reconstruct a second owning Blob from these bytes.
    data.entries
        .iter()
        .map(|(_, row)| {
            let encoded = encode(&row.obsolete);
            Block::decode(&encoded[..Block::SIZE]).expect("V1 obsolete Blob identity")
        })
        .collect()
}

fn count_generations(blocks: &[Block]) -> Result<ObsoleteGenerations> {
    let mut identities = std::collections::BTreeSet::new();
    with_storage_read(|storage| {
        let mut counts = ObsoleteGenerations { live: 0, stale: 0 };
        for &block in blocks {
            assert!(!block.is_null() && identities.insert((block.offset(), block.generation())));
            match storage.len(block) {
                Ok(len) => {
                    assert_eq!(len, OBSOLETE.len() as u64);
                    let mut bytes = [0; OBSOLETE.len()];
                    storage.read(block, 0, &mut bytes)?;
                    assert_eq!(bytes, OBSOLETE);
                    counts.live += 1;
                }
                Err(Error::Corrupt("stale Hylix block")) => counts.stale += 1,
                Err(error) => return Err(error),
            }
        }
        Ok(counts)
    })
    .map_err(|_| cdk_rsx_store::Error::Hylix)
}

fn value(index: u64, salt: u64) -> u64 {
    index * 31 + salt * 1013 + 7
}
fn populate(data: &mut Mem::Data, count: u64, salt: u64) {
    data.entries.clear();
    hylix::replace(&mut data.blob, Blob::new());
    for index in 0..count {
        let nested: Vec<u8> = (0..64)
            .map(|offset| ((index + salt + offset) % 251) as u8)
            .collect();
        data.entries.insert(
            index,
            Mem::Row {
                value: value(index, salt),
                nested: Blob::from_slice(&nested),
                #[cfg(not(feature = "v2"))]
                obsolete: Blob::from_slice(OBSOLETE),
                #[cfg(feature = "v2")]
                added: value(index, salt) + 5000,
            },
        );
    }
    let len = if salt % 2 == 0 { 100_000 } else { 6000 };
    let bytes: Vec<u8> = (0..len)
        .map(|index| ((index as u64 + salt) % 251) as u8)
        .collect();
    data.blob = Blob::from_slice(&bytes);
    data.revision = salt;
}
impl<A: Access> View<'_, A> {
    pub(crate) fn obsolete_generations(&self) -> Result<ObsoleteGenerations> {
        let data = self.memory.read()?;
        #[cfg(not(feature = "v2"))]
        let generations = obsolete_blocks(&data);
        #[cfg(feature = "v2")]
        let generations = data.obsolete_generations.to_transient();
        count_generations(&generations)
    }

    pub(crate) fn snapshot(&self) -> Result<HylixSnapshot> {
        let data = self.memory.read()?;
        let mut keys = Vec::new();
        let mut values = Vec::new();
        let mut nested = Vec::new();
        let mut nested_carriers = Vec::new();
        let mut added = Vec::new();
        for (key, value) in data.entries.iter() {
            keys.push(*key);
            values.push(value.value);
            nested.push(value.nested.to_transient());
            nested_carriers.push(cdk_rsx_engine_hylix::encode(&value.nested));
            #[cfg(feature = "v2")]
            added.push(value.added);
            #[cfg(not(feature = "v2"))]
            added.push(0);
        }
        let mut carriers = cdk_rsx_engine_hylix::encode(&data.entries);
        carriers.extend_from_slice(&cdk_rsx_engine_hylix::encode(&data.blob));
        Ok(HylixSnapshot {
            schema: {
                #[cfg(feature = "v2")]
                {
                    data.migration
                }
                #[cfg(not(feature = "v2"))]
                {
                    1
                }
            },
            keys,
            values,
            blob: data.blob.to_transient(),
            carriers,
            nested,
            nested_carriers,
            added,
            revision: data.revision,
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn seed(&self, count: u32) -> Result<()> {
        let mut data = self.memory.write()?;
        assert!(data.entries.is_empty() && data.blob.is_empty());
        populate(&mut data, u64::from(count), 0);
        Ok(())
    }
    pub(crate) fn rewrite(&self, salt: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        let count = data.entries.len() as u64;
        assert!(count != 0);
        populate(&mut data, count, salt);
        Ok(())
    }
}
