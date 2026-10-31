//! Target-neutral synthetic fixtures shared by native reference and actual Wasm.
//! The deterministic seed is benchmark data, never a production random source.
use crate::api;
use cdk_rsx_crypto_garbled_circuit::prg::PrgSession;
use cdk_rsx_crypto_garbled_circuit::{
    self as gc, AliceQueryState, Delta, Equality8Garbling, GateHasher, HalfGateTable, Label, Prg,
    Purpose, Seed, WirePair,
};
use std::hint::black_box;

pub const PRIMITIVES: &[&str] = &[
    "xor",
    "gf-double",
    "aes-setup",
    "aes-block",
    "gate-hash",
    "and-garble",
    "and-evaluate",
    "prg-init",
    "prg-session-init",
    "prg-session-stream",
    "prg-secret32",
];
pub const PRG_SIZES: &[u32] = &[16, 128, 1024, 65536, 1048576];

#[derive(Clone, Copy)]
enum LabelKind {
    Xor,
    Double,
    Aes,
    Hash,
}
struct AndInput {
    left: WirePair,
    right: WirePair,
    delta: Delta,
}
struct AndEvalInput {
    left: Label,
    right: Label,
    table: HalfGateTable,
    expected: Label,
}
struct EqInput {
    seed: Seed,
    alice: u8,
    bob: u8,
}
struct EqEvalInput {
    state: Option<AliceQueryState>,
    garbling: Equality8Garbling,
    labels: [Label; 8],
    expected: bool,
}
// Each case has compact typed vectors. A cheap XOR does not stride across an
// unused PRG, AES schedule or equality secret owner.
enum Work {
    Game(Box<crate::game_prg::Work>),
    Aes32(Box<crate::aes32::Work>),
    Labels {
        kind: LabelKind,
        inputs: Vec<[Label; 2]>,
        expected: Vec<Label>,
        outputs: Vec<Label>,
    },
    AesSetup {
        inputs: Vec<Label>,
        expected: Vec<Label>,
        outputs: Vec<Option<GateHasher>>,
    },
    AndGarble {
        inputs: Vec<AndInput>,
        outputs: Vec<Option<(WirePair, HalfGateTable)>>,
    },
    AndEvaluate {
        inputs: Vec<AndEvalInput>,
        outputs: Vec<Label>,
    },
    Prg {
        generator: Prg,
        output: Vec<u8>,
        expected: Vec<u8>,
    },
    PrgInit {
        seeds: Vec<Seed>,
        expected: Vec<Label>,
        outputs: Vec<Option<Prg>>,
    },
    PrgSessionInit {
        seeds: Vec<Seed>,
        expected: Vec<Label>,
        outputs: Vec<Option<PrgSession>>,
    },
    PrgSessionStream {
        sessions: Vec<PrgSession>,
        expected: Vec<Label>,
        outputs: Vec<Option<Prg>>,
    },
    Secret32 {
        session: PrgSession,
        expected: Vec<[u8; 32]>,
        outputs: Vec<[u8; 32]>,
    },
    Secret32Batch {
        session: PrgSession,
        expected: Vec<[u8; 32]>,
        outputs: Vec<[u8; 32]>,
    },
    EqualityGarble {
        inputs: Vec<EqInput>,
        outputs: Vec<Option<(AliceQueryState, Equality8Garbling)>>,
    },
    EqualityEvaluate {
        inputs: Vec<EqEvalInput>,
        outputs: Vec<Label>,
    },
    SecretBatch(Box<crate::secret_batch::Work>),
}
pub struct Fixture {
    work: Work,
    hasher: GateHasher,
    session: [u8; 32],
    batch: u16,
    used: bool,
}

pub fn instructions() -> u64 {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx::api::performance_counter(0)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        0
    }
}
pub fn failed(control: bool, message: &str) -> api::Report {
    api::Report {
        ok: false,
        error: message.into(),
        control,
        batch: 0,
        checksum: 0,
        checksums: Vec::new(),
        checked_outputs: 0,
        prelude_instructions: 0,
        body_instructions: 0,
        check_instructions: 0,
    }
}

// SplitMix is only a compact reproducible fixture generator. Secret inputs are
// public benchmark material and are recorded by seed in the host plan.
pub fn fixture_bytes<const N: usize>(seed: u64, index: u64) -> [u8; N] {
    let mut result = [0; N];
    let mut x = seed ^ index.wrapping_mul(0xd1342543de82ef95);
    for chunk in result.chunks_mut(8) {
        x = x.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = x;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^= value >> 31;
        chunk.copy_from_slice(&value.to_le_bytes()[..chunk.len()]);
    }
    result
}
pub fn label_checksum(label: &Label) -> u64 {
    u64::from_le_bytes(label[..8].try_into().unwrap())
        ^ u64::from_le_bytes(label[8..].try_into().unwrap()).rotate_left(17)
}
/// Order-sensitive post-timer transcript diagnostic, not a crypto oracle.
pub fn byte_checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |sum, &byte| {
        (sum ^ byte as u64).wrapping_mul(0x100000001b3)
    })
}
fn garbling_checksum(garbling: &Equality8Garbling) -> u64 {
    let mut sum = 0u64;
    for label in &garbling.alice_labels {
        sum = sum.rotate_left(7) ^ label_checksum(label);
    }
    for table in &garbling.tables {
        sum = sum.rotate_left(7) ^ label_checksum(&table.tg);
        sum = sum.rotate_left(7) ^ label_checksum(&table.te);
    }
    sum
}
fn select_labels(state: &AliceQueryState, bob: u8) -> [Label; 8] {
    std::array::from_fn(|bit| state.bob_inputs()[bit].active((bob >> bit) & 1 != 0))
}

fn and_input(seed: u64, index: u64) -> AndInput {
    let mut delta_label = fixture_bytes(seed, index * 4 + 2);
    delta_label[0] |= 1;
    let delta = Delta::from_label(delta_label).expect("set permutation bit");
    let left = WirePair::from_zero(fixture_bytes(seed, index * 4), &delta);
    let right = WirePair::from_zero(fixture_bytes(seed, index * 4 + 1), &delta);
    AndInput { left, right, delta }
}
fn equality_input(seed: u64, index: u64) -> EqInput {
    let alice = (seed as u8).wrapping_add((index as u8).wrapping_mul(17));
    EqInput {
        seed: fixture_bytes(seed ^ 0x53454544, index),
        alice,
        bob: if index % 3 == 0 {
            alice
        } else {
            alice ^ (1 << (index % 8))
        },
    }
}
impl Fixture {
    pub fn new(case_id: &str, batch: u16, prg_bytes: u32, seed: u64) -> Result<Self, String> {
        if batch == 0 || batch > 1000 {
            return Err("batch must be1..1000".into());
        }
        if case_id == "prg-fill"
            || crate::game_prg::profile(case_id).is_some_and(|(_, secret)| !secret)
        {
            if batch != 1 || !PRG_SIZES.contains(&prg_bytes) {
                return Err("PRG requires batch1 and a declared fill size".into());
            }
        } else if prg_bytes != 0 {
            return Err("non-PRG cases require prg_bytes=0".into());
        }
        let hasher = GateHasher::new();
        let session = fixture_bytes(seed ^ 0x47435f42454e4348, 0);
        let count = batch as usize;
        let work = if let Some(work) = crate::game_prg::Work::new(case_id, batch, prg_bytes, seed)?
        {
            Work::Game(Box::new(work))
        } else if let Some(work) = crate::aes32::Work::new(case_id, batch, seed) {
            Work::Aes32(Box::new(work))
        } else if let Some(work) = crate::secret_batch::Work::new(case_id, batch, seed) {
            Work::SecretBatch(Box::new(work))
        } else {
            match case_id {
                "xor" | "gf-double" | "aes-block" | "gate-hash" => {
                    let kind = match case_id {
                        "xor" => LabelKind::Xor,
                        "gf-double" => LabelKind::Double,
                        "aes-block" => LabelKind::Aes,
                        _ => LabelKind::Hash,
                    };
                    let inputs = (0..batch as u64)
                        .map(|i| [fixture_bytes(seed, i * 4), fixture_bytes(seed, i * 4 + 1)])
                        .collect::<Vec<_>>();
                    let expected = inputs
                        .iter()
                        .enumerate()
                        .map(|(i, pair)| match kind {
                            LabelKind::Xor => std::array::from_fn(|j| pair[0][j] ^ pair[1][j]),
                            LabelKind::Double => gc::gf_double(&pair[0]),
                            LabelKind::Aes => hasher.aes128_encrypt(&pair[0]),
                            LabelKind::Hash => hasher.hash(&pair[0], i as u128),
                        })
                        .collect();
                    Work::Labels {
                        kind,
                        inputs,
                        expected,
                        outputs: vec![[0; 16]; count],
                    }
                }
                "aes-setup" => {
                    let inputs = (0..batch as u64)
                        .map(|i| fixture_bytes(seed, i * 4))
                        .collect::<Vec<Label>>();
                    let expected = inputs
                        .iter()
                        .map(|label| hasher.aes128_encrypt(label))
                        .collect();
                    Work::AesSetup {
                        inputs,
                        expected,
                        outputs: (0..batch).map(|_| None).collect(),
                    }
                }
                "and-garble" => Work::AndGarble {
                    inputs: (0..batch as u64).map(|i| and_input(seed, i)).collect(),
                    outputs: (0..batch).map(|_| None).collect(),
                },
                "and-evaluate" => {
                    let inputs = (0..batch as u64)
                        .map(|i| {
                            let input = and_input(seed, i);
                            let (pair, table) =
                                gc::garble_and(&hasher, i, &input.left, &input.right, &input.delta);
                            AndEvalInput {
                                left: input.left.active(i & 1 != 0),
                                right: input.right.active(i & 2 != 0),
                                table,
                                expected: pair.active(i & 3 == 3),
                            }
                        })
                        .collect();
                    Work::AndEvaluate {
                        inputs,
                        outputs: vec![[0; 16]; count],
                    }
                }
                "prg-fill" => {
                    let query_seed = fixture_bytes(seed ^ 0x53454544, 0);
                    let mut expected = vec![0; prg_bytes as usize];
                    Prg::new(query_seed, &session, 0, Purpose::Garbling)
                        .fill(&mut expected)
                        .map_err(|e| format!("{e:?}"))?;
                    Work::Prg {
                        generator: Prg::new(query_seed, &session, 0, Purpose::Garbling),
                        output: vec![0; prg_bytes as usize],
                        expected,
                    }
                }
                "prg-secret32" => {
                    let query_seed = fixture_bytes(seed ^ 0x53454544, 0);
                    let expected = (0..batch as u64)
                        .map(|i| {
                            let mut secret = [0; 32];
                            Prg::new(query_seed, &session, i, Purpose::Garbling)
                                .fill(&mut secret)
                                .expect("secret32 reference");
                            secret
                        })
                        .collect();
                    Work::Secret32 {
                        session: PrgSession::new(query_seed, &session),
                        expected,
                        outputs: vec![[0; 32]; count],
                    }
                }
                "prg-batch-secret32" => {
                    // Exact prg-secret32 seed/session/query/purpose frame.
                    let query_seed = fixture_bytes(seed ^ 0x53454544, 0);
                    let expected = (0..batch as u64)
                        .map(|i| {
                            let mut secret = [0; 32];
                            Prg::new(query_seed, &session, i, Purpose::Garbling)
                                .fill(&mut secret)
                                .expect("batch secret32 cold reference");
                            secret
                        })
                        .collect();
                    Work::Secret32Batch {
                        session: PrgSession::new(query_seed, &session),
                        expected,
                        outputs: vec![[0; 32]; count],
                    }
                }
                "prg-init" | "prg-session-init" | "prg-session-stream" => {
                    let seeds = (0..batch as u64)
                        .map(|i| fixture_bytes(seed ^ 0x53454544, i))
                        .collect::<Vec<Seed>>();
                    let expected = seeds
                        .iter()
                        .enumerate()
                        .map(|(i, &query_seed)| {
                            let mut label = [0; 16];
                            Prg::new(query_seed, &session, i as u64, Purpose::Garbling)
                                .fill(&mut label)
                                .expect("bounded constructor reference");
                            label
                        })
                        .collect();
                    match case_id {
                        "prg-init" => Work::PrgInit {
                            seeds,
                            expected,
                            outputs: (0..batch).map(|_| None).collect(),
                        },
                        "prg-session-init" => Work::PrgSessionInit {
                            seeds,
                            expected,
                            outputs: (0..batch).map(|_| None).collect(),
                        },
                        _ => Work::PrgSessionStream {
                            sessions: seeds
                                .into_iter()
                                .map(|query_seed| PrgSession::new(query_seed, &session))
                                .collect(),
                            expected,
                            outputs: (0..batch).map(|_| None).collect(),
                        },
                    }
                }
                "eq8-garble-gate-only" => Work::EqualityGarble {
                    inputs: (0..batch as u64).map(|i| equality_input(seed, i)).collect(),
                    outputs: (0..batch).map(|_| None).collect(),
                },
                "eq8-evaluate-gate-only" => {
                    let mut inputs = Vec::with_capacity(count);
                    for i in 0..batch as u64 {
                        let input = equality_input(seed, i);
                        let (state, garbling) =
                            gc::prepare_equality8(input.seed, &session, i, input.alice, &hasher)
                                .map_err(|e| format!("{e:?}"))?;
                        let labels = select_labels(&state, input.bob);
                        inputs.push(EqEvalInput {
                            state: Some(state),
                            garbling,
                            labels,
                            expected: input.alice == input.bob,
                        });
                    }
                    Work::EqualityEvaluate {
                        inputs,
                        outputs: vec![[0; 16]; count],
                    }
                }
                _ => return Err("unknown gate-only benchmark case".into()),
            }
        };
        Ok(Self {
            work,
            hasher,
            session,
            batch,
            used: false,
        })
    }
    /// A fixture runs once. Every measured/control sample has separate setup.
    pub fn run(&mut self, control: bool, entered: u64) -> api::Report {
        if self.used {
            return failed(control, "fixture consumed; stage fresh inputs");
        }
        self.used = true;
        let mut checksums = vec![0; self.batch as usize];
        let mut control_output = if control {
            vec![[0; 16]; self.batch as usize]
        } else {
            Vec::new()
        };
        let start = instructions();
        if black_box(control) {
            for (index, slot) in black_box(&mut control_output).iter_mut().enumerate() {
                *slot = black_box([black_box(index) as u8; 16]);
            }
        } else {
            self.work
                .kernel(black_box(&self.hasher), black_box(&self.session));
        }
        let end = instructions();
        let ok = if control {
            for (slot, label) in checksums.iter_mut().zip(&control_output) {
                *slot = label_checksum(label);
            }
            true
        } else {
            self.work.check(&self.hasher, &mut checksums)
        };
        let checksum = checksums
            .iter()
            .fold(0u64, |sum, &value| sum.rotate_left(11) ^ value);
        let checked = instructions();
        api::Report {
            ok,
            error: if ok {
                String::new()
            } else {
                "post-timer semantic check failed".into()
            },
            control,
            batch: self.batch,
            checksum,
            checksums,
            checked_outputs: if control { 0 } else { self.batch },
            prelude_instructions: start.saturating_sub(entered),
            body_instructions: end.saturating_sub(start),
            check_instructions: checked.saturating_sub(end),
        }
    }
}
impl Work {
    #[inline(never)]
    fn kernel(&mut self, hasher: &GateHasher, session: &[u8; 32]) {
        match black_box(self) {
            Self::Game(work) => work.kernel(),
            Self::Aes32(work) => work.kernel(),
            Self::SecretBatch(work) => work.kernel(),
            Self::Labels {
                kind,
                inputs,
                outputs,
                ..
            } => {
                for (i, (input, out)) in
                    black_box(inputs).iter().zip(black_box(outputs)).enumerate()
                {
                    let input = black_box(input);
                    *out = black_box(match black_box(*kind) {
                        LabelKind::Xor => gc::xor_labels(&input[0], &input[1]),
                        LabelKind::Double => gc::gf_double(&input[0]),
                        LabelKind::Aes => hasher.aes128_encrypt(&input[0]),
                        LabelKind::Hash => hasher.hash(&input[0], black_box(i as u128)),
                    });
                }
            }
            Self::AesSetup { outputs, .. } => {
                for slot in black_box(outputs) {
                    *slot = Some(black_box(GateHasher::new()));
                }
            }
            Self::AndGarble { inputs, outputs } => {
                for (i, (input, slot)) in
                    black_box(inputs).iter().zip(black_box(outputs)).enumerate()
                {
                    let input = black_box(input);
                    *slot = Some(black_box(gc::garble_and(
                        hasher,
                        black_box(i as u64),
                        &input.left,
                        &input.right,
                        &input.delta,
                    )));
                }
            }
            Self::AndEvaluate { inputs, outputs } => {
                for (i, (input, slot)) in
                    black_box(inputs).iter().zip(black_box(outputs)).enumerate()
                {
                    let input = black_box(input);
                    *slot = black_box(gc::evaluate_and(
                        hasher,
                        black_box(i as u64),
                        &input.left,
                        &input.right,
                        &input.table,
                    ));
                }
            }
            Self::Prg {
                generator, output, ..
            } => {
                black_box(generator)
                    .fill(black_box(&mut *output))
                    .expect("bounded fixture fill");
                black_box(output);
            }
            Self::PrgInit { seeds, outputs, .. } => {
                for (i, (seed, output)) in
                    black_box(seeds).iter().zip(black_box(outputs)).enumerate()
                {
                    *output = Some(black_box(Prg::new(
                        black_box(*seed),
                        session,
                        black_box(i as u64),
                        Purpose::Garbling,
                    )));
                }
            }
            Self::PrgSessionInit { seeds, outputs, .. } => {
                for (seed, output) in black_box(seeds).iter().zip(black_box(outputs)) {
                    *output = Some(black_box(PrgSession::new(black_box(*seed), session)));
                }
            }
            Self::PrgSessionStream {
                sessions, outputs, ..
            } => {
                for (i, (session, output)) in black_box(sessions)
                    .iter()
                    .zip(black_box(outputs))
                    .enumerate()
                {
                    *output = Some(black_box(
                        black_box(session).stream(black_box(i as u64), Purpose::Garbling),
                    ));
                }
            }
            Self::Secret32 {
                session, outputs, ..
            } => {
                for (i, output) in black_box(outputs).iter_mut().enumerate() {
                    let mut stream =
                        black_box(&*session).stream(black_box(i as u64), Purpose::Garbling);
                    stream
                        .fill(black_box(output))
                        .expect("bounded secret32 fill");
                }
            }
            Self::Secret32Batch {
                session, outputs, ..
            } => {
                black_box(&*session)
                    .fill_secrets(black_box(0), Purpose::Garbling, black_box(outputs))
                    .expect("bounded frozen-BLAKE3 secret batch");
            }
            Self::EqualityGarble { inputs, outputs } => {
                for (i, (input, slot)) in
                    black_box(inputs).iter().zip(black_box(outputs)).enumerate()
                {
                    let input = black_box(input);
                    *slot = Some(black_box(
                        gc::prepare_equality8(
                            input.seed,
                            session,
                            black_box(i as u64),
                            input.alice,
                            hasher,
                        )
                        .expect("bounded query"),
                    ));
                }
            }
            Self::EqualityEvaluate { inputs, outputs } => {
                for (input, slot) in black_box(inputs).iter().zip(black_box(outputs)) {
                    let input = black_box(input);
                    *slot = black_box(gc::evaluate_equality8(
                        &input.garbling,
                        &input.labels,
                        hasher,
                    ));
                }
            }
        }
    }
    fn check(&mut self, hasher: &GateHasher, checksums: &mut [u64]) -> bool {
        let mut ok = true;
        match self {
            Self::Game(work) => ok &= work.check(checksums),
            Self::Aes32(work) => ok &= work.check(checksums),
            Self::SecretBatch(work) => ok &= work.check(checksums),
            Self::Labels {
                expected, outputs, ..
            } => {
                for ((expected, output), checksum) in expected.iter().zip(outputs).zip(checksums) {
                    ok &= expected == output;
                    *checksum = label_checksum(output);
                }
            }
            Self::AesSetup {
                inputs,
                expected,
                outputs,
            } => {
                for (((input, expected), output), checksum) in
                    inputs.iter().zip(expected).zip(outputs).zip(checksums)
                {
                    let encrypted = output.take().unwrap().aes128_encrypt(input);
                    ok &= encrypted == *expected;
                    *checksum = label_checksum(&encrypted);
                }
            }
            Self::AndGarble { inputs, outputs } => {
                for (i, ((input, output), checksum)) in
                    inputs.iter().zip(outputs).zip(checksums).enumerate()
                {
                    let (pair, table) = output.take().unwrap();
                    for a in [false, true] {
                        for b in [false, true] {
                            let output = gc::evaluate_and(
                                hasher,
                                i as u64,
                                &input.left.active(a),
                                &input.right.active(b),
                                &table,
                            );
                            ok &= output == pair.active(a & b);
                        }
                    }
                    *checksum = label_checksum(&pair.active(false))
                        ^ label_checksum(&table.tg).rotate_left(7)
                        ^ label_checksum(&table.te).rotate_left(19);
                }
            }
            Self::AndEvaluate { inputs, outputs } => {
                for ((input, output), checksum) in inputs.iter().zip(outputs).zip(checksums) {
                    ok &= input.expected == *output;
                    *checksum = label_checksum(output);
                }
            }
            Self::Prg {
                output, expected, ..
            } => {
                ok &= output == expected;
                checksums[0] = byte_checksum(output);
            }
            Self::PrgInit {
                expected, outputs, ..
            }
            | Self::PrgSessionStream {
                expected, outputs, ..
            } => {
                for ((expected, output), checksum) in expected.iter().zip(outputs).zip(checksums) {
                    let mut label = [0; 16];
                    output
                        .take()
                        .unwrap()
                        .fill(&mut label)
                        .expect("bounded constructor check");
                    ok &= label == *expected;
                    *checksum = label_checksum(&label);
                }
            }
            Self::PrgSessionInit {
                expected, outputs, ..
            } => {
                for (i, ((expected, output), checksum)) in
                    expected.iter().zip(outputs).zip(checksums).enumerate()
                {
                    let mut label = [0; 16];
                    output
                        .take()
                        .unwrap()
                        .stream(i as u64, Purpose::Garbling)
                        .fill(&mut label)
                        .expect("bounded cached-owner check");
                    ok &= label == *expected;
                    *checksum = label_checksum(&label);
                }
            }
            Self::Secret32 {
                expected, outputs, ..
            }
            | Self::Secret32Batch {
                expected, outputs, ..
            } => {
                for ((expected, output), checksum) in expected.iter().zip(outputs).zip(checksums) {
                    ok &= expected == output;
                    *checksum = byte_checksum(output);
                }
            }
            Self::EqualityGarble { inputs, outputs } => {
                for ((input, output), checksum) in inputs.iter().zip(outputs).zip(checksums) {
                    let (state, garbling) = output.take().unwrap();
                    let labels = select_labels(&state, input.bob);
                    let output = gc::evaluate_equality8(&garbling, &labels, hasher);
                    ok &= state.decode(&output).ok() == Some(input.alice == input.bob);
                    *checksum = garbling_checksum(&garbling);
                }
            }
            Self::EqualityEvaluate { inputs, outputs } => {
                for ((input, output), checksum) in inputs.iter_mut().zip(outputs).zip(checksums) {
                    ok &= input.state.take().unwrap().decode(output).ok() == Some(input.expected);
                    *checksum = label_checksum(output);
                }
            }
        }
        ok
    }
}

pub fn probe_equality(cases: &[api::EqualityProbe], seed: u64) -> api::ProbeResult {
    let mut reply = api::ProbeResult {
        ok: false,
        error: String::new(),
        answers: Vec::new(),
        label_checksums: Vec::new(),
        structural_counts: None,
    };
    if cases.is_empty() || cases.len() > 1024 {
        reply.error = "probe cohort must contain1..1024 equality pairs".into();
        return reply;
    }
    let hasher = GateHasher::new();
    #[cfg(feature = "instrumentation")]
    let mut counts = api::StructuralCounts {
        alice_hashes: 0,
        bob_hashes: 0,
        alice_xors: 0,
        bob_xors: 0,
        alice_nots: 0,
        bob_nots: 0,
        alice_ands: 0,
        bob_ands: 0,
    };
    let session = fixture_bytes(seed ^ 0x50524f4245, 0);
    for (i, case) in cases.iter().enumerate() {
        #[cfg(feature = "instrumentation")]
        hasher.reset_counts();
        let query = ((case.alice as u64) << 24) | ((case.bob as u64) << 16) | i as u64;
        let (state, garbling) = gc::prepare_equality8(
            fixture_bytes(seed, query),
            &session,
            query,
            case.alice,
            &hasher,
        )
        .expect("bounded probe");
        #[cfg(feature = "instrumentation")]
        {
            let c = hasher.counts();
            counts.alice_hashes += c.hashes;
            counts.alice_xors += c.xors;
            counts.alice_nots += c.nots;
            counts.alice_ands += c.ands;
            hasher.reset_counts();
        }
        let labels = select_labels(&state, case.bob);
        let output = gc::evaluate_equality8(&garbling, &labels, &hasher);
        #[cfg(feature = "instrumentation")]
        {
            let c = hasher.counts();
            counts.bob_hashes += c.hashes;
            counts.bob_xors += c.xors;
            counts.bob_nots += c.nots;
            counts.bob_ands += c.ands;
        }
        match state.decode(&output) {
            Ok(answer) => {
                reply.answers.push(answer);
                reply.label_checksums.push(label_checksum(&output));
            }
            Err(error) => {
                reply.error = format!("{error:?}");
                return reply;
            }
        }
    }
    reply.ok = true;
    #[cfg(feature = "instrumentation")]
    {
        reply.structural_counts = Some(counts);
    }
    reply
}

pub fn bounded_probe_pairs() -> Vec<api::EqualityProbe> {
    (0..256u16)
        .flat_map(|a| {
            [a as u8, a as u8 ^ 1, !(a as u8), (a as u8).wrapping_mul(17)].map(move |bob| {
                api::EqualityProbe {
                    alice: a as u8,
                    bob,
                }
            })
        })
        .collect()
}
