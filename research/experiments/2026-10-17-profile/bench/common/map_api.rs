//! Complete Map API workloads. Setup, state restoration and correctness checks
//! belong to the host runner; this module performs the operation being measured.
use super::BenchView;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Error, Result};
use map_bench_protocol::api::{Output, Request, checksum_step};
use map_bench_protocol::ordinal;
use std::ops::Bound;

fn entry(out: &mut Output, (key, value): (u64, u64)) {
    out.visited += 1;
    out.checksum = checksum_step(checksum_step(out.checksum, key), value);
}
fn scalar(out: &mut Output, value: u64) {
    out.visited += 1;
    out.checksum = checksum_step(out.checksum, value);
}
fn pair(out: &mut Output, value: Option<(u64, u64)>) {
    out.visited += 1;
    out.values.push(value.map(|v| v.0));
    out.values.push(value.map(|v| v.1));
}
fn upper(request: &Request) -> Bound<&u64> {
    request
        .keys
        .first()
        .map_or(Bound::Unbounded, Bound::Excluded)
}
fn entries_into(
    out: &mut Output,
    iter: impl Iterator<Item = Result<(u64, u64)>>,
    limit: usize,
) -> Result<()> {
    for item in iter.take(limit) {
        entry(out, item?);
    }
    Ok(())
}
fn scalars_into(
    out: &mut Output,
    iter: impl Iterator<Item = Result<u64>>,
    limit: usize,
) -> Result<()> {
    for item in iter.take(limit) {
        scalar(out, item?);
    }
    Ok(())
}

impl<A: Access> BenchView<'_, A> {
    pub fn api_read(&self, request: &Request) -> Result<Output> {
        let map = self.memory.entries()?;
        let mut out = Output::default();
        let limit = usize::try_from(request.limit).map_err(|_| Error::Capacity)?;
        match request.operation.as_str() {
            "len" => {
                out.values.push(Some(map.len()?));
                out.visited = 1;
            }
            "is_empty" => {
                out.values.push(Some(u64::from(map.is_empty()?)));
                out.visited = 1;
            }
            "storage" => {
                // Placement is checked by the untimed state endpoint for each
                // retained/stable cohort; black_box preserves the measured read.
                std::hint::black_box(map.storage()?);
                out.visited = 1;
            }
            "get" | "contains_key" | "get_key_value" => {
                for key in &request.keys {
                    match request.operation.as_str() {
                        "get" => out.values.push(map.get(key)?),
                        "contains_key" => out.values.push(Some(u64::from(map.contains_key(key)?))),
                        _ => {
                            pair(&mut out, map.get_key_value(key)?);
                            continue;
                        }
                    }
                    out.visited += 1;
                }
            }
            "first" => pair(&mut out, map.first()?),
            "last" => pair(&mut out, map.last()?),
            "iter" | "iter_from" | "iter_rev" | "iter_rev_from" | "range" | "range_rev" => {
                match request.operation.as_str() {
                    "iter" => entries_into(&mut out, map.iter()?, limit)?,
                    "iter_from" => entries_into(
                        &mut out,
                        map.iter_from(Bound::Included(&request.offset))?,
                        limit,
                    )?,
                    "iter_rev" => entries_into(&mut out, map.iter_rev()?, limit)?,
                    "iter_rev_from" => entries_into(
                        &mut out,
                        map.iter_rev_from(Bound::Included(&request.offset))?,
                        limit,
                    )?,
                    "range" => entries_into(
                        &mut out,
                        map.range(Bound::Included(&request.offset), upper(request))?,
                        limit,
                    )?,
                    _ => entries_into(
                        &mut out,
                        map.range_rev(Bound::Included(&request.offset), upper(request))?,
                        limit,
                    )?,
                }
            }
            "keys" | "keys_range" | "keys_rev" | "keys_range_rev" => {
                match request.operation.as_str() {
                    "keys" => scalars_into(&mut out, map.keys()?, limit)?,
                    "keys_range" => scalars_into(
                        &mut out,
                        map.keys_range(Bound::Included(&request.offset), upper(request))?,
                        limit,
                    )?,
                    "keys_rev" => scalars_into(&mut out, map.keys_rev()?, limit)?,
                    _ => scalars_into(
                        &mut out,
                        map.keys_range_rev(Bound::Included(&request.offset), upper(request))?,
                        limit,
                    )?,
                }
            }
            "values" => {
                for value in map.values()?.take(limit) {
                    scalar(&mut out, value?);
                }
            }
            "try_next" => {
                let mut cursor = map.iter_from(Bound::Included(&request.offset))?;
                for _ in 0..limit {
                    let Some(item) = cursor.try_next()? else {
                        break;
                    };
                    entry(&mut out, item);
                }
            }
            "try_next_key" => {
                let mut cursor = map.iter_from(Bound::Included(&request.offset))?;
                for _ in 0..limit {
                    let Some(key) = cursor.try_next_key()? else {
                        break;
                    };
                    scalar(&mut out, key);
                }
            }
            "cursor_keys" => scalars_into(
                &mut out,
                map.iter_from(Bound::Included(&request.offset))?.keys(),
                limit,
            )?,
            "cursor_values" => scalars_into(
                &mut out,
                map.iter_from(Bound::Included(&request.offset))?.values(),
                limit,
            )?,
            "keys_try_next" => {
                let mut cursor =
                    map.keys_range(Bound::Included(&request.offset), Bound::Unbounded)?;
                for _ in 0..limit {
                    let Some(key) = cursor.try_next()? else {
                        break;
                    };
                    scalar(&mut out, key);
                }
            }
            "values_try_next" => {
                let mut cursor = map.iter_from(Bound::Included(&request.offset))?.values();
                for _ in 0..limit {
                    let Some(value) = cursor.try_next()? else {
                        break;
                    };
                    scalar(&mut out, value);
                }
            }
            "reverse_keys_try_next" => {
                let mut cursor =
                    map.keys_range_rev(Bound::Unbounded, Bound::Included(&request.offset))?;
                for _ in 0..limit {
                    let Some(key) = cursor.try_next()? else {
                        break;
                    };
                    scalar(&mut out, key);
                }
            }
            "reverse_values_try_next" => {
                let mut cursor = map
                    .iter_rev_from(Bound::Included(&request.offset))?
                    .values();
                for _ in 0..limit {
                    let Some(value) = cursor.try_next()? else {
                        break;
                    };
                    scalar(&mut out, value);
                }
            }
            "reverse_try_next" => {
                let mut cursor = map.iter_rev_from(Bound::Included(&request.offset))?;
                for _ in 0..limit {
                    let Some(item) = cursor.try_next()? else {
                        break;
                    };
                    entry(&mut out, item);
                }
            }
            "reverse_try_next_key" => {
                let mut cursor = map.iter_rev_from(Bound::Included(&request.offset))?;
                for _ in 0..limit {
                    let Some(key) = cursor.try_next_key()? else {
                        break;
                    };
                    scalar(&mut out, key);
                }
            }
            "reverse_cursor_keys" => scalars_into(
                &mut out,
                map.iter_rev_from(Bound::Included(&request.offset))?.keys(),
                limit,
            )?,
            "reverse_cursor_values" => scalars_into(
                &mut out,
                map.iter_rev_from(Bound::Included(&request.offset))?
                    .values(),
                limit,
            )?,
            "read_page" | "read_page_rev" => {
                let page = if request.operation == "read_page" {
                    map.read_page(Bound::Included(&request.offset), upper(request), limit)?
                } else {
                    map.read_page_rev(Bound::Included(&request.offset), upper(request), limit)?
                };
                for item in page {
                    entry(&mut out, item);
                }
            }
            "read_keys" | "read_keys_rev" => {
                let page = if request.operation == "read_keys" {
                    map.read_keys(Bound::Included(&request.offset), upper(request), limit)?
                } else {
                    map.read_keys_rev(Bound::Included(&request.offset), upper(request), limit)?
                };
                for key in page {
                    scalar(&mut out, key);
                }
            }
            "try_fold" => {
                out = map
                    .iter()?
                    .take(limit)
                    .try_fold(Output::default(), |mut out, item| {
                        entry(&mut out, item?);
                        Ok::<_, Error>(out)
                    })?;
            }
            "collect" => {
                let page = map
                    .iter_from(Bound::Included(&request.offset))?
                    .take(limit)
                    .collect::<Result<Vec<_>>>()?;
                for item in page {
                    entry(&mut out, item);
                }
            }
            "find" => {
                let found = map.find(|key, _| {
                    out.visited += 1;
                    Ok(*key == request.offset)
                })?;
                out.values.push(found.map(|v| v.0));
                out.values.push(found.map(|v| v.1));
            }
            "any" | "all" => {
                let found = if request.operation == "any" {
                    map.any(|key, _| {
                        out.visited += 1;
                        Ok(*key == request.offset)
                    })?
                } else {
                    map.all(|key, _| {
                        out.visited += 1;
                        Ok(*key != request.offset)
                    })?
                };
                out.values.push(Some(u64::from(found)));
            }
            "for_each" => map.for_each(|key, value| {
                entry(&mut out, (key, value));
                Ok(())
            })?,
            "fold" => {
                out = map.fold(Output::default(), |mut out, key, value| {
                    entry(&mut out, (key, value));
                    Ok(out)
                })?;
            }
            "scratch" => {
                if let Some(handle) = self.memory.scratch()? {
                    let map = self.memory.bind(handle);
                    assert_eq!(map.storage()?, self.memory.entries()?.storage()?);
                    out.values.push(Some(map.len()?));
                    for item in map.iter()? {
                        entry(&mut out, item?);
                    }
                } else {
                    out.values.push(None);
                }
            }
            _ => return Err(Error::InvalidInput("unknown Map API read workload")),
        }
        Ok(out)
    }
}

impl<A: MutAccess> BenchView<'_, A> {
    pub fn api_write(&self, request: &Request) -> Result<Output> {
        let map = self.memory.entries()?;
        let mut out = Output::default();
        match request.operation.as_str() {
            "put" | "insert" | "swap" | "replace" | "edit" | "upsert" | "remove" | "take"
            | "take_entry" => {
                for key in &request.keys {
                    let value = ordinal(*key).wrapping_add(request.offset);
                    match request.operation.as_str() {
                        "put" => map.put(*key, value)?,
                        "insert" => out.values.push(Some(u64::from(map.insert(*key, value)?))),
                        "swap" => out.values.push(map.swap(*key, value)?),
                        "replace" => out.values.push(map.replace(*key, value)?),
                        "edit" => out.values.push(map.edit(key, |stored| {
                            let old = *stored;
                            *stored = value;
                            Ok(old)
                        })?),
                        "upsert" => out.values.push(Some(u64::from(map.upsert(*key, |old| {
                            Ok(old
                                .unwrap_or_else(|| ordinal(*key))
                                .wrapping_add(request.offset))
                        })?))),
                        "remove" => out.values.push(Some(u64::from(map.remove(key)?))),
                        "take" => out.values.push(map.take(key)?),
                        "take_entry" => {
                            pair(&mut out, map.take_entry(key)?);
                            continue;
                        }
                        _ => unreachable!(),
                    }
                    out.visited += 1;
                }
            }
            "pop_first" => pair(&mut out, map.pop_first()?),
            "pop_last" => pair(&mut out, map.pop_last()?),
            "extend" | "try_extend" => {
                let entries = request
                    .keys
                    .iter()
                    .map(|key| (*key, ordinal(*key) + request.offset));
                let inserted = if request.operation == "extend" {
                    map.extend(entries)?
                } else {
                    map.try_extend(entries.map(Ok))?
                };
                out.values.push(Some(inserted));
                out.visited = request.keys.len() as u64;
            }
            "clear" => {
                let count =
                    map.clear(usize::try_from(request.limit).map_err(|_| Error::Capacity)?)?;
                out.visited = count as u64;
                out.values.push(Some(count as u64));
            }
            "retain" => {
                let lower = if request.keys.is_empty() {
                    Bound::Unbounded
                } else {
                    Bound::Excluded(&request.keys[0])
                };
                let progress = map.retain(
                    lower,
                    usize::try_from(request.limit).map_err(|_| Error::Capacity)?,
                    |key, _| Ok(key.is_multiple_of(2)),
                )?;
                out.visited = progress.scanned as u64;
                out.values = vec![
                    Some(progress.removed as u64),
                    Some(u64::from(progress.has_more)),
                ];
                out.next = progress.last_key;
            }
            "copied" => self.memory.set_scratch(Some(map.copied()?))?,
            "filter_map" => self.memory.set_scratch(Some(map.filter_map(|key, value| {
                Ok(value.is_multiple_of(2).then_some((key, value + 1)))
            })?))?,
            "from_iter" => {
                let created = self.memory.create(|tx| {
                    cdk_rsx_collections::map::Map::from_iter(
                        tx,
                        (0..request.limit).map(|index| {
                            let key = map_bench_protocol::key_of(index);
                            (key, ordinal(key) + request.offset)
                        }),
                    )
                })?;
                self.memory.set_scratch(Some(created))?;
                out.visited = request.limit;
            }
            "scratch_new" => {
                let created = self.memory.create(cdk_rsx_collections::map::Map::new)?;
                self.memory.set_scratch(Some(created))?;
            }
            "copy_into" | "filter_map_into" => {
                let target = self
                    .memory
                    .bind(self.memory.scratch()?.ok_or(Error::NotFound)?);
                let lower = request
                    .keys
                    .first()
                    .map_or(Bound::Unbounded, Bound::Excluded);
                let limit = usize::try_from(request.limit).map_err(|_| Error::Capacity)?;
                let progress = if request.operation == "copy_into" {
                    map.copy_into(&target, lower, limit)?
                } else {
                    map.filter_map_into(&target, lower, limit, |key, value| {
                        Ok(value.is_multiple_of(2).then_some((key, value + 1)))
                    })?
                };
                out.visited = progress.scanned as u64;
                out.values = vec![
                    Some(progress.written as u64),
                    Some(u64::from(progress.has_more)),
                ];
                out.next = progress.last_key;
            }
            _ => return Err(Error::InvalidInput("unknown Map API write workload")),
        }
        Ok(out)
    }
}
