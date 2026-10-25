//! Timed consumption shared by the three indexed sequence fixtures.
//! Results are checked against independent host-side arithmetic oracles.
use cdk_rsx_collections::binding::SequenceIter;
use cdk_rsx_store::binding::Access;
use cdk_rsx_store::{Error, Result};
use map_bench_protocol::api::{Output, Request};

pub fn read<A: Access, H>(mut iter: SequenceIter<u64, A, H>, r: &Request) -> Result<Output> {
    let mut out = Output::default();
    match r.operation.as_str() {
        "iter_remaining" => out.values.push(Some(iter.remaining())),
        "iter_size_hint" => {
            let (lower, upper) = iter.size_hint();
            out.values = vec![Some(lower as u64), upper.map(|n| n as u64)];
        }
        "iter_read_page" => {
            out.values = iter
                .read_page(r.limit as usize)?
                .into_iter()
                .map(Some)
                .collect();
            out.next = Some(iter.remaining());
        }
        "iter_try_next" => {
            while out.visited < r.limit {
                let Some(value) = iter.try_next()? else { break };
                consume(&mut out, value);
            }
        }
        "iter_find" | "iter_any" | "iter_all" => {
            let target = *r
                .keys
                .first()
                .ok_or(Error::InvalidInput("predicate target"))?;
            let mut found = None;
            for value in iter.take(r.limit as usize) {
                let value = value?;
                consume(&mut out, value);
                if value == target {
                    found = Some(value);
                    break;
                }
            }
            out.values.push(if r.operation == "iter_find" {
                found
            } else {
                Some(u64::from(if r.operation == "iter_all" {
                    found.is_none()
                } else {
                    found.is_some()
                }))
            });
        }
        "iter_fold" => {
            let sum = iter.take(r.limit as usize).try_fold(0u64, |sum, value| {
                let value = value?;
                consume(&mut out, value);
                Ok::<_, Error>(sum.wrapping_add(value))
            })?;
            out.values.push(Some(sum));
        }
        "iter" | "iter_from" => {
            for value in iter.take(r.limit as usize) {
                consume(&mut out, value?);
            }
        }
        _ => {
            return Err(Error::InvalidInput(
                "unsupported sequence iterator operation",
            ));
        }
    }
    Ok(out)
}

fn consume(out: &mut Output, value: u64) {
    out.visited += 1;
    out.checksum = map_bench_protocol::api::checksum_step(out.checksum, value);
}
