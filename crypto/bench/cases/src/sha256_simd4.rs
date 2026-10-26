//! Standard SHA-256 cohorts: all setup is outside timing; every full digest is
//! retained and checked. SIMD groups contain four actual independent messages.
use cdk_rsx_crypto_bench_api::{Case, Operation, Params};
use cdk_rsx_crypto_hash::{self as h, sha256_simd4 as s};
use std::hint::black_box;

#[derive(Clone, Copy)]
enum Backend {
    Scalar,
    Four,
    Sms4,
    CompressSms4,
    Stream,
    Sms4Stream,
    CompressScalar,
    CompressFour,
}
#[derive(Clone, Copy)]
enum Shape {
    Message,
    Empty,
    Fork,
    Labeled,
    Leaf32,
}

struct Fixture {
    backend: Backend,
    shape: Shape,
    inputs: Vec<Vec<u8>>,
    outputs: Vec<[u8; 32]>,
    expected: Vec<[u8; 32]>,
    ran: bool,
}

fn fill(mut seed: u64, length: usize) -> Vec<u8> {
    (0..length)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        })
        .collect()
}

fn certification(domain: &[u8], rest: &[u8]) -> Vec<u8> {
    let mut input = Vec::with_capacity(1 + domain.len() + rest.len());
    input.push(domain.len() as u8);
    input.extend_from_slice(domain);
    input.extend_from_slice(rest);
    input
}

fn encode_state(state: [u32; 8]) -> [u8; 32] {
    let mut output = [0; 32];
    for (word, bytes) in state.iter().zip(output.chunks_exact_mut(4)) {
        bytes.copy_from_slice(&word.to_be_bytes());
    }
    output
}

fn compress_scalar(input: &[u8], reference: bool) -> [u8; 32] {
    let mut state = h::INITIAL256;
    for block in input.chunks_exact(64) {
        if reference {
            h::baseline::compress256(&mut state, block.try_into().unwrap());
        } else {
            h::compress256(&mut state, block.try_into().unwrap());
        }
    }
    encode_state(state)
}

// Match ic-certification domain_sep: one length byte, domain, then each child.
fn parts(input: &[u8], shape: Shape, mut update: impl FnMut(&[u8])) {
    if matches!(shape, Shape::Message) {
        for part in input.chunks(256) {
            update(part);
        }
        return;
    }
    let prefix = 1 + input[0] as usize;
    update(&input[..1]);
    update(&input[1..prefix]);
    match shape {
        Shape::Fork => {
            update(&input[prefix..prefix + 32]);
            update(&input[prefix + 32..]);
        }
        Shape::Labeled => {
            update(&input[prefix..prefix + 7]);
            update(&input[prefix + 7..]);
        }
        Shape::Leaf32 => update(&input[prefix..]),
        Shape::Empty => (),
        Shape::Message => unreachable!(),
    }
}

// Uncached, setup-only actual-target API qualification; no timed digest cache.
// Max-length/u64 overflow requires synthetic native state and stays native-only.
fn qualify_apis() -> Result<(), String> {
    for lengths in [[0, 55, 64, 81], [63, 65, 128, 257], [512, 513, 777, 1024]] {
        let inputs: [Vec<u8>; 4] = core::array::from_fn(|i| fill(0x71ab + i as u64, lengths[i]));
        let expected = inputs.each_ref().map(|v| h::baseline::sha256(v));
        let mut outputs = [[0; 32]; 4];
        s::sha2564(inputs.each_ref().map(Vec::as_slice), &mut outputs)
            .map_err(|_| "sha2564 setup failure")?;
        if outputs != expected {
            return Err("sha2564 full-output setup gate".into());
        }
        let mut hash = s::Sha256x4::new();
        hash.update([&[]; 4]).map_err(|_| "empty update")?;
        let mut offsets = [0usize; 4];
        while offsets != lengths {
            let ends = core::array::from_fn(|i| (offsets[i] + [1, 17, 64, 257][i]).min(lengths[i]));
            hash.update(core::array::from_fn(|i| &inputs[i][offsets[i]..ends[i]]))
                .map_err(|_| "ragged update")?;
            offsets = ends;
        }
        hash.digest(&mut outputs);
        if outputs != expected {
            return Err("ragged snapshot setup gate".into());
        }
        hash.clone().finalize(&mut outputs);
        if outputs != expected {
            return Err("ragged clone setup gate".into());
        }
        hash.reset();
        hash.finalize(&mut outputs);
        if outputs != [h::baseline::sha256(&[]); 4] {
            return Err("reset setup gate".into());
        }
        for input in &inputs {
            let mut sms = h::sha256_sms4::Sha256Sms4::new();
            for part in input.chunks(17) {
                sms.update(part).map_err(|_| "SMS4 update")?;
            }
            if sms.digest() != h::baseline::sha256(input) {
                return Err("SMS4 snapshot setup gate".into());
            }
            sms.update(&[]).map_err(|_| "SMS4 empty update")?;
            if sms.clone().finalize() != h::baseline::sha256(input) {
                return Err("SMS4 clone setup gate".into());
            }
            sms.reset();
            if sms.finalize() != h::baseline::sha256(&[]) {
                return Err("SMS4 reset setup gate".into());
            }
        }
    }
    let compression: fn(&mut [[u32; 8]; 4], [&[u8]; 4]) -> Result<(), s::CompressionError> =
        black_box(s::compress256_4_blocks);
    let block = black_box([0x39u8; 128]);
    let mut state = [[0x89abcdefu32; 8]; 4];
    let saved = state;
    if compression(
        black_box(&mut state),
        [&block[..64], &block, &block[..64], &block[..64]],
    ) != Err(s::CompressionError::UnequalLengths)
        || state != saved
    {
        return Err("raw unequal atomicity".into());
    }
    if compression(black_box(&mut state), black_box([&block[..63]; 4]))
        != Err(s::CompressionError::IncompleteBlock)
        || state != saved
    {
        return Err("raw incomplete atomicity".into());
    }
    if compression(black_box(&mut state), black_box([&[]; 4])).is_err() || state != saved {
        return Err("raw empty state".into());
    }
    Ok(())
}

fn prepare(params: &Params, backend: Backend, shape: Shape) -> Result<Box<dyn Operation>, String> {
    qualify_apis()?;
    if params.batch == 0
        || params.batch > 500
        || params.message_len > 1024 * 1024
        || params
            .message_len
            .checked_mul(params.batch)
            .is_none_or(|n| n > 8 * 1024 * 1024)
    {
        return Err("SHA-256 cohort fixture exceeds bounded batch/input limits".into());
    }
    let compression = matches!(
        backend,
        Backend::CompressScalar | Backend::CompressFour | Backend::CompressSms4
    );
    if compression && (params.message_len == 0 || params.message_len % 64 != 0) {
        return Err("raw SHA-256 compression needs a positive multiple of 64 bytes".into());
    }
    let mut inputs = Vec::with_capacity(params.batch);
    let mut expected = Vec::with_capacity(params.batch);
    for index in 0..params.batch {
        let seed = params
            .seed
            .wrapping_add(if params.distinct { index as u64 } else { 0 });
        let input = match shape {
            Shape::Message => fill(seed, params.message_len),
            Shape::Empty => certification(b"ic-hashtree-empty", &[]),
            Shape::Fork => certification(b"ic-hashtree-fork", &fill(seed, 64)),
            Shape::Labeled => {
                let mut rest = b"rechain".to_vec();
                rest.extend_from_slice(&fill(seed, 32));
                certification(b"ic-hashtree-labeled", &rest)
            }
            Shape::Leaf32 => certification(b"ic-hashtree-leaf", &fill(seed, 32)),
        };
        expected.push(if compression {
            compress_scalar(&input, true)
        } else {
            h::baseline::sha256(&input)
        });
        inputs.push(input);
    }
    Ok(Box::new(Fixture {
        backend,
        shape,
        inputs,
        expected,
        outputs: vec![[0; 32]; params.batch],
        ran: false,
    }))
}

impl Fixture {
    fn scalar(&mut self, index: usize) {
        let input = black_box(self.inputs[index].as_slice());
        self.outputs[index] = match self.backend {
            Backend::Scalar | Backend::Four => h::sha256(input),
            Backend::Stream => {
                let mut hash = h::Sha256::new();
                parts(input, self.shape, |part| {
                    hash.update(black_box(part)).unwrap()
                });
                hash.finalize()
            }
            Backend::Sms4Stream => {
                let mut hash = h::sha256_sms4::Sha256Sms4::new();
                parts(input, self.shape, |part| {
                    hash.update(black_box(part)).unwrap()
                });
                hash.finalize()
            }
            Backend::Sms4 => h::sha256_sms4::sha256_sms4(input),
            Backend::CompressScalar | Backend::CompressFour => compress_scalar(input, false),
            Backend::CompressSms4 => {
                let mut state = h::INITIAL256;
                let mut blocks = input.chunks_exact(256);
                for four in blocks.by_ref() {
                    h::sha256_sms4::compress256_sms4(&mut state, four.try_into().unwrap());
                }
                for block in blocks.remainder().chunks_exact(64) {
                    h::compress256(&mut state, block.try_into().unwrap());
                }
                let output = encode_state(state);
                output
            }
        };
        black_box(&self.outputs[index]);
    }
}

impl Operation for Fixture {
    fn operations_per_run(&self) -> usize {
        self.inputs.len()
    }

    fn run(&mut self, _iteration: u64) -> u64 {
        let mut index = 0;
        if matches!(self.backend, Backend::Four | Backend::CompressFour) {
            while index + 4 <= self.inputs.len() {
                let inputs = black_box(core::array::from_fn(|lane| {
                    self.inputs[index + lane].as_slice()
                }));
                let outputs: &mut [[u8; 32]; 4] =
                    (&mut self.outputs[index..index + 4]).try_into().unwrap();
                match self.backend {
                    Backend::Four => s::sha2564(inputs, black_box(outputs)).unwrap(),
                    Backend::CompressFour => {
                        let mut states = [h::INITIAL256; 4];
                        s::compress256_4_blocks(black_box(&mut states), inputs).unwrap();
                        for (output, state) in outputs.iter_mut().zip(states) {
                            *output = encode_state(state);
                        }
                        black_box(outputs);
                    }
                    _ => unreachable!(),
                }
                index += 4;
            }
        }
        while index < self.inputs.len() {
            self.scalar(index);
            index += 1;
        }
        let mut checksum = 0u64;
        for output in &self.outputs {
            let observed = black_box(output);
            checksum =
                checksum.rotate_left(7) ^ u64::from_le_bytes(observed[..8].try_into().unwrap());
        }
        self.ran = true;
        checksum
    }

    fn check(&mut self) -> Result<(), String> {
        if !self.ran {
            return Err("SHA-256 cohort has not run".into());
        }
        for (index, (actual, expected)) in self.outputs.iter().zip(&self.expected).enumerate() {
            if actual != expected {
                return Err(format!("SHA-256 output mismatch at item {index}"));
            }
        }
        Ok(())
    }
}

macro_rules! definitions {
    ($(($function:ident, $backend:ident, $shape:ident, $id:literal, $description:literal)),* $(,)?) => {
        $(fn $function(p: &Params) -> Result<Box<dyn Operation>, String> { prepare(p, Backend::$backend, Shape::$shape) })*
        pub fn cases() -> Vec<Case> { vec![$(Case { id: $id, description: $description, prepare: $function }),*] }
    }
}

definitions!(
    (
        stream,
        Stream,
        Message,
        "sha256-stream-cohort",
        "Scalar streaming SHA-256, 256-byte updates; every digest checked"
    ),
    (
        sms_stream,
        Sms4Stream,
        Message,
        "sha256-sms4-stream-cohort",
        "SMS4 streaming SHA-256, 256-byte updates; every digest checked"
    ),
    (
        empty_stream,
        Stream,
        Empty,
        "sha256-cert-empty-stream-cohort",
        "Actual certificate empty: length/domain update split"
    ),
    (
        fork_stream,
        Stream,
        Fork,
        "sha256-cert-fork-stream-cohort",
        "Actual certificate fork: length/domain/left/right update split"
    ),
    (
        labeled_stream,
        Stream,
        Labeled,
        "sha256-cert-labeled-stream-cohort",
        "Actual certificate labeled: length/domain/label/digest update split"
    ),
    (
        leaf_stream,
        Stream,
        Leaf32,
        "sha256-cert-leaf32-stream-cohort",
        "Actual certificate leaf: length/domain/data update split"
    ),
    (
        empty_sms_stream,
        Sms4Stream,
        Empty,
        "sha256-cert-empty-sms4-stream-cohort",
        "SMS4 certificate empty with exact streaming splits"
    ),
    (
        fork_sms_stream,
        Sms4Stream,
        Fork,
        "sha256-cert-fork-sms4-stream-cohort",
        "SMS4 certificate fork with exact streaming splits"
    ),
    (
        labeled_sms_stream,
        Sms4Stream,
        Labeled,
        "sha256-cert-labeled-sms4-stream-cohort",
        "SMS4 certificate labeled with exact streaming splits"
    ),
    (
        leaf_sms_stream,
        Sms4Stream,
        Leaf32,
        "sha256-cert-leaf32-sms4-stream-cohort",
        "SMS4 certificate leaf with exact streaming splits"
    ),
    (
        sms4,
        Sms4,
        Message,
        "sha256-sms4-cohort",
        "Complete SHA-256 same-message four-block schedule; exact cohort with every digest checked"
    ),
    (
        compress_sms4,
        CompressSms4,
        Message,
        "sha256-compress-sms4-cohort",
        "Raw SHA-256 same-message four-block schedule; exact cohort, no padding"
    ),
    (
        empty_sms4,
        Sms4,
        Empty,
        "sha256-cert-empty-sms4-cohort",
        "Actual 18-byte certificate empty input; SMS4/direct-word padding"
    ),
    (
        fork_sms4,
        Sms4,
        Fork,
        "sha256-cert-fork-sms4-cohort",
        "Actual 81-byte certificate fork input; SMS4/direct-word padding"
    ),
    (
        labeled_sms4,
        Sms4,
        Labeled,
        "sha256-cert-labeled-sms4-cohort",
        "Actual 59-byte certificate labeled input; SMS4/direct-word padding"
    ),
    (
        leaf_sms4,
        Sms4,
        Leaf32,
        "sha256-cert-leaf32-sms4-cohort",
        "Actual 49-byte certificate leaf input; SMS4/direct-word padding"
    ),
    (
        scalar,
        Scalar,
        Message,
        "sha256-scalar-cohort",
        "Complete standard SHA-256: exact scalar cohort, every digest checked"
    ),
    (
        four,
        Four,
        Message,
        "sha256-simd4",
        "Complete standard SHA-256: four independent fixed SIMD128 lanes, scalar cohort tail, every digest checked"
    ),
    (
        compress,
        CompressScalar,
        Message,
        "sha256-compress-scalar-cohort",
        "Raw SHA-256 compression: exact scalar cohort, no padding"
    ),
    (
        compress4,
        CompressFour,
        Message,
        "sha256-compress-simd4",
        "Raw SHA-256 compression: four independent fixed SIMD128 lanes, scalar cohort tail, no padding"
    ),
    (
        empty,
        Scalar,
        Empty,
        "sha256-cert-empty-scalar-cohort",
        "Actual 18-byte ic-hashtree-empty domain input; fixed identical messages; nominal size ignored"
    ),
    (
        empty4,
        Four,
        Empty,
        "sha256-cert-empty-simd4",
        "Actual 18-byte ic-hashtree-empty domain input in four lanes; fixed identical messages; nominal size ignored"
    ),
    (
        fork,
        Scalar,
        Fork,
        "sha256-cert-fork-scalar-cohort",
        "Actual 81-byte domain + two child digests; independent fork inputs, nominal size ignored"
    ),
    (
        fork4,
        Four,
        Fork,
        "sha256-cert-fork-simd4",
        "Actual 81-byte domain + two child digests in four lanes; independent fork inputs, nominal size ignored"
    ),
    (
        labeled,
        Scalar,
        Labeled,
        "sha256-cert-labeled-scalar-cohort",
        "Actual 59-byte domain + rechain label + child digest; nominal size ignored"
    ),
    (
        labeled4,
        Four,
        Labeled,
        "sha256-cert-labeled-simd4",
        "Actual 59-byte domain + rechain label + child digest in four lanes; nominal size ignored"
    ),
    (
        leaf,
        Scalar,
        Leaf32,
        "sha256-cert-leaf32-scalar-cohort",
        "Actual 49-byte domain + 32-byte leaf data; nominal size ignored"
    ),
    (
        leaf4,
        Four,
        Leaf32,
        "sha256-cert-leaf32-simd4",
        "Actual 49-byte domain + 32-byte leaf data in four lanes; nominal size ignored"
    ),
);
