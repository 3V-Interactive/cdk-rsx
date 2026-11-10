//! Staged, single-use cohorts. Local Bob-label selection is fixture-only, not OT.
use crate::{api, oracle};
use cdk_rsx_crypto_garbled_circuit::{self as gc, GateHasher, PrgSession};
use cdk_rsx_crypto_private_los::{
    self as los, AliceQuery, AliceWorkspace, BobLabels, BobWorkspace, GarbledRequest, OutputLabel,
    PackedBits, Program, RandomMaterial,
};
use gc::frame::{Direction, HEADER_BYTES, Header, Phase};
use std::hint::black_box;

pub const NAMES: [&str; 9] = [
    "los0",
    "los4",
    "los16",
    "los64",
    "equality8",
    "selector256",
    "proximity1",
    "proximity2",
    "proximity4",
];
pub const STAGES: [&str; 5] = ["randomness", "garble", "evaluate", "serialize", "parse"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ProgramId {
    Los0,
    Los4,
    Los16,
    Los64,
    Equality8,
    Selector256,
    Proximity1,
    Proximity2,
    Proximity4,
}
impl ProgramId {
    pub const ALL: [Self; 9] = [
        Self::Los0,
        Self::Los4,
        Self::Los16,
        Self::Los64,
        Self::Equality8,
        Self::Selector256,
        Self::Proximity1,
        Self::Proximity2,
        Self::Proximity4,
    ];
    pub fn program(self) -> &'static Program {
        match self {
            Self::Los0 => &los::MAP_0,
            Self::Los4 => &los::MAP_4,
            Self::Los16 => &los::MAP_16,
            Self::Los64 => &los::MAP_64,
            Self::Equality8 => &los::EQUALITY_8,
            Self::Selector256 => &los::SELECTOR_256,
            Self::Proximity1 => &los::PROXIMITY_1,
            Self::Proximity2 => &los::PROXIMITY_2,
            Self::Proximity4 => &los::PROXIMITY_4,
        }
    }
    pub fn radius(self) -> Option<u8> {
        match self {
            Self::Proximity1 => Some(1),
            Self::Proximity2 => Some(2),
            Self::Proximity4 => Some(4),
            _ => None,
        }
    }
    fn predicate(self) -> &'static str {
        match self {
            Self::Los0 | Self::Los4 | Self::Los16 | Self::Los64 => "private_los_2d",
            Self::Equality8 => "equality8",
            Self::Selector256 => "selector256",
            Self::Proximity1 | Self::Proximity2 | Self::Proximity4 => "private_proximity_2d",
        }
    }
}
impl TryFrom<u8> for ProgramId {
    type Error = ();
    fn try_from(id: u8) -> Result<Self, Self::Error> {
        Self::ALL.get(id as usize).copied().ok_or(())
    }
}
pub fn program(id: u8) -> Option<&'static Program> {
    ProgramId::try_from(id).ok().map(ProgramId::program)
}

/// Frozen benchmark application descriptor, separate from the primitive GC
/// suite. It binds the exact static circuit and public map to the same 84-byte
/// frame format. This public preparation occurs outside all body intervals.
pub fn program_suite_id(id: ProgramId) -> [u8; 32] {
    let p = id.program();
    let mut h = blake3::Hasher::new();
    if let Some(radius) = id.radius() {
        h.update(b"private-proximity-circuit-fixture/v1\0predicate=private_proximity_2d;position=x-low4,y-high4;unsigned-coordinate=0..15;abs(ax-bx)<=radius&&abs(ay-by)<=radius;no-wrap;walls=none;request=live-alice-labels,optional-false-label,and-tg-te;reply=output-label;label=16;header=84;packed-input=lsb-first;lit=wire-shl1-or-invert\0");
        h.update(&[radius]);
    } else {
        h.update(b"private-los-circuit-fixture/v1\0position=x-low4,y-high4;tile-centre=2p+1;closed-walls;touch-blocks;same-position-visible;request=live-alice-labels,optional-false-label,and-tg-te;reply=output-label;label=16;header=84;packed-input=lsb-first;lit=wire-shl1-or-invert\0");
    }
    h.update(&gc::suite::id());
    h.update(&(p.name.len() as u32).to_le_bytes());
    h.update(p.name.as_bytes());
    h.update(&p.declared_alice_inputs.to_le_bytes());
    h.update(&p.declared_bob_inputs.to_le_bytes());
    h.update(&(p.walls.len() as u32).to_le_bytes());
    for w in p.walls {
        h.update(&[w.x1, w.y1, w.x2, w.y2]);
    }
    for indices in [p.used_alice_inputs, p.used_bob_inputs] {
        h.update(&(indices.len() as u32).to_le_bytes());
        for index in indices {
            h.update(&index.to_le_bytes());
        }
    }
    h.update(&[u8::from(p.needs_constant)]);
    h.update(&p.wire_count.to_le_bytes());
    h.update(&p.and_count.to_le_bytes());
    h.update(&p.xor_count.to_le_bytes());
    h.update(&p.and_depth.to_le_bytes());
    h.update(&p.output.0.to_le_bytes());
    h.update(&(p.gates.len() as u32).to_le_bytes());
    for g in p.gates {
        h.update(&[match g.op {
            los::Op::Xor => 0,
            los::Op::And => 1,
        }]);
        h.update(&g.a.0.to_le_bytes());
        h.update(&g.b.0.to_le_bytes());
    }
    *h.finalize().as_bytes()
}

pub fn catalog() -> Vec<api::ProgramInfo> {
    ProgramId::ALL
        .into_iter()
        .map(|id| {
            let p = id.program();
            api::ProgramInfo {
                id: id as u8,
                name: NAMES[id as usize].into(),
                runtime_name: p.name.into(),
                suite_id: program_suite_id(id)
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect(),
                predicate: id.predicate().into(),
                radius: id.radius(),
                walls: p.walls.iter().map(|w| [w.x1, w.y1, w.x2, w.y2]).collect(),
                alice_bits: p.declared_alice_inputs,
                bob_bits: p.declared_bob_inputs,
                live_alice_bits: p.used_alice_inputs.len() as u16,
                live_bob_bits: p.used_bob_inputs.len() as u16,
                and_count: p.and_count,
                xor_count: p.xor_count,
                and_depth: p.and_depth,
                wire_count: p.wire_count,
                needs_constant: p.needs_constant,
                request_payload_bytes: p.request_payload_bytes() as u64,
                reply_payload_bytes: 16,
                request_framing_bytes: HEADER_BYTES as u64,
                reply_framing_bytes: HEADER_BYTES as u64,
            }
        })
        .collect()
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
pub fn failed(control: bool, error: &str) -> api::Report {
    api::Report {
        ok: false,
        error: error.into(),
        control,
        batch: 0,
        checksums: Vec::new(),
        checked_outputs: 0,
        prelude_instructions: 0,
        body_instructions: 0,
        check_instructions: 0,
    }
}
pub fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
    })
}

struct Query {
    alice: u8,
    bob: u8,
    alice_bytes: [u8; 32],
    query: u64,
    material: RandomMaterial,
    alice_query: AliceQuery,
    request: GarbledRequest,
    bob_labels: BobLabels,
    output: OutputLabel,
    request_header: Header,
    reply_header: Header,
    request_bytes: Vec<u8>,
    reply_bytes: Vec<u8>,
}
impl Query {
    fn new(
        p: &'static Program,
        id: u8,
        alice: u8,
        bob: u8,
        query: u64,
        seed: u64,
        suite_id: [u8; 32],
    ) -> Self {
        // Synthetic selector input is arbitrary reproducible data. No LOS mask
        // is computed, represented or passed to this comparator.
        let mut alice_bytes = std::array::from_fn(|i| {
            ((i as u64 * 37)
                .wrapping_add(seed)
                .wrapping_add(query.wrapping_mul(13))
                ^ (query >> 8)) as u8
        });
        if p.declared_alice_inputs == 8 {
            alice_bytes[0] = alice;
        }
        let mut session = [0x6c; 32];
        session[..8].copy_from_slice(&seed.to_le_bytes());
        session[8] = id;
        let request_header = Header {
            suite_id,
            session_id: session,
            query_id: query,
            phase: Phase::GarbledInputs,
            direction: Direction::AliceToBob,
            sequence: 0,
            payload_length: p.request_payload_bytes() as u32,
        };
        let reply_header = Header {
            phase: Phase::Output,
            direction: Direction::BobToAlice,
            payload_length: 16,
            ..request_header
        };
        Self {
            alice,
            bob,
            alice_bytes,
            query,
            material: RandomMaterial::new(p),
            alice_query: AliceQuery::new(p),
            request: GarbledRequest::new(p),
            bob_labels: BobLabels::new(p),
            output: OutputLabel::new(),
            request_header,
            reply_header,
            request_bytes: vec![0; p.request_frame_bytes()],
            reply_bytes: vec![0; HEADER_BYTES + 16],
        }
    }
    fn fill(&mut self, session: &PrgSession) {
        self.material
            .fill(session, self.query)
            .expect("staged random material");
    }
    fn garble(&mut self, p: &'static Program, hasher: &GateHasher, workspace: &mut AliceWorkspace) {
        let bits = PackedBits::new(
            &self.alice_bytes[..(p.declared_alice_inputs as usize).div_ceil(8)],
            p.declared_alice_inputs as usize,
        )
        .expect("packed Alice input");
        los::garble_into(
            p,
            hasher,
            &mut self.material,
            bits,
            workspace,
            &mut self.alice_query,
            &mut self.request,
        )
        .expect("staged garble");
    }
    fn select(&mut self) {
        self.alice_query
            .fixture_select_bob(PackedBits::from_byte(&self.bob), &mut self.bob_labels)
            .expect("fixture local label selection");
    }
    fn evaluate(&mut self, p: &'static Program, hasher: &GateHasher, workspace: &mut BobWorkspace) {
        los::evaluate_into(
            p,
            hasher,
            &self.request,
            &self.bob_labels,
            workspace,
            &mut self.output,
        )
        .expect("staged evaluation");
    }
    fn serialize(&mut self, p: &'static Program) {
        los::encode_request_frame_into(
            p,
            black_box(&self.request),
            black_box(&self.request_header),
            black_box(&mut self.request_bytes),
        )
        .expect("exact request frame");
        los::encode_output_frame_into(
            black_box(&self.output),
            black_box(&self.reply_header),
            black_box(&mut self.reply_bytes),
        )
        .expect("exact output frame");
    }
    fn parse(&self, p: &'static Program) {
        black_box(
            los::parse_request_frame(
                p,
                black_box(&self.request_bytes),
                black_box(&self.request_header),
            )
            .expect("request parse"),
        );
        black_box(
            los::parse_output_frame(black_box(&self.reply_bytes), black_box(&self.reply_header))
                .expect("output parse"),
        );
    }
    fn expected(&self, p: &Program, id: ProgramId) -> bool {
        match id {
            ProgramId::Los0 | ProgramId::Los4 | ProgramId::Los16 | ProgramId::Los64 => {
                oracle::visible(p, self.alice, self.bob)
            }
            ProgramId::Equality8 => self.alice == self.bob,
            ProgramId::Selector256 => {
                (self.alice_bytes[self.bob as usize / 8] >> (self.bob % 8)) & 1 != 0
            }
            ProgramId::Proximity1 | ProgramId::Proximity2 | ProgramId::Proximity4 => {
                oracle::proximity(self.alice, self.bob, id.radius().unwrap())
            }
        }
    }
    fn check(&mut self, p: &'static Program, id: ProgramId, workspace: &mut BobWorkspace) -> bool {
        let request = los::parse_request_frame(p, &self.request_bytes, &self.request_header)
            .expect("checked request parse");
        let output = los::parse_output_frame(&self.reply_bytes, &self.reply_header)
            .expect("checked output parse");
        // Re-evaluate the parsed public bytes and verify every returned byte.
        los::evaluate_into(
            p,
            &GateHasher::new(),
            &request,
            &self.bob_labels,
            workspace,
            &mut self.output,
        )
        .expect("parsed evaluation");
        output == self.output.as_label()
            && self
                .alice_query
                .decode(output)
                .expect("Alice output decode")
                == self.expected(p, id)
    }
}
pub struct Fixture {
    id: ProgramId,
    stage: u8,
    program: &'static Program,
    session: PrgSession,
    hasher: GateHasher,
    // Sequential queries share scratch, never their per-query secret owners.
    alice_ws: AliceWorkspace,
    bob_ws: BobWorkspace,
    queries: Vec<Query>,
    control_outputs: Vec<[u8; 16]>,
    used: bool,
}
impl Fixture {
    pub fn new(id: u8, stage: u8, batch: u16, seed: u64) -> Result<Self, String> {
        let id = ProgramId::try_from(id).map_err(|_| "unknown static program")?;
        let p = id.program();
        if stage >= 5 || ![1, 10, 100, 1000].contains(&batch) {
            return Err("unknown stage or batch; allowed N1/10/100/1000".into());
        }
        // Hard admission protects this fixture from unbounded transient cohorts.
        // Rejection is an actual failed population, never an extrapolated cost.
        let per_query = (p.wire_count as u64 * 80) + (p.request_frame_bytes() as u64 * 3) + 4096;
        if per_query.saturating_mul(u64::from(batch)) > 256 * 1024 * 1024 {
            return Err("cohort exceeds 256MiB conservative transient staging cap".into());
        }
        let seed_bytes =
            std::array::from_fn(|i| (seed.rotate_left(i as u32) ^ ((i as u64) * 29)) as u8);
        let mut domain = [0x6c; 32];
        domain[..8].copy_from_slice(&seed.to_le_bytes());
        domain[8] = id as u8;
        let session = PrgSession::new(seed_bytes, &domain);
        let hasher = GateHasher::new();
        let suite_id = program_suite_id(id);
        let mut alice_ws = AliceWorkspace::new(p);
        let mut bob_ws = BobWorkspace::new(p);
        let mut queries = Vec::with_capacity(batch as usize);
        for i in 0..batch {
            let alice = ((i as u64 * 73).wrapping_add(seed.wrapping_mul(17)) & 255) as u8;
            let bob = if i % 5 == 0 {
                alice
            } else {
                ((i as u64 * 151)
                    .wrapping_add(seed.wrapping_mul(31))
                    .wrapping_add(1)
                    & 255) as u8
            };
            let mut q = Query::new(p, id as u8, alice, bob, u64::from(i) + 1, seed, suite_id);
            if stage > 0 {
                q.fill(&session);
            }
            if stage > 1 {
                q.garble(p, &hasher, &mut alice_ws);
                q.select();
            }
            if stage > 2 {
                q.evaluate(p, &hasher, &mut bob_ws);
            }
            if stage > 3 {
                q.serialize(p);
            }
            queries.push(q);
        }
        Ok(Self {
            id,
            stage,
            program: p,
            session,
            hasher,
            alice_ws,
            bob_ws,
            queries,
            control_outputs: vec![[0; 16]; batch as usize],
            used: false,
        })
    }
    pub fn run(&mut self, control: bool, entered: u64) -> api::Report {
        if self.used {
            return failed(
                control,
                "fixture is single-use; stage fresh material before every call",
            );
        }
        self.used = true;
        let mut checksums = vec![0; self.queries.len()];
        let prelude = instructions().saturating_sub(entered);
        let start = instructions();
        if control {
            for (i, out) in self.control_outputs.iter_mut().enumerate() {
                *black_box(out) = [black_box(i as u8); 16];
            }
        } else {
            for q in black_box(&mut self.queries) {
                match self.stage {
                    0 => q.fill(black_box(&self.session)),
                    1 => q.garble(self.program, black_box(&self.hasher), &mut self.alice_ws),
                    2 => q.evaluate(self.program, black_box(&self.hasher), &mut self.bob_ws),
                    3 => q.serialize(self.program),
                    4 => q.parse(self.program),
                    _ => unreachable!(),
                }
            }
        }
        let body = instructions().saturating_sub(start);
        let check_start = instructions();
        let mut ok = true;
        if control {
            for (i, out) in self.control_outputs.iter().enumerate() {
                checksums[i] = checksum(out);
            }
        } else {
            for (i, q) in self.queries.iter_mut().enumerate() {
                if self.stage == 0 {
                    q.garble(self.program, &self.hasher, &mut self.alice_ws);
                }
                if self.stage < 2 {
                    q.select();
                }
                if self.stage < 3 {
                    q.evaluate(self.program, &self.hasher, &mut self.bob_ws);
                }
                if self.stage != 3 && self.stage != 4 {
                    q.serialize(self.program);
                }
                ok &= q.check(self.program, self.id, &mut self.bob_ws);
                checksums[i] =
                    checksum(&q.request_bytes).rotate_left(17) ^ checksum(&q.reply_bytes);
            }
        }
        let check = instructions().saturating_sub(check_start);
        api::Report {
            ok,
            error: if ok {
                String::new()
            } else {
                "ordinary oracle or complete output bytes mismatch".into()
            },
            control,
            batch: self.queries.len() as u16,
            checksums,
            checked_outputs: if control {
                0
            } else {
                self.queries.len() as u16
            },
            prelude_instructions: prelude,
            body_instructions: body,
            check_instructions: check,
        }
    }
}
pub fn probe_cases() -> Vec<api::ProbeCase> {
    let mut cases = (0..6)
        .flat_map(|program| {
            [
                (0, 0),
                (0, 255),
                (255, 0),
                (15, 240),
                (17, 34),
                (91, 187),
                (127, 128),
                (255, 255),
            ]
            .into_iter()
            .enumerate()
            .map(move |(i, (alice, bob))| api::ProbeCase {
                program,
                alice,
                bob,
                query: i as u64 + 0x10000,
            })
        })
        .collect::<Vec<_>>();
    for id in [
        ProgramId::Proximity1,
        ProgramId::Proximity2,
        ProgramId::Proximity4,
    ] {
        let r = id.radius().unwrap();
        // Exact threshold and threshold+1 on both axes, diagonals, corners,
        // descending coordinates and nibble boundaries. These are ordinary
        // position pairs; no circuit result chooses the fixture population.
        let pairs = [
            (0, 0),
            (255, 255),
            (0, 255),
            (255, 0),
            (0, r),
            (0, r + 1),
            (0, 16 * r),
            (0, 16 * (r + 1)),
            (0, 17 * r),
            (0, 17 * (r + 1)),
            (255, 255 - r),
            (255, 254 - r),
            (255, 255 - 16 * r),
            (255, 255 - 16 * (r + 1)),
            (15, 16),
            (16, 15),
        ];
        cases.extend(
            pairs
                .into_iter()
                .enumerate()
                .map(|(i, (alice, bob))| api::ProbeCase {
                    program: id as u8,
                    alice,
                    bob,
                    query: i as u64 + 0x10000,
                }),
        );
    }
    cases
}
pub fn probe(cases: &[api::ProbeCase], seed: u64) -> api::Probe {
    let mut reply = api::Probe {
        ok: false,
        error: String::new(),
        records: Vec::new(),
    };
    let bytes = cases.iter().try_fold(0usize, |sum, c| {
        program(c.program)
            .and_then(|p| sum.checked_add(p.request_frame_bytes() + HEADER_BYTES + 16))
    });
    if cases.len() > 64 || bytes.is_none_or(|n| n > 900 * 1024) {
        reply.error = "probe count/byte bound exceeded".into();
        return reply;
    }
    for c in cases {
        let id = ProgramId::try_from(c.program).unwrap();
        let p = id.program();
        // Probe cases can use different static programs, so scratch is scoped
        // to each case rather than rebound across program owners.
        let mut alice_ws = AliceWorkspace::new(p);
        let mut bob_ws = BobWorkspace::new(p);
        let mut q = Query::new(
            p,
            c.program,
            c.alice,
            c.bob,
            c.query,
            seed,
            program_suite_id(id),
        );
        let seed_bytes =
            std::array::from_fn(|i| (seed.rotate_left(i as u32) ^ ((i as u64) * 29)) as u8);
        let session = PrgSession::new(seed_bytes, &q.request_header.session_id);
        let alice = GateHasher::new();
        let bob = GateHasher::new();
        q.fill(&session);
        q.garble(p, &alice, &mut alice_ws);
        q.select();
        q.evaluate(p, &bob, &mut bob_ws);
        q.serialize(p);
        #[cfg(feature = "instrumentation")]
        let counts = {
            let a = alice.counts();
            let b = bob.counts();
            Some(api::Counts {
                alice_hashes: a.hashes,
                bob_hashes: b.hashes,
                alice_ands: a.ands,
                bob_ands: b.ands,
                alice_xors: a.xors,
                bob_xors: b.xors,
            })
        };
        #[cfg(not(feature = "instrumentation"))]
        let counts = None;
        let answer = q.expected(p, id);
        if !q.check(p, id, &mut bob_ws) {
            reply.error = "probe ordinary oracle/full byte check failed".into();
            return reply;
        }
        reply.records.push(api::ProbeRecord {
            request: q.request_bytes.into(),
            reply: q.reply_bytes.into(),
            chosen_bob_labels: q.bob_labels.as_labels().as_flattened().to_vec().into(),
            answer,
            counts,
        });
    }
    reply.ok = true;
    reply
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_stages_produce_the_same_complete_frame_cohort() {
        // This catches missing preparation/completion in an individual timing
        // path without asserting any implementation-specific instruction cost.
        for id in [
            ProgramId::Equality8,
            ProgramId::Proximity1,
            ProgramId::Proximity2,
            ProgramId::Proximity4,
        ] {
            let mut expected = None;
            for stage in 0..5 {
                let mut fixture = Fixture::new(id as u8, stage, 10, 1).unwrap();
                let report = fixture.run(false, 0);
                assert!(report.ok, "{}", report.error);
                assert_eq!(report.checked_outputs, 10);
                if let Some(ref checksums) = expected {
                    assert_eq!(&report.checksums, checksums);
                } else {
                    expected = Some(report.checksums);
                }
                assert!(
                    !fixture.run(false, 0).ok,
                    "used material must require restaging"
                );
            }
        }
    }

    #[test]
    fn checksums_cannot_cancel_reordered_public_bytes() {
        let first = (0..256).map(|n| n as u8).collect::<Vec<_>>();
        let mut reordered = first.clone();
        reordered.swap(32, 224);
        assert_ne!(checksum(&first), checksum(&reordered));
    }

    #[test]
    fn each_static_program_has_a_distinct_application_framing_identity() {
        let ids = ProgramId::ALL
            .into_iter()
            .map(program_suite_id)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(ids.len(), ProgramId::ALL.len());
        assert!(
            !ids.contains(&gc::suite::id()),
            "application frames cannot use the primitive Equality8 descriptor"
        );
    }
}
