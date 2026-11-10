//! One transient fixture, bounded admission, reusable initialized output slots.
pub mod memory;
use crate::api;
use cdk_rsx::wire::bytes::ByteBuf;
use cdk_rsx_compression_lz4::block;
use cdk_rsx_store::{Access, Result, Scope};
use flate2::{
    Compression,
    write::{GzDecoder, GzEncoder},
};
use memory::current as Mem;
use std::{cell::RefCell, hint::black_box, io::Write};

const MAX: usize = 2_000_000;
const MAX_BYTES: usize = 64 * 1024 * 1024;
const GUARD: usize = 32;
const CANARY: u8 = 0xa5;

fn compressing(direction: u8) -> bool {
    direction % 2 == 0
}
fn maximum_encoded_size(length: usize) -> usize {
    // Match destination capacity across codecs, including gzip framing.
    length * 110 / 100 + 64
}
fn encode(input: &[u8], output: &mut [u8], direction: u8) -> Option<usize> {
    match direction / 2 {
        0 => block::compress_into(input, output).ok(),
        codec => {
            let capacity = output.len();
            // Codec construction, its internal allocation, finish and drop all
            // belong to the measured operation. Only the destination is staged.
            let mut encoder =
                GzEncoder::new(output, Compression::new(if codec == 1 { 1 } else { 6 }));
            encoder.write_all(input).ok()?;
            let remaining = encoder.finish().ok()?;
            Some(capacity - remaining.len())
        }
    }
}
fn decode(input: &[u8], output: &mut [u8], direction: u8) -> Option<usize> {
    if direction < 2 {
        block::decompress_into(input, output).ok()
    } else {
        let capacity = output.len();
        let mut decoder = GzDecoder::new(output);
        // write_all rejects a suffix after this single gzip member; finish
        // requires stream completion and checks both CRC and uncompressed size.
        decoder.write_all(input).ok()?;
        let remaining = decoder.finish().ok()?;
        remaining.is_empty().then_some(capacity)
    }
}

struct Fixture {
    id: u64,
    raw: Vec<u8>,
    raw_len: usize,
    encoded: Option<Vec<u8>>,
    input_offset: usize,
    output_offset: usize,
    output_len: usize,
    outputs: Vec<Vec<u8>>,
    scratch: Vec<u8>,
    batch: u16,
    direction: u8,
    single: bool,
    last_written: usize,
}
#[derive(Default)]
pub(crate) struct Driver {
    fixture: Option<Fixture>,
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
fn padded(input: &[u8], offset: usize) -> Vec<u8> {
    let mut result = vec![CANARY; offset + input.len()];
    result[offset..].copy_from_slice(input);
    result
}
fn guards(output: &[u8], offset: usize, length: usize) -> bool {
    output[..offset]
        .iter()
        .chain(&output[offset + length..])
        .all(|&b| b == CANARY)
}
fn setup_error(error: &str) -> api::Setup {
    api::Setup {
        ok: false,
        error: error.into(),
        fixture_id: 0,
        batch: 0,
        output_slots: 0,
        output_bytes: 0,
        scratch_bytes: 0,
    }
}
fn report_error(error: &str) -> api::Report {
    api::Report {
        ok: false,
        error: error.into(),
        control: false,
        logical_operations: 0,
        verified_outputs: 0,
        full_cohort_checked: false,
        logical_input_bytes: 0,
        written: vec![],
        body_instructions: 0,
        prelude_instructions: 0,
        check_instructions: 0,
    }
}

impl<A: Access> View<'_, A> {
    pub(crate) fn sample(&self, fixture_id: u64) -> Result<ByteBuf> {
        let driver = self.service.driver.borrow();
        let fixture = driver.fixture.as_ref().expect("stage a fixture");
        assert_eq!(fixture.id, fixture_id, "stale fixture");
        let start = fixture.output_offset;
        Ok(fixture.outputs[0][start..start + fixture.last_written]
            .to_vec()
            .into())
    }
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
        let f = driver.fixture.as_ref();
        Ok(api::Footprint {
            heap_capacity_bytes,
            runtime_pages,
            store_pages,
            control_pages,
            active_fixture: f.is_some(),
            logical_input_bytes: f.map_or(0, |f| f.raw_len as u64 * u64::from(f.batch)),
            output_slots: f.map_or(0, |f| f.outputs.len() as u16),
            output_bytes: f.map_or(0, |f| f.outputs.iter().map(|v| v.len() as u64).sum()),
            scratch_bytes: f.map_or(0, |f| f.scratch.len() as u64),
        })
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn clear(&self) -> Result<()> {
        self.service.driver.borrow_mut().fixture = None;
        Ok(())
    }
    pub(crate) fn setup(
        &self,
        raw: Vec<u8>,
        batch: u16,
        direction: u8,
        input_offset: u8,
        output_offset: u8,
        single: bool,
    ) -> Result<api::Setup> {
        let mut driver = self.service.driver.borrow_mut();
        if driver.fixture.is_some() {
            return Ok(setup_error("clear the active fixture first"));
        }
        if raw.len() > MAX
            || !(1..=500).contains(&batch)
            || direction > 5
            || input_offset > 15
            || output_offset > 15
        {
            return Ok(setup_error(
                "input, batch, direction or alignment exceeds bounds",
            ));
        }
        if raw
            .len()
            .checked_mul(usize::from(batch))
            .is_none_or(|n| n > MAX_BYTES)
        {
            return Ok(setup_error("aggregate logical input exceeds64MiB"));
        }
        let output_len = if compressing(direction) {
            maximum_encoded_size(raw.len())
        } else {
            raw.len()
        };
        let output_offset = GUARD + usize::from(output_offset);
        let slot_bytes = output_len + output_offset + GUARD;
        let slots = if single { 1 } else { usize::from(batch) };
        if slot_bytes.checked_mul(slots).is_none_or(|n| n > MAX_BYTES) {
            return Ok(setup_error("initialized output cohort exceeds64MiB"));
        }
        driver.next_id = driver
            .next_id
            .checked_add(1)
            .expect("fixture IDs exhausted");
        let id = driver.next_id;
        let result = api::Setup {
            ok: true,
            error: String::new(),
            fixture_id: id,
            batch,
            output_slots: slots as u16,
            output_bytes: (slot_bytes * slots) as u64,
            scratch_bytes: raw.len() as u64,
        };
        driver.fixture = Some(Fixture {
            id,
            raw: padded(&raw, usize::from(input_offset)),
            raw_len: raw.len(),
            encoded: None,
            input_offset: usize::from(input_offset),
            output_offset,
            output_len,
            outputs: (0..slots).map(|_| vec![CANARY; slot_bytes]).collect(),
            scratch: vec![0; raw.len()],
            batch,
            direction,
            single,
            last_written: 0,
        });
        Ok(result)
    }
    pub(crate) fn reference(&self, fixture_id: u64, encoded: Vec<u8>) -> Result<bool> {
        let mut driver = self.service.driver.borrow_mut();
        let Some(f) = driver.fixture.as_mut() else {
            return Ok(false);
        };
        if f.id != fixture_id
            || f.encoded.is_some()
            || encoded.len() > maximum_encoded_size(f.raw_len)
        {
            return Ok(false);
        }
        f.encoded = Some(padded(&encoded, f.input_offset));
        Ok(true)
    }
    pub(crate) fn run(&self, fixture_id: u64, control: bool, entered: u64) -> Result<api::Report> {
        let mut driver = self.service.driver.borrow_mut();
        let Some(f) = driver.fixture.as_mut() else {
            return Ok(report_error("no fixture"));
        };
        if f.id != fixture_id {
            return Ok(report_error("stale fixture"));
        }
        if !compressing(f.direction) && f.encoded.is_none() {
            return Ok(report_error("stage independent encoded input first"));
        }
        let raw = &f.raw[f.input_offset..];
        let input = if compressing(f.direction) {
            raw
        } else {
            &f.encoded.as_ref().unwrap()[f.input_offset..]
        };
        // All report allocation/zeroing, fixture borrowing and output preparation
        // precedes Counter0. Setup allocated/initialized the reusable cohort.
        let mut written = vec![0u32; usize::from(f.batch)];
        let started = instructions();
        kernel(
            input,
            &mut f.outputs,
            f.output_offset,
            f.output_len,
            f.direction,
            control,
            &mut written,
        );
        let ended = instructions();
        let mut ok = true;
        let mut verified = 0;
        if !control {
            for (index, &length) in written.iter().enumerate() {
                if f.single && index + 1 != written.len() {
                    continue;
                }
                let output = &f.outputs[index % f.outputs.len()];
                let length = length as usize;
                if length > f.output_len || !guards(output, f.output_offset, f.output_len) {
                    ok = false;
                    continue;
                }
                let bytes = &output[f.output_offset..f.output_offset + length];
                ok &= if compressing(f.direction) {
                    decode(bytes, &mut f.scratch, f.direction) == Some(f.raw_len)
                        && f.scratch == raw
                        && (f.single
                            || (written[0] == length as u32
                                && bytes
                                    == &f.outputs[0][f.output_offset..f.output_offset + length]))
                } else {
                    bytes == raw
                };
                verified += 1;
            }
            let sample_index = if f.single { written.len() - 1 } else { 0 };
            f.last_written = written[sample_index].min(f.output_len as u32) as usize;
        }
        let checked = instructions();
        Ok(api::Report {
            ok,
            error: if ok {
                String::new()
            } else {
                "output/guard verification failed".into()
            },
            control,
            logical_operations: f.batch,
            verified_outputs: verified,
            full_cohort_checked: !f.single && !control,
            logical_input_bytes: f.raw_len as u64 * u64::from(f.batch),
            written,
            body_instructions: ended - started,
            prelude_instructions: started - entered,
            check_instructions: checked - ended,
        })
    }
}

#[inline(never)]
fn kernel(
    input: &[u8],
    outputs: &mut [Vec<u8>],
    offset: usize,
    capacity: usize,
    direction: u8,
    control: bool,
    written: &mut [u32],
) {
    for (index, length) in written.iter_mut().enumerate() {
        let slot = index % outputs.len();
        let output = &mut outputs[slot][offset..offset + capacity];
        *length = if control {
            black_box(black_box(index) as u32)
        } else {
            let result = if compressing(direction) {
                encode(black_box(input), black_box(&mut *output), direction)
            } else {
                decode(black_box(input), black_box(&mut *output), direction)
            };
            black_box(&*output);
            black_box(result.map_or(u32::MAX, |n| n as u32))
        };
    }
}

pub(crate) fn probe(cases: Vec<api::Probe>) -> Vec<api::ProbeResult> {
    assert!(cases.len() <= 500, "at most500 probes per call");
    let budget: usize = cases
        .iter()
        .map(|c| {
            c.capacity as usize
                + if c.compress {
                    block::get_maximum_output_size(c.raw.len())
                } else {
                    0
                }
        })
        .sum();
    assert!(budget <= 2_000_000, "bounded probe output");
    cases
        .into_iter()
        .map(|case| {
            assert!(
                case.input_offset <= 15
                    && case.output_offset <= 15
                    && case.capacity as usize <= MAX
            );
            let input = padded(&case.encoded, usize::from(case.input_offset));
            let offset = GUARD + usize::from(case.output_offset);
            let mut output = vec![CANARY; offset + case.capacity as usize + GUARD];
            let decoded = block::decompress_into(
                &input[usize::from(case.input_offset)..],
                &mut output[offset..offset + case.capacity as usize],
            )
            .ok();
            let mut guards_ok = guards(&output, offset, case.capacity as usize);
            let decoded_bytes =
                decoded.map_or_else(Vec::new, |n| output[offset..offset + n].to_vec());
            let compressed = if case.compress {
                let raw = padded(&case.raw, usize::from(case.input_offset));
                let maximum = block::get_maximum_output_size(case.raw.len());
                let mut encoded = vec![CANARY; offset + maximum + GUARD];
                let n = block::compress_into(
                    &raw[usize::from(case.input_offset)..],
                    &mut encoded[offset..offset + maximum],
                )
                .expect("bounded encode buffer");
                guards_ok &= guards(&encoded, offset, maximum);
                encoded[offset..offset + n].to_vec()
            } else {
                Vec::new()
            };
            api::ProbeResult {
                compressed: compressed.into(),
                decoded: decoded_bytes.into(),
                decode_ok: decoded.is_some(),
                guards_ok,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{decode, encode, maximum_encoded_size};
    use std::io::Read;

    #[test]
    fn gzip_roundtrips_exact_buffers_at_both_levels() {
        for direction in [2, 4] {
            for length in [0, 1, 32, 2048, 65536] {
                let raw = (0..length).map(|i| (i * 31 % 251) as u8).collect::<Vec<_>>();
                let mut encoded = vec![0; maximum_encoded_size(raw.len())];
                let n = encode(&raw, &mut encoded, direction).unwrap();
                encoded.truncate(n);
                let mut independent = Vec::new();
                flate2::read::GzDecoder::new(encoded.as_slice())
                    .read_to_end(&mut independent)
                    .unwrap();
                assert_eq!(independent, raw);
                let mut decoded = vec![0; raw.len()];
                assert_eq!(decode(&encoded, &mut decoded, direction + 1), Some(length));
                assert_eq!(decoded, raw);
            }
        }
    }

    #[test]
    fn gzip_requires_complete_single_member_and_exact_output() {
        let raw = b"complete gzip member".repeat(8);
        let mut encoded = vec![0; maximum_encoded_size(raw.len())];
        let n = encode(&raw, &mut encoded, 2).unwrap();
        encoded.truncate(n);
        for missing in 1..=8 {
            assert!(decode(&encoded[..n - missing], &mut vec![0; raw.len()], 3).is_none());
        }
        let mut suffix = encoded.clone();
        suffix.push(0);
        assert!(decode(&suffix, &mut vec![0; raw.len()], 3).is_none());
        let mut corrupt = encoded.clone();
        corrupt[n - 8] ^= 1;
        assert!(decode(&corrupt, &mut vec![0; raw.len()], 3).is_none());
        let mut wrong_size = encoded;
        wrong_size[n - 4] ^= 1;
        assert!(decode(&wrong_size, &mut vec![0; raw.len()], 3).is_none());
        for length in [raw.len() - 1, raw.len() + 1] {
            assert!(decode(&suffix[..n], &mut vec![0; length], 3).is_none());
        }
    }
}
