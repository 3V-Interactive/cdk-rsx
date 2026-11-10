//! Fixture admission and narrow instruction intervals, with one borrow per call.
pub mod memory;
use crate::api;
use cdk_rsx_crypto_bench_api::{Operation, Params, Pattern};
use cdk_rsx_crypto_secp256k1::{self as secp, LowSPolicy, NativePreparedEcdsaPublicKey};
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
use std::{cell::RefCell, hint::black_box};

#[cfg(test)]
mod registry_tests;

const MAX_MESSAGE: usize = 1024 * 1024;
const MAX_INPUT: usize = 64 * 1024 * 1024;
const MAX_BATCH: usize = 500;

struct Fixture {
    id: u64,
    params: Params,
    operation: Box<dyn Operation>,
    next_iteration: u64,
}
struct LiveKey {
    id: u64,
    keys: Vec<NativePreparedEcdsaPublicKey>,
}
#[derive(Default)]
pub(crate) struct Driver {
    fixture: Option<Fixture>,
    live_key: Option<Box<LiveKey>>,
    next_id: u64,
}

#[cdk_rsx::service(memory=Mem,view=View)]
pub(crate) struct Bench {
    driver: RefCell<Driver>,
}

pub(crate) fn instructions() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
fn error_text(error: String) -> String {
    error.chars().take(2048).collect()
}
fn invocation_count(logical: usize, group: usize) -> Option<usize> {
    if group == 0 || group > logical || logical % group != 0 {
        None
    } else {
        Some(logical / group)
    }
}

// Dynamic dispatch, iteration and every result remain observable. Cases also
// black-box their full input internally, because this interface is opaque.
#[inline(never)]
fn kernel(operation: &mut dyn Operation, first: u64, output: &mut [u64]) {
    for (offset, slot) in output.iter_mut().enumerate() {
        *slot = black_box(black_box(&mut *operation).run(black_box(first + offset as u64)));
    }
}
#[inline(never)]
fn loop_control(first: u64, output: &mut [u64]) {
    for (offset, slot) in output.iter_mut().enumerate() {
        *slot = black_box(black_box(first + offset as u64));
    }
}

#[inline(never)]
fn live_verify_kernel(
    key: &NativePreparedEcdsaPublicKey,
    digest: &[u8; 32],
    signature: &[u8],
    hint: Option<&[u8; 32]>,
) -> std::result::Result<bool, secp::Error> {
    match black_box(hint) {
        Some(inverse) => black_box(key).verify_prehash_with_hint(
            black_box(digest),
            black_box(signature),
            black_box(inverse),
            LowSPolicy::RequireLowS,
        ),
        None => black_box(key).verify_prehash(
            black_box(digest),
            black_box(signature),
            LowSPolicy::RequireLowS,
        ),
    }
}

#[inline(never)]
fn live_bulk_kernel(
    keys: &[NativePreparedEcdsaPublicKey],
    items: &[api::LiveItem],
    control: bool,
    verified: &mut [bool],
    errors: &mut [u8],
) {
    for (index, item) in black_box(items).iter().enumerate() {
        if control {
            black_box(item);
            verified[index] = black_box(false);
            errors[index] = black_box(0);
        } else {
            // Every record re-parses its signature/scalars and checks its hint.
            // A false equation or bad hint does not skip any later record.
            match black_box(live_verify_kernel(
                &keys[item.key_index as usize],
                &item.digest,
                &item.signature,
                item.hint.as_ref(),
            )) {
                Ok(answer) => {
                    verified[index] = answer;
                    errors[index] = 0;
                }
                Err(secp::Error::InverseHint) => {
                    verified[index] = false;
                    errors[index] = 1;
                }
                Err(_) => {
                    verified[index] = false;
                    errors[index] = 2;
                }
            }
        }
    }
}

impl<A: Access> View<'_, A> {
    pub(crate) fn footprint(&self) -> Result<api::Footprint> {
        let driver = self.service.driver.borrow();
        #[cfg(target_family = "wasm")]
        let (heap_capacity_bytes, runtime_pages, store_pages, control_pages) = {
            let pages = cdk_rsx_platform::shared_page_stats();
            (
                pages.committed_pages as u64 * 65536,
                pages.runtime_pages as u64,
                pages.store_pages as u64,
                pages.control_pages as u64,
            )
        };
        #[cfg(not(target_family = "wasm"))]
        let (heap_capacity_bytes, runtime_pages, store_pages, control_pages) = (0, 0, 0, 0);
        Ok(api::Footprint {
            heap_capacity_bytes,
            runtime_pages,
            store_pages,
            control_pages,
            active_fixtures: u8::from(driver.fixture.is_some()),
            active_live_keys: driver
                .live_key
                .as_ref()
                .map_or(0, |cache| cache.keys.len() as u16),
            logical_input_bytes: driver
                .fixture
                .as_ref()
                .map_or(0, |f| (f.params.message_len * f.params.batch) as u64),
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn clear(&self) -> Result<()> {
        let mut driver = self.service.driver.borrow_mut();
        driver.fixture = None;
        driver.live_key = None;
        Ok(())
    }
    pub(crate) fn live_prepare_ecdsa(&self, public_key: &[u8]) -> Result<api::LivePrepared> {
        let mut driver = self.service.driver.borrow_mut();
        let mut result = api::LivePrepared {
            ok: false,
            error: String::new(),
            key_id: 0,
            body_instructions: 0,
        };
        if driver.live_key.is_some() {
            result.error = "clear the cached key before preparing another".into();
            return Ok(result);
        }
        if !matches!(public_key.len(), 33 | 65) {
            result.error = "SEC1 key must be33 or65 bytes".into();
            return Ok(result);
        }
        let start = instructions();
        let key = black_box(NativePreparedEcdsaPublicKey::from_sec1(black_box(
            public_key,
        )));
        result.body_instructions = instructions() - start;
        match key {
            Err(error) => result.error = error.to_string(),
            Ok(key) => {
                driver.next_id = driver.next_id.checked_add(1).expect("key IDs exhausted");
                result.key_id = driver.next_id;
                driver.live_key = Some(Box::new(LiveKey {
                    id: result.key_id,
                    keys: vec![key],
                }));
                result.ok = true;
            }
        }
        Ok(result)
    }
    pub(crate) fn live_verify_ecdsa(
        &self,
        id: u64,
        digest: &[u8; 32],
        signature: &[u8],
        hint: Option<&[u8; 32]>,
    ) -> Result<api::LiveVerified> {
        let driver = self.service.driver.borrow();
        let mut report = api::LiveVerified {
            ok: false,
            verified: false,
            error: String::new(),
            body_instructions: 0,
        };
        let Some(cached) = driver.live_key.as_ref().filter(|key| key.id == id) else {
            report.error = "unknown prepared key".into();
            return Ok(report);
        };
        if signature.len() != 64 {
            report.error = "compact signature must be64 bytes".into();
            return Ok(report);
        }
        let start = instructions();
        let result = black_box(live_verify_kernel(&cached.keys[0], digest, signature, hint));
        report.body_instructions = instructions() - start;
        match result {
            Ok(verified) => {
                report.ok = true;
                report.verified = verified;
            }
            Err(error) => report.error = error.to_string(),
        }
        Ok(report)
    }
    pub(crate) fn live_prepare_ecdsa_keys(
        &self,
        public_keys: &[Vec<u8>],
    ) -> Result<api::LivePrepared> {
        let mut driver = self.service.driver.borrow_mut();
        let mut report = api::LivePrepared {
            ok: false,
            error: String::new(),
            key_id: 0,
            body_instructions: 0,
        };
        if driver.live_key.is_some() {
            report.error = "clear the cached key plan before preparing another".into();
            return Ok(report);
        }
        if public_keys.is_empty()
            || public_keys.len() > MAX_BATCH
            || public_keys.iter().any(|key| !matches!(key.len(), 33 | 65))
        {
            report.error = "key plan requires1..500 SEC1 keys of33 or65 bytes".into();
            return Ok(report);
        }
        let start = instructions();
        let prepared: std::result::Result<Vec<_>, _> = public_keys
            .iter()
            .map(|key| NativePreparedEcdsaPublicKey::from_sec1(black_box(key)))
            .collect();
        report.body_instructions = instructions() - start;
        match prepared {
            Err(error) => report.error = error.to_string(),
            Ok(keys) => {
                driver.next_id = driver
                    .next_id
                    .checked_add(1)
                    .expect("key generations exhausted");
                report.key_id = driver.next_id;
                driver.live_key = Some(Box::new(LiveKey {
                    id: report.key_id,
                    keys,
                }));
                report.ok = true;
            }
        }
        Ok(report)
    }
    pub(crate) fn live_verify_ecdsa_bulk(
        &self,
        generation: u64,
        items: &[api::LiveItem],
        control: bool,
    ) -> Result<api::LiveBulkVerified> {
        let driver = self.service.driver.borrow();
        let mut report = api::LiveBulkVerified {
            ok: false,
            error: String::new(),
            control,
            logical_operations: 0,
            verified: Vec::new(),
            item_errors: Vec::new(),
            body_instructions: 0,
        };
        let Some(cache) = driver
            .live_key
            .as_ref()
            .filter(|cache| cache.id == generation)
        else {
            report.error = "unknown key-plan generation".into();
            return Ok(report);
        };
        if items.is_empty()
            || items.len() > MAX_BATCH
            || items.iter().any(|item| {
                item.key_index as usize >= cache.keys.len() || item.signature.len() != 64
            })
        {
            report.error =
                "batch requires1..500 records, admitted key indices and64-byte signatures".into();
            return Ok(report);
        }
        let mut verified = vec![false; items.len()];
        let mut errors = vec![0; items.len()];
        black_box(verified.as_mut_slice());
        black_box(errors.as_mut_slice());
        let start = instructions();
        live_bulk_kernel(&cache.keys, items, control, &mut verified, &mut errors);
        report.body_instructions = instructions() - start;
        report.logical_operations = items.len() as u16;
        report.verified = verified;
        report.item_errors = errors;
        report.ok = true;
        Ok(report)
    }
    pub(crate) fn setup(
        &self,
        case_id: &str,
        message_len: u32,
        batch: u16,
        seed: u64,
        pattern: u8,
        distinct: bool,
    ) -> Result<api::Setup> {
        let mut driver = self.service.driver.borrow_mut();
        let reject = |error: &str| api::Setup {
            ok: false,
            error: error.into(),
            fixture_id: 0,
            batch,
            group_len: 0,
            logical_input_bytes: 0,
            prepare_instructions: 0,
        };
        if driver.fixture.is_some() {
            return Ok(reject("clear the existing fixture before setup"));
        }
        let length = message_len as usize;
        let count = batch as usize;
        if length > MAX_MESSAGE
            || count == 0
            || count > MAX_BATCH
            || length.checked_mul(count).is_none_or(|n| n > MAX_INPUT)
        {
            return Ok(reject(
                "fixture exceeds message, batch or aggregate logical-input bound",
            ));
        }
        let pattern = match pattern {
            0 => Pattern::Valid,
            1 => Pattern::Invalid,
            2 => Pattern::Mixed,
            _ => return Ok(reject("unknown input pattern")),
        };
        let registry = cdk_rsx_crypto_bench_cases::cases();
        let Some(case) = registry.iter().find(|case| case.id == case_id) else {
            return Ok(reject("unknown case"));
        };
        let params = Params {
            message_len: length,
            batch: count,
            seed,
            pattern,
            distinct,
        };
        let start = instructions();
        let operation = (case.prepare)(&params);
        let prepare_instructions = instructions() - start;
        let operation = match operation {
            Ok(operation) => operation,
            Err(error) => {
                return Ok(api::Setup {
                    prepare_instructions,
                    error: error_text(error),
                    ..reject("")
                });
            }
        };
        let group_len = operation.operations_per_run();
        if invocation_count(count, group_len).is_none() {
            return Ok(api::Setup {
                prepare_instructions,
                ..reject("case group must be a nonzero divisor of logical batch")
            });
        }
        driver.next_id = driver
            .next_id
            .checked_add(1)
            .expect("fixture IDs exhausted");
        let id = driver.next_id;
        driver.fixture = Some(Fixture {
            id,
            params,
            operation,
            next_iteration: 0,
        });
        Ok(api::Setup {
            ok: true,
            error: String::new(),
            fixture_id: id,
            batch,
            group_len: group_len as u16,
            logical_input_bytes: (length * count) as u64,
            prepare_instructions,
        })
    }
    pub(crate) fn run(&self, id: u64, mode: u8, entered: u64) -> Result<api::Report> {
        let mut driver = self.service.driver.borrow_mut();
        let mut report = api::Report {
            ok: false,
            error: String::new(),
            fixture_id: id,
            batch: 0,
            group_len: 0,
            iterations: 0,
            first_iteration: 0,
            checksum: 0,
            checksums: Vec::new(),
            prelude_instructions: 0,
            warmup_instructions: 0,
            body_instructions: 0,
            check_instructions: 0,
            entry_counter: entered,
            end_counter: entered,
        };
        let Some(fixture) = driver.fixture.as_mut().filter(|f| f.id == id) else {
            report.error = "unknown fixture".into();
            return Ok(report);
        };
        if mode > 2 {
            report.error = "unknown run mode".into();
            return Ok(report);
        }
        let count = fixture.params.batch;
        report.batch = count as u16;
        let group_len = fixture.operation.operations_per_run();
        let Some(iterations) = invocation_count(count, group_len) else {
            report.error = "case group changed or does not divide logical batch".into();
            return Ok(report);
        };
        report.group_len = group_len as u16;
        report.iterations = iterations as u16;
        // Allocation and zeroing deliberately precede the timed kernel. The
        // body still pays the actual writes into these already touched pages.
        let mut outputs = vec![0; iterations];
        black_box(outputs.as_mut_slice());
        if mode == 1 {
            let begin = instructions();
            kernel(
                &mut *fixture.operation,
                fixture.next_iteration,
                &mut outputs,
            );
            fixture.next_iteration = fixture
                .next_iteration
                .checked_add(iterations as u64)
                .expect("iteration exhausted");
            let checked = fixture.operation.check();
            report.warmup_instructions = instructions() - begin;
            if let Err(error) = checked {
                report.error = error_text(error);
                return Ok(report);
            }
        }
        let first = fixture.next_iteration;
        report.first_iteration = first;
        let begin = instructions();
        if mode == 2 {
            loop_control(first, &mut outputs);
        } else {
            kernel(&mut *fixture.operation, first, &mut outputs);
        }
        let ended = instructions();
        report.body_instructions = ended - begin;
        report.prelude_instructions = begin - entered;
        let checked = if mode == 2 {
            Ok(())
        } else {
            fixture.operation.check()
        };
        if mode != 2 {
            fixture.next_iteration = first
                .checked_add(iterations as u64)
                .expect("iteration exhausted");
        }
        report.checksum = outputs.iter().fold(0x6a09e667f3bcc909u64, |sum, value| {
            sum.rotate_left(7) ^ value
        });
        report.checksums = outputs;
        report.end_counter = instructions();
        report.check_instructions = report.end_counter - ended;
        match checked {
            Ok(()) => report.ok = true,
            Err(error) => report.error = error_text(error),
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Recording {
        calls: Vec<u64>,
    }
    impl Operation for Recording {
        fn run(&mut self, iteration: u64) -> u64 {
            self.calls.push(iteration);
            iteration ^ 0x1234
        }
        fn check(&mut self) -> std::result::Result<(), String> {
            Ok(())
        }
    }
    #[test]
    fn grouped_and_scalar_kernels_do_the_requested_logical_work_once() {
        for logical in [1, 8, 32, 128, 500] {
            for group in [1, logical] {
                let mut operation = Recording { calls: Vec::new() };
                let mut outputs = vec![0; invocation_count(logical, group).unwrap()];
                kernel(&mut operation, 37, &mut outputs);
                assert_eq!(operation.calls.len() * group, logical);
                assert_eq!(
                    outputs,
                    operation
                        .calls
                        .iter()
                        .map(|n| n ^ 0x1234)
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    operation.calls,
                    (37..37 + (logical / group) as u64).collect::<Vec<_>>()
                );
            }
        }
        assert_eq!(invocation_count(8, 0), None);
        assert_eq!(invocation_count(8, 3), None);
        assert_eq!(invocation_count(8, 9), None);
    }
}
