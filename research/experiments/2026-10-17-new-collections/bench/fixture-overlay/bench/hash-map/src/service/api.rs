//! Timed public scoped hash operations. Host models verify logical results.
use super::BenchView;
use cdk_rsx_collections::HashMap;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Error, Result};
use map_bench_protocol::api::{Output, Request};

impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn api_read(&self, request: &Request) -> Result<Output> {
        let data = self.memory.data()?;
        let mut out = Output::default();
        match request.operation.as_str() {
            "len" => out.values.push(Some(data.len()?)),
            "is_empty" => out.values.push(Some(u64::from(data.is_empty()?))),
            "get" => {
                for key in &request.keys {
                    out.values.push(data.get(key)?);
                }
            }
            "contains_key" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(data.contains_key(key)?)));
                }
            }
            "iter" => {
                for item in data.iter()?.take(request.limit as usize) {
                    let (key, value) = item?;
                    out.checksum = out.checksum.wrapping_add(key.wrapping_mul(17) ^ value);
                    out.visited += 1;
                }
            }
            "get_key_value" => {
                for key in &request.keys {
                    if let Some((key, value)) = data.get_key_value(key)? {
                        out.ids.push(key.to_le_bytes().to_vec());
                        out.values.push(Some(value));
                    } else {
                        out.ids.push(vec![]);
                        out.values.push(None);
                    }
                }
            }
            "keys" => {
                for key in data.keys()?.take(request.limit as usize) {
                    out.checksum = out.checksum.wrapping_add(key?);
                    out.visited += 1;
                }
            }
            "values" => {
                for value in data.values()?.take(request.limit as usize) {
                    out.checksum = out.checksum.wrapping_add(value?);
                    out.visited += 1;
                }
            }
            "storage" => {
                let _ = data.storage()?;
                out.visited = 1;
            }
            "iter_prefix" => {
                for item in data.iter()?.take(request.limit as usize) {
                    let (key, value) = item?;
                    out.ids.push(key.to_le_bytes().to_vec());
                    out.values.push(Some(value));
                }
            }
            "try_next" => {
                let mut cursor = data.iter()?;
                for _ in 0..request.limit {
                    let Some((key, value)) = cursor.try_next()? else {
                        break;
                    };
                    out.checksum = out.checksum.wrapping_add(key.wrapping_mul(17) ^ value);
                    out.visited += 1;
                }
            }
            "try_next_key" => {
                let mut cursor = data.iter()?;
                for _ in 0..request.limit {
                    let Some(key) = cursor.try_next_key()? else {
                        break;
                    };
                    out.checksum = out.checksum.wrapping_add(key);
                    out.visited += 1;
                }
            }
            "cursor_keys" => {
                for key in data.iter()?.keys().take(request.limit as usize) {
                    out.checksum = out.checksum.wrapping_add(key?);
                    out.visited += 1;
                }
            }
            "cursor_values" => {
                for value in data.iter()?.values().take(request.limit as usize) {
                    out.checksum = out.checksum.wrapping_add(value?);
                    out.visited += 1;
                }
            }
            "keys_try_next" => {
                let mut cursor = data.keys()?;
                for _ in 0..request.limit {
                    let Some(key) = cursor.try_next()? else {
                        break;
                    };
                    out.checksum = out.checksum.wrapping_add(key);
                    out.visited += 1;
                }
            }
            "values_try_next" => {
                let mut cursor = data.values()?;
                for _ in 0..request.limit {
                    let Some(value) = cursor.try_next()? else {
                        break;
                    };
                    out.checksum = out.checksum.wrapping_add(value);
                    out.visited += 1;
                }
            }
            "find" => {
                if let Some((key, value)) = data.find(|key, _| Ok(*key == request.offset))? {
                    out.ids.push(key.to_le_bytes().to_vec());
                    out.values.push(Some(value));
                }
            }
            "any" => out.values.push(Some(u64::from(
                data.any(|key, _| Ok(*key == request.offset))?,
            ))),
            "all" => out.values.push(Some(u64::from(
                data.all(|key, _| Ok(*key < request.offset))?,
            ))),
            "for_each" => data.for_each(|key, value| {
                out.checksum = out.checksum.wrapping_add(key.wrapping_mul(17) ^ value);
                out.visited += 1;
                Ok(())
            })?,
            "fold" => {
                return data.fold(Output::default(), |mut out, key, value| {
                    out.checksum = out.checksum.wrapping_add(key.wrapping_mul(17) ^ value);
                    out.visited += 1;
                    Ok(out)
                });
            }
            "scratch" => {
                let saved = self.memory.get()?.scratch.ok_or(Error::NotFound)?;
                out.values.push(Some(self.memory.bind(saved).len()?));
            }
            _ => return Err(Error::InvalidInput("unknown HashMap read workload")),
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
                    data.put(*key, key.wrapping_add(request.offset))?;
                }
            }
            "insert" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(
                        data.insert(*key, key.wrapping_add(request.offset))?,
                    )));
                }
            }
            "swap" => {
                for key in &request.keys {
                    out.values
                        .push(data.swap(*key, key.wrapping_add(request.offset))?);
                }
            }
            "edit" => {
                for key in &request.keys {
                    out.values.push(data.edit(key, |value| {
                        *value = value.wrapping_add(request.offset);
                        Ok(*value)
                    })?);
                }
            }
            "replace" => {
                for key in &request.keys {
                    out.values
                        .push(data.replace(*key, key.wrapping_add(request.offset))?);
                }
            }
            "upsert" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(data.upsert(*key, |old| {
                        Ok(old.unwrap_or(*key).wrapping_add(request.offset))
                    })?)));
                }
            }
            "extend" => out.values.push(Some(
                data.extend(
                    request
                        .keys
                        .iter()
                        .map(|key| (*key, key.wrapping_add(request.offset))),
                )?,
            )),
            "try_extend" => out.values.push(Some(
                data.try_extend(
                    request
                        .keys
                        .iter()
                        .map(|key| Ok((*key, key.wrapping_add(request.offset)))),
                )?,
            )),
            "remove" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(data.remove(key)?)));
                }
            }
            "take" => {
                for key in &request.keys {
                    out.values.push(data.take(key)?);
                }
            }
            "clear" => out
                .values
                .push(Some(data.clear(request.limit as usize)? as u64)),
            "new_empty" => {
                let saved = self.memory.create(|tx| HashMap::new(tx))?;
                self.memory.set_scratch(Some(saved))?;
                out.values.push(Some(self.memory.bind(saved).len()?));
            }
            _ => return Err(Error::InvalidInput("unknown HashMap write workload")),
        }
        Ok(out)
    }
}
