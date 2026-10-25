//! Byte-ordered RadixMap workloads; numeric and compressed text-prefix corpora.
use super::BenchView;
use cdk_rsx_collections::RadixMap;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Error, Result};
use map_bench_protocol::api::{Output, Request, checksum_step};
use std::ops::Bound;

fn pairs(items: impl IntoIterator<Item = (Vec<u8>, u64)>) -> Output {
    let mut out = Output::default();
    for (key, value) in items {
        out.ids.push(key);
        out.values.push(Some(value));
    }
    out
}
fn digest(items: impl IntoIterator<Item = Result<(Vec<u8>, u64)>>) -> Result<Output> {
    let mut out = Output::default();
    for item in items {
        let (key, value) = item?;
        let number = u64::from_be_bytes(
            key.as_slice()
                .try_into()
                .map_err(|_| Error::InvalidInput("numeric fixture key"))?,
        );
        out.checksum = checksum_step(checksum_step(out.checksum, number), value);
        out.visited += 1;
    }
    Ok(out)
}
fn number(key: &[u8]) -> Result<u64> {
    Ok(u64::from_be_bytes(
        key.try_into()
            .map_err(|_| Error::InvalidInput("numeric fixture key"))?,
    ))
}
fn scalar_digest(items: impl IntoIterator<Item = Result<u64>>) -> Result<Output> {
    let mut out = Output::default();
    for item in items {
        out.checksum = checksum_step(out.checksum, item?);
        out.visited += 1;
    }
    Ok(out)
}
impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn api_read(&self, request: &Request) -> Result<Output> {
        let (operation, data) = if let Some(operation) = request.operation.strip_prefix("corpus_") {
            let saved = self.memory.get()?.scratch.ok_or(Error::NotFound)?;
            (operation, self.memory.bind(saved))
        } else {
            (request.operation.as_str(), self.memory.data()?)
        };
        let mut out = Output::default();
        let after = request.ids.first().map(Vec::as_slice);
        match operation {
            "len" => out.values.push(Some(data.len()?)),
            "is_empty" => out.values.push(Some(u64::from(data.is_empty()?))),
            "get" => {
                for key in &request.keys {
                    out.values.push(data.get(&key.to_be_bytes())?);
                }
            }
            "get_bytes" => {
                for key in &request.ids {
                    out.values.push(data.get(key)?);
                }
            }
            "contains_key" => {
                for key in &request.keys {
                    out.values
                        .push(Some(u64::from(data.contains_key(&key.to_be_bytes())?)));
                }
            }
            "first" => return Ok(pairs(data.first()?)),
            "last" => return Ok(pairs(data.last()?)),
            "longest_prefix" => return Ok(pairs(data.longest_prefix(&request.bytes)?)),
            "page" => return Ok(pairs(data.page(after, request.limit as usize)?)),
            "prefix" => {
                return Ok(pairs(data.prefix(
                    &request.bytes,
                    after,
                    request.limit as usize,
                )?));
            }
            "range" => {
                let lower = request.offset.to_be_bytes();
                let upper = request.keys.first().map(|key| key.to_be_bytes());
                return Ok(pairs(
                    data.range(
                        Bound::Included(lower.as_slice()),
                        upper
                            .as_ref()
                            .map_or(Bound::Unbounded, |upper| Bound::Excluded(upper.as_slice())),
                        request.limit as usize,
                    )?,
                ));
            }
            "range_bytes" => {
                let lower = request
                    .ids
                    .first()
                    .map_or(Bound::Unbounded, |key| Bound::Included(key.as_slice()));
                let upper = request
                    .ids
                    .get(1)
                    .map_or(Bound::Unbounded, |key| Bound::Excluded(key.as_slice()));
                return Ok(pairs(data.range(lower, upper, request.limit as usize)?));
            }
            "iter" => return digest(data.iter()?.take(request.limit as usize)),
            "prefix_iter" => {
                return digest(
                    data.prefix_iter(&request.bytes)?
                        .take(request.limit as usize),
                );
            }
            "storage" => {
                let _ = data.storage()?;
                out.visited = 1;
            }
            "range_iter" => {
                let lower = request.offset.to_be_bytes();
                let upper = request.keys.first().map(|key| key.to_be_bytes());
                return digest(
                    data.range_iter(
                        Bound::Included(lower.as_slice()),
                        upper
                            .as_ref()
                            .map_or(Bound::Unbounded, |upper| Bound::Excluded(upper.as_slice())),
                    )?
                    .take(request.limit as usize),
                );
            }
            "keys" => {
                return scalar_digest(
                    data.keys()?
                        .take(request.limit as usize)
                        .map(|key| number(&key?)),
                );
            }
            "values" => return scalar_digest(data.values()?.take(request.limit as usize)),
            "cursor_keys" => {
                return scalar_digest(
                    data.iter()?
                        .keys()
                        .take(request.limit as usize)
                        .map(|key| number(&key?)),
                );
            }
            "cursor_values" => {
                return scalar_digest(data.iter()?.values().take(request.limit as usize));
            }
            "try_next" => {
                let mut cursor = data.iter()?;
                for _ in 0..request.limit {
                    let Some((key, value)) = cursor.try_next()? else {
                        break;
                    };
                    out.checksum = checksum_step(checksum_step(out.checksum, number(&key)?), value);
                    out.visited += 1;
                }
            }
            "try_next_key" => {
                let mut cursor = data.iter()?;
                for _ in 0..request.limit {
                    let Some(key) = cursor.try_next_key()? else {
                        break;
                    };
                    out.checksum = checksum_step(out.checksum, number(&key)?);
                    out.visited += 1;
                }
            }
            "keys_try_next" => {
                let mut cursor = data.keys()?;
                for _ in 0..request.limit {
                    let Some(key) = cursor.try_next()? else {
                        break;
                    };
                    out.checksum = checksum_step(out.checksum, number(&key)?);
                    out.visited += 1;
                }
            }
            "values_try_next" => {
                let mut cursor = data.values()?;
                for _ in 0..request.limit {
                    let Some(value) = cursor.try_next()? else {
                        break;
                    };
                    out.checksum = checksum_step(out.checksum, value);
                    out.visited += 1;
                }
            }
            "scratch" => {
                let saved = self.memory.get()?.scratch.ok_or(Error::NotFound)?;
                out.values.push(Some(self.memory.bind(saved).len()?));
            }
            _ => return Err(Error::InvalidInput("unknown RadixMap read workload")),
        }
        Ok(out)
    }
}
impl<A: MutAccess> BenchView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn api_write(&self, request: &Request) -> Result<Output> {
        let data = self.memory.data()?;
        let mut out = Output::default();
        match request.operation.as_str() {
            "put" => {
                for key in &request.keys {
                    data.put(&key.to_be_bytes(), key.wrapping_add(request.offset))?;
                }
            }
            "insert" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(
                        data.insert(&key.to_be_bytes(), key.wrapping_add(request.offset))?,
                    )));
                }
            }
            "swap" => {
                for key in &request.keys {
                    out.values
                        .push(data.swap(&key.to_be_bytes(), key.wrapping_add(request.offset))?);
                }
            }
            "edit" => {
                for key in &request.keys {
                    out.values.push(Some(data.edit(&key.to_be_bytes(), |value| {
                        *value = value.wrapping_add(request.offset);
                        Ok(*value)
                    })?));
                }
            }
            "take" => {
                for key in &request.keys {
                    out.values.push(data.take(&key.to_be_bytes())?);
                }
            }
            "remove" => {
                for key in &request.keys {
                    out.values
                        .push(Some(u64::from(data.remove(&key.to_be_bytes())?)));
                }
            }
            "clear" => out
                .values
                .push(Some(data.clear(request.limit as usize)? as u64)),
            "new_empty" => {
                let saved = self.memory.create(|tx| RadixMap::new(tx))?;
                self.memory.set_scratch(Some(saved))?;
                out.values.push(Some(self.memory.bind(saved).len()?));
            }
            "prepare_corpus" => {
                if request.ids.len() != request.keys.len() {
                    return Err(Error::InvalidInput("corpus fixture pairs"));
                }
                let saved = self.memory.create(|tx| RadixMap::new(tx))?;
                let corpus = self.memory.bind(saved);
                for (key, value) in request.ids.iter().zip(&request.keys) {
                    corpus.put(key, *value)?;
                }
                self.memory.set_scratch(Some(saved))?;
            }
            _ => return Err(Error::InvalidInput("unknown RadixMap write workload")),
        }
        Ok(out)
    }
}
