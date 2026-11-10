//! Free-XOR, label-swap NOT, half-gates AND and the fixed equality fixture.
//!
//! The fixture selects Bob's inputs locally only when a test or benchmark
//! explicitly asks it to. A real two-party protocol needs an independently
//! implemented OT mechanism to deliver those labels without revealing choices.

use subtle::ConstantTimeEq;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[cfg(not(feature = "batched-aes"))]
use crate::label::masked_label;
use crate::prg::PrgSession;
use crate::{
    Delta, Error, GateHasher, GateId, Label, Prg, Purpose, QueryId, Seed, SessionId, WirePair,
    permutation_bit, xor_labels,
};

/// Exactly two 128-bit half-gate ciphertexts, serialized as `tg` then `te`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HalfGateTable {
    pub tg: Label,
    pub te: Label,
}

impl HalfGateTable {
    pub const BYTES: usize = 32;

    pub fn to_bytes(&self) -> [u8; Self::BYTES] {
        let mut bytes = [0; Self::BYTES];
        bytes[..16].copy_from_slice(&self.tg);
        bytes[16..].copy_from_slice(&self.te);
        bytes
    }

    pub fn from_bytes(bytes: &[u8; Self::BYTES]) -> Self {
        let mut tg = [0; 16];
        let mut te = [0; 16];
        tg.copy_from_slice(&bytes[..16]);
        te.copy_from_slice(&bytes[16..]);
        Self { tg, te }
    }
}

/// Garbler Free-XOR. Both inputs must belong to this same global delta.
#[inline]
pub fn free_xor(hasher: &GateHasher, a: &WirePair, b: &WirePair, delta: &Delta) -> WirePair {
    hasher.record_xor();
    WirePair::from_zero(xor_labels(a.zero(), b.zero()), delta)
}

/// Garbler NOT swaps the meaning of existing labels without hashing or a table.
#[inline]
pub fn free_not(hasher: &GateHasher, input: &WirePair) -> WirePair {
    hasher.record_not();
    input.swapped()
}

/// Garbler XNOR with no intermediate wire owner. Both inputs must belong to
/// the same global delta. The output bytes equal `free_not(free_xor(a, b))`.
#[inline]
pub fn free_xnor(hasher: &GateHasher, a: &WirePair, b: &WirePair, delta: &Delta) -> WirePair {
    hasher.record_xor();
    hasher.record_not();
    WirePair::from_zero(xor_labels(a.one(), b.zero()), delta)
}

/// Evaluator Free-XOR.
#[inline]
pub fn evaluate_xor(hasher: &GateHasher, a: &Label, b: &Label) -> Label {
    hasher.record_xor();
    xor_labels(a, b)
}

/// Evaluator NOT is the identity on the active label.
#[inline]
pub fn evaluate_not(hasher: &GateHasher, input: &Label) -> Label {
    hasher.record_not();
    *input
}

/// Evaluator XNOR, with NOT's label identity folded into the XOR return.
#[inline]
pub fn evaluate_xnor(hasher: &GateHasher, a: &Label, b: &Label) -> Label {
    hasher.record_not();
    evaluate_xor(hasher, a, b)
}

/// Figure 2 half-gates garbling: four correlation hashes, two table blocks.
/// Gate IDs must be unique within the garbling, including across compositions.
pub fn garble_and(
    hasher: &GateHasher,
    gate: GateId,
    a: &WirePair,
    b: &WirePair,
    delta: &Delta,
) -> (WirePair, HalfGateTable) {
    hasher.record_and();
    // Widen before multiplication: u64::MAX has two distinct valid tweaks.
    let tweak = u128::from(gate) * 2;
    let pa = permutation_bit(a.zero());
    let pb = permutation_bit(b.zero());
    #[cfg(not(feature = "batched-aes"))]
    let ha0 = Zeroizing::new(hasher.hash(a.zero(), tweak));
    #[cfg(not(feature = "batched-aes"))]
    let ha1 = Zeroizing::new(hasher.hash(a.one(), tweak));
    #[cfg(not(feature = "batched-aes"))]
    let hb0 = Zeroizing::new(hasher.hash(b.zero(), tweak + 1));
    #[cfg(not(feature = "batched-aes"))]
    let hb1 = Zeroizing::new(hasher.hash(b.one(), tweak + 1));
    #[cfg(feature = "batched-aes")]
    let hashes = Zeroizing::new(hasher.hash_four(
        [a.zero(), a.one(), b.zero(), b.one()],
        [tweak, tweak, tweak + 1, tweak + 1],
    ));
    #[cfg(feature = "batched-aes")]
    let [ha0, ha1, hb0, hb1] = &*hashes;
    #[cfg(not(feature = "batched-aes"))]
    {
        let tg = xor_labels(&xor_labels(&ha0, &ha1), &delta.selected(pb));
        let te = xor_labels(&xor_labels(&hb0, &hb1), a.zero());
        let wg0 = Zeroizing::new(xor_labels(&ha0, &masked_label(pa, &tg)));
        let we0 = Zeroizing::new(xor_labels(
            &hb0,
            &masked_label(pb, &xor_labels(&te, a.zero())),
        ));
        let output = WirePair::from_zero(xor_labels(&wg0, &we0), delta);
        (output, HalfGateTable { tg, te })
    }
    #[cfg(feature = "batched-aes")]
    {
        finish_garble_and([ha0, ha1, hb0, hb1], a.zero(), pa, pb, delta)
    }
}

#[cfg(feature = "batched-aes")]
#[inline]
fn finish_garble_and(
    [ha0, ha1, hb0, hb1]: [&Label; 4],
    a0: &Label,
    pa: u8,
    pb: u8,
    delta: &Delta,
) -> (WirePair, HalfGateTable) {
    let selected_delta = Zeroizing::new(delta.selected(pb));
    let tg = core::array::from_fn(|i| ha0[i] ^ ha1[i] ^ selected_delta[i]);
    let te = core::array::from_fn(|i| hb0[i] ^ hb1[i] ^ a0[i]);
    let mask_a = 0u8.wrapping_sub(pa);
    let mask_b = 0u8.wrapping_sub(pb);
    // TE XOR A0 = Hb0 XOR Hb1. Combine both half outputs directly;
    // no intermediate secret WG/WE label buffers need to be copied/wiped.
    let output = WirePair::from_zero(
        core::array::from_fn(|i| ha0[i] ^ hb0[i] ^ (tg[i] & mask_a) ^ ((hb0[i] ^ hb1[i]) & mask_b)),
        delta,
    );
    (output, HalfGateTable { tg, te })
}

/// Garble two independent ANDs using eight real correlation hashes.
/// Both gates' input pairs must belong to this same global delta, and their
/// gate IDs must be unique within the garbling. Each returned pair owns and
/// wipes its secret labels; the two 32-byte tables remain evaluator-visible.
pub fn garble_and_two(
    hasher: &GateHasher,
    gates: [GateId; 2],
    inputs: [(&WirePair, &WirePair); 2],
    delta: &Delta,
) -> [(WirePair, HalfGateTable); 2] {
    #[cfg(not(feature = "batched-aes"))]
    {
        core::array::from_fn(|i| garble_and(hasher, gates[i], inputs[i].0, inputs[i].1, delta))
    }
    #[cfg(feature = "batched-aes")]
    {
        hasher.record_and();
        hasher.record_and();
        let tweaks = gates.map(|gate| u128::from(gate) * 2);
        let [(left_a, left_b), (right_a, right_b)] = inputs;
        let hashes = Zeroizing::new(hasher.hash_eight(
            [
                left_a.zero(),
                left_a.one(),
                left_b.zero(),
                left_b.one(),
                right_a.zero(),
                right_a.one(),
                right_b.zero(),
                right_b.one(),
            ],
            [
                tweaks[0],
                tweaks[0],
                tweaks[0] + 1,
                tweaks[0] + 1,
                tweaks[1],
                tweaks[1],
                tweaks[1] + 1,
                tweaks[1] + 1,
            ],
        ));
        core::array::from_fn(|i| {
            let (a, b) = inputs[i];
            let offset = i * 4;
            finish_garble_and(
                [
                    &hashes[offset],
                    &hashes[offset + 1],
                    &hashes[offset + 2],
                    &hashes[offset + 3],
                ],
                a.zero(),
                permutation_bit(a.zero()),
                permutation_bit(b.zero()),
                delta,
            )
        })
    }
}

/// Figure 2 half-gates evaluation: two correlation hashes, independent of bits.
pub fn evaluate_and(
    hasher: &GateHasher,
    gate: GateId,
    a: &Label,
    b: &Label,
    table: &HalfGateTable,
) -> Label {
    hasher.record_and();
    let tweak = u128::from(gate) * 2;
    #[cfg(not(feature = "batched-aes"))]
    let ha = Zeroizing::new(hasher.hash(a, tweak));
    #[cfg(not(feature = "batched-aes"))]
    let hb = Zeroizing::new(hasher.hash(b, tweak + 1));
    #[cfg(feature = "batched-aes")]
    let hashes = Zeroizing::new(hasher.hash_two([a, b], [tweak, tweak + 1]));
    #[cfg(feature = "batched-aes")]
    let [ha, hb] = &*hashes;
    #[cfg(not(feature = "batched-aes"))]
    {
        let wg = Zeroizing::new(xor_labels(
            &ha,
            &masked_label(permutation_bit(a), &table.tg),
        ));
        let we = Zeroizing::new(xor_labels(
            &hb,
            &masked_label(permutation_bit(b), &xor_labels(&table.te, a)),
        ));
        xor_labels(&wg, &we)
    }
    #[cfg(feature = "batched-aes")]
    {
        finish_evaluate_and(ha, hb, a, b, table)
    }
}

#[cfg(feature = "batched-aes")]
#[inline]
fn finish_evaluate_and(
    ha: &Label,
    hb: &Label,
    a: &Label,
    b: &Label,
    table: &HalfGateTable,
) -> Label {
    let mask_a = 0u8.wrapping_sub(permutation_bit(a));
    let mask_b = 0u8.wrapping_sub(permutation_bit(b));
    core::array::from_fn(|i| {
        ha[i] ^ hb[i] ^ (table.tg[i] & mask_a) ^ ((table.te[i] ^ a[i]) & mask_b)
    })
}

/// Evaluate two independent ANDs together without adding gates or hashes.
/// Inputs and tables stay in their caller's owners; the returned labels need
/// the same ownership and wiping discipline as `evaluate_and`'s output.
/// With `batched-aes`, the four real hashes fill one complete AES64 batch.
pub fn evaluate_and_two(
    hasher: &GateHasher,
    gates: [GateId; 2],
    inputs: [(&Label, &Label); 2],
    tables: [&HalfGateTable; 2],
) -> [Label; 2] {
    #[cfg(not(feature = "batched-aes"))]
    {
        core::array::from_fn(|i| {
            evaluate_and(hasher, gates[i], inputs[i].0, inputs[i].1, tables[i])
        })
    }
    #[cfg(feature = "batched-aes")]
    {
        hasher.record_and();
        hasher.record_and();
        // Widen each public gate ID before multiplying, including u64::MAX.
        let tweaks = gates.map(|gate| u128::from(gate) * 2);
        let hashes = Zeroizing::new(hasher.hash_four(
            [inputs[0].0, inputs[0].1, inputs[1].0, inputs[1].1],
            [tweaks[0], tweaks[0] + 1, tweaks[1], tweaks[1] + 1],
        ));
        core::array::from_fn(|i| {
            let (a, b) = inputs[i];
            finish_evaluate_and(&hashes[i * 2], &hashes[i * 2 + 1], a, b, tables[i])
        })
    }
}

/// Evaluator-visible material for one fixed equality garbling. It contains no
/// delta, pair, output decoding labels, or unselected Bob input labels.
#[derive(Clone, Copy)]
pub struct Equality8Garbling {
    pub alice_labels: [Label; 8],
    pub tables: [HalfGateTable; 7],
}

/// The two output labels never leave the garbler's private query owner.
struct OutputSecret {
    zero: Label,
    one: Label,
}

impl OutputSecret {
    fn from_pair(pair: WirePair) -> Self {
        Self {
            zero: *pair.zero(),
            one: *pair.one(),
        }
    }

    fn decode(&self, output: &Label) -> Result<bool, Error> {
        // Always compare against both complete labels before deciding validity.
        let is_zero = self.zero.ct_eq(output);
        let is_one = self.one.ct_eq(output);
        if bool::from(is_zero ^ is_one) {
            Ok(bool::from(is_one))
        } else {
            Err(Error::InvalidOutput)
        }
    }
}

impl Drop for OutputSecret {
    fn drop(&mut self) {
        self.zero.zeroize();
        self.one.zeroize();
    }
}

impl ZeroizeOnDrop for OutputSecret {}

/// Garbler-only query state. Decode consumes this owner exactly once.
/// Input-pair access is read-only so an OT kernel can select its payloads.
#[must_use]
pub struct AliceQueryState {
    delta: Delta,
    alice_inputs: [WirePair; 8],
    bob_inputs: [WirePair; 8],
    output: OutputSecret,
}

impl AliceQueryState {
    pub fn alice_inputs(&self) -> &[WirePair; 8] {
        &self.alice_inputs
    }

    pub fn bob_inputs(&self) -> &[WirePair; 8] {
        &self.bob_inputs
    }

    pub fn decode(self, output: &Label) -> Result<bool, Error> {
        self.output.decode(output)
    }
}

impl ZeroizeOnDrop for AliceQueryState {}

// Every field has its own drop wipe, including every element of both arrays.
// The explicit Drop impl also prevents moving secret fields out of this owner.
impl Drop for AliceQueryState {
    fn drop(&mut self) {
        let _ = &self.delta;
    }
}

/// Evaluator-only selected labels. Evaluate consumes and wipes this owner.
#[must_use]
pub struct BobQueryState {
    garbling: Equality8Garbling,
    bob_labels: [Label; 8],
}

impl BobQueryState {
    pub fn new(garbling: Equality8Garbling, bob_labels: [Label; 8]) -> Self {
        Self {
            garbling,
            bob_labels,
        }
    }

    pub fn evaluate(self, hasher: &GateHasher) -> Label {
        evaluate_equality8(&self.garbling, &self.bob_labels, hasher)
    }
}

impl Drop for BobQueryState {
    fn drop(&mut self) {
        self.garbling.alice_labels.zeroize();
        self.bob_labels.zeroize();
    }
}

impl ZeroizeOnDrop for BobQueryState {}

/// Garble eight LSB-first XNORs followed by balanced AND levels with gate IDs
/// `[0,1,2,3]`, `[4,5]`, `[6]`. Every call creates fresh input zero labels and
/// delta from its explicitly domain-separated PRG.
pub fn prepare_equality8(
    seed: Seed,
    session: &SessionId,
    query: QueryId,
    alice_input: u8,
    hasher: &GateHasher,
) -> Result<(AliceQueryState, Equality8Garbling), Error> {
    let mut prg = Prg::new(seed, session, query, Purpose::Garbling);
    prepare_equality8_from_prg(&mut prg, alice_input, hasher)
}

/// Prepare the same fixed equality fixture using a cached private seed/session
/// prefix. Session construction is separate from this per-query operation.
///
/// The caller must choose unique query IDs within the seed/session domain;
/// repeating one repeats the entire garbling, including delta and input pairs.
pub fn prepare_equality8_with_session(
    session: &PrgSession,
    query: QueryId,
    alice_input: u8,
    hasher: &GateHasher,
) -> Result<(AliceQueryState, Equality8Garbling), Error> {
    let mut prg = session.stream(query, Purpose::Garbling);
    prepare_equality8_from_prg(&mut prg, alice_input, hasher)
}

// Both public constructors use the exact same randomness consumption, wire
// layout, gate ordering and secret owners. This helper does not select domains.
fn prepare_equality8_from_prg(
    prg: &mut Prg,
    alice_input: u8,
    hasher: &GateHasher,
) -> Result<(AliceQueryState, Equality8Garbling), Error> {
    // One contiguous 272-byte draw exposes four complete XOF blocks while
    // preserving the original stream offsets: delta, eight Alice zeros, then
    // eight Bob zeros. All scratch is private and wiped on every exit.
    let mut draw = Zeroizing::new([[0; 16]; 17]);
    prg.fill(draw.as_mut_slice().as_flattened_mut())?;
    draw[0][0] |= 1;
    let delta = Delta::from_label(draw[0])?;
    let alice_inputs: [WirePair; 8] =
        core::array::from_fn(|i| WirePair::from_zero(draw[i + 1], &delta));
    let bob_inputs: [WirePair; 8] =
        core::array::from_fn(|i| WirePair::from_zero(draw[i + 9], &delta));
    let alice_labels =
        core::array::from_fn(|i| alice_inputs[i].active((alice_input >> i) & 1 != 0));
    #[cfg(not(feature = "batched-aes"))]
    let xnor: [WirePair; 8] = core::array::from_fn(|i| {
        let xor = free_xor(hasher, &alice_inputs[i], &bob_inputs[i], &delta);
        free_not(hasher, &xor)
    });
    #[cfg(feature = "batched-aes")]
    let xnor: [WirePair; 8] =
        core::array::from_fn(|i| free_xnor(hasher, &alice_inputs[i], &bob_inputs[i], &delta));
    #[cfg(not(feature = "aes-simd"))]
    let first: [(WirePair, HalfGateTable); 4] = core::array::from_fn(|i| {
        garble_and(hasher, i as u64, &xnor[i * 2], &xnor[i * 2 + 1], &delta)
    });
    #[cfg(not(feature = "aes-simd"))]
    let second: [(WirePair, HalfGateTable); 2] = core::array::from_fn(|i| {
        garble_and(
            hasher,
            4 + i as u64,
            &first[i * 2].0,
            &first[i * 2 + 1].0,
            &delta,
        )
    });
    #[cfg(feature = "aes-simd")]
    let first: [[(WirePair, HalfGateTable); 2]; 2] = core::array::from_fn(|i| {
        let wire = i * 4;
        let gate = i * 2;
        garble_and_two(
            hasher,
            [gate as u64, gate as u64 + 1],
            [
                (&xnor[wire], &xnor[wire + 1]),
                (&xnor[wire + 2], &xnor[wire + 3]),
            ],
            &delta,
        )
    });
    #[cfg(feature = "aes-simd")]
    let second = garble_and_two(
        hasher,
        [4, 5],
        [
            (&first[0][0].0, &first[0][1].0),
            (&first[1][0].0, &first[1][1].0),
        ],
        &delta,
    );
    let (output, final_table) = garble_and(hasher, 6, &second[0].0, &second[1].0, &delta);
    #[cfg(not(feature = "aes-simd"))]
    let tables = [
        first[0].1,
        first[1].1,
        first[2].1,
        first[3].1,
        second[0].1,
        second[1].1,
        final_table,
    ];
    #[cfg(feature = "aes-simd")]
    let tables = [
        first[0][0].1,
        first[0][1].1,
        first[1][0].1,
        first[1][1].1,
        second[0].1,
        second[1].1,
        final_table,
    ];
    Ok((
        AliceQueryState {
            delta,
            alice_inputs,
            bob_inputs,
            output: OutputSecret::from_pair(output),
        },
        Equality8Garbling {
            alice_labels,
            tables,
        },
    ))
}

/// Borrowed gate-only evaluator for primitive benchmarking or an independently
/// owned protocol state. It does not select inputs or implement OT. Ordinary
/// single-query ownership is available through `BobQueryState::evaluate`.
pub fn evaluate_equality8(
    garbling: &Equality8Garbling,
    bob_labels: &[Label; 8],
    hasher: &GateHasher,
) -> Label {
    #[cfg(not(feature = "batched-aes"))]
    let xnor = Zeroizing::new(core::array::from_fn::<_, 8, _>(|i| {
        let xor = Zeroizing::new(evaluate_xor(
            hasher,
            &garbling.alice_labels[i],
            &bob_labels[i],
        ));
        evaluate_not(hasher, &xor)
    }));
    #[cfg(feature = "batched-aes")]
    let xnor = Zeroizing::new(core::array::from_fn::<_, 8, _>(|i| {
        evaluate_xnor(hasher, &garbling.alice_labels[i], &bob_labels[i])
    }));
    #[cfg(not(feature = "batched-aes"))]
    let first = Zeroizing::new(core::array::from_fn::<_, 4, _>(|i| {
        evaluate_and(
            hasher,
            i as u64,
            &xnor[i * 2],
            &xnor[i * 2 + 1],
            &garbling.tables[i],
        )
    }));
    #[cfg(not(feature = "batched-aes"))]
    let second = Zeroizing::new(core::array::from_fn::<_, 2, _>(|i| {
        evaluate_and(
            hasher,
            4 + i as u64,
            &first[i * 2],
            &first[i * 2 + 1],
            &garbling.tables[i + 4],
        )
    }));
    #[cfg(feature = "batched-aes")]
    let first = Zeroizing::new(core::array::from_fn::<_, 2, _>(|i| {
        let wire = i * 4;
        let gate = i * 2;
        evaluate_and_two(
            hasher,
            [gate as u64, gate as u64 + 1],
            [
                (&xnor[wire], &xnor[wire + 1]),
                (&xnor[wire + 2], &xnor[wire + 3]),
            ],
            [&garbling.tables[gate], &garbling.tables[gate + 1]],
        )
    }));
    #[cfg(feature = "batched-aes")]
    let second = Zeroizing::new(evaluate_and_two(
        hasher,
        [4, 5],
        [(&first[0][0], &first[0][1]), (&first[1][0], &first[1][1])],
        [&garbling.tables[4], &garbling.tables[5]],
    ));
    evaluate_and(hasher, 6, &second[0], &second[1], &garbling.tables[6])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input_pairs(seed: u64) -> (Delta, WirePair, WirePair) {
        let mut prg = Prg::new([0x6d; 32], &[0x23; 32], seed, Purpose::Garbling);
        let mut bytes = [0; 16];
        prg.fill(&mut bytes).unwrap();
        bytes[0] |= 1;
        let delta = Delta::from_label(bytes).unwrap();
        prg.fill(&mut bytes).unwrap();
        let a = WirePair::from_zero(bytes, &delta);
        prg.fill(&mut bytes).unwrap();
        let b = WirePair::from_zero(bytes, &delta);
        bytes.zeroize();
        (delta, a, b)
    }

    #[test]
    fn free_xor_and_not_all_boolean_inputs() {
        let hasher = GateHasher::new();
        for seed in 0..64 {
            let (delta, a, b) = input_pairs(seed);
            let xor = free_xor(&hasher, &a, &b, &delta);
            let not = free_not(&hasher, &a);
            for abit in [false, true] {
                assert_eq!(evaluate_not(&hasher, &a.active(abit)), not.active(!abit));
                for bbit in [false, true] {
                    assert_eq!(
                        evaluate_xor(&hasher, &a.active(abit), &b.active(bbit)),
                        xor.active(abit ^ bbit),
                    );
                }
            }
        }
    }

    #[test]
    fn fused_xnor_matches_separate_xor_not_bytes_and_truth_table() {
        let hasher = GateHasher::new();
        for seed in 0..256 {
            let (delta, a, b) = input_pairs(seed);
            let xor = free_xor(&hasher, &a, &b, &delta);
            let reference = free_not(&hasher, &xor);
            let fused = free_xnor(&hasher, &a, &b, &delta);
            for value in [false, true] {
                assert_eq!(fused.active(value), reference.active(value));
            }
            for abit in [false, true] {
                for bbit in [false, true] {
                    let output = evaluate_xnor(&hasher, &a.active(abit), &b.active(bbit));
                    assert_eq!(output, fused.active(abit == bbit));
                    assert_eq!(
                        output,
                        evaluate_not(
                            &hasher,
                            &evaluate_xor(&hasher, &a.active(abit), &b.active(bbit))
                        ),
                    );
                }
            }
        }
    }

    #[test]
    fn half_gates_all_boolean_inputs_and_large_gate_ids() {
        let hasher = GateHasher::new();
        for seed in 0..256 {
            let (delta, a, b) = input_pairs(seed);
            for gate in [0, 1, 7, (u64::MAX / 2) + 1, u64::MAX] {
                let (output, table) = garble_and(&hasher, gate, &a, &b, &delta);
                assert_eq!(HalfGateTable::from_bytes(&table.to_bytes()), table);
                for abit in [false, true] {
                    for bbit in [false, true] {
                        assert_eq!(
                            evaluate_and(&hasher, gate, &a.active(abit), &b.active(bbit), &table),
                            output.active(abit & bbit),
                            "seed={seed} gate={gate} a={abit} b={bbit}",
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn paired_evaluation_matches_single_gates_and_truth_table() {
        let hasher = GateHasher::new();
        for seed in 0..64 {
            let (delta, a, b) = input_pairs(seed);
            for gates in [[0, 1], [7, 3], [(u64::MAX / 2) + 1, u64::MAX]] {
                let (left, left_table) = garble_and(&hasher, gates[0], &a, &b, &delta);
                let (right, right_table) = garble_and(&hasher, gates[1], &b, &a, &delta);
                for choices in 0..16u8 {
                    let bits = core::array::from_fn::<_, 4, _>(|i| (choices >> i) & 1 != 0);
                    let labels = Zeroizing::new([
                        a.active(bits[0]),
                        b.active(bits[1]),
                        b.active(bits[2]),
                        a.active(bits[3]),
                    ]);
                    let paired = Zeroizing::new(evaluate_and_two(
                        &hasher,
                        gates,
                        [(&labels[0], &labels[1]), (&labels[2], &labels[3])],
                        [&left_table, &right_table],
                    ));
                    assert_eq!(paired[0], left.active(bits[0] & bits[1]));
                    assert_eq!(paired[1], right.active(bits[2] & bits[3]));
                    for i in 0..2 {
                        assert_eq!(
                            paired[i],
                            evaluate_and(
                                &hasher,
                                gates[i],
                                &labels[i * 2],
                                &labels[i * 2 + 1],
                                [&left_table, &right_table][i],
                            ),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn paired_garbling_matches_single_gates_and_truth_table() {
        let hasher = GateHasher::new();
        for seed in 0..64 {
            let (delta, a, b) = input_pairs(seed);
            for gates in [[0, 1], [7, 3], [(u64::MAX / 2) + 1, u64::MAX]] {
                let inputs = [(&a, &b), (&b, &a)];
                let paired = garble_and_two(&hasher, gates, inputs, &delta);
                for i in 0..2 {
                    let (a, b) = inputs[i];
                    let (reference, table) = garble_and(&hasher, gates[i], a, b, &delta);
                    assert_eq!(paired[i].1, table);
                    for value in [false, true] {
                        assert_eq!(paired[i].0.active(value), reference.active(value));
                    }
                    for abit in [false, true] {
                        for bbit in [false, true] {
                            assert_eq!(
                                evaluate_and(
                                    &hasher,
                                    gates[i],
                                    &a.active(abit),
                                    &b.active(bbit),
                                    &paired[i].1,
                                ),
                                paired[i].0.active(abit & bbit),
                            );
                        }
                    }
                }
            }
        }
    }

    #[cfg(feature = "instrumentation")]
    #[test]
    fn paired_garbling_counts_two_ands_and_eight_hashes() {
        let hasher = GateHasher::new();
        let (delta, a, b) = input_pairs(0);
        let _outputs = garble_and_two(&hasher, [0, u64::MAX], [(&a, &b), (&b, &a)], &delta);
        assert_eq!(
            hasher.counts(),
            crate::StructuralCounts {
                hashes: 8,
                ands: 2,
                xors: 0,
                nots: 0
            },
        );
    }

    #[test]
    fn independent_openssl_half_gate_vectors() {
        fn unhex(s: &str) -> Label {
            assert_eq!(s.len(), 32);
            core::array::from_fn(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap())
        }
        let hasher = GateHasher::new();
        let fixture = include_str!("../fixtures/half-gate-vectors.tsv");
        let mut rows = 0;
        for line in fixture.lines().skip(1) {
            let fields: std::vec::Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 9);
            let gate = fields[1].parse::<u64>().unwrap();
            let delta = Delta::from_label(unhex(fields[4])).unwrap();
            let a = WirePair::from_zero(unhex(fields[2]), &delta);
            let b = WirePair::from_zero(unhex(fields[3]), &delta);
            let (output, table) = garble_and(&hasher, gate, &a, &b, &delta);
            assert_eq!(table.tg, unhex(fields[5]), "{}", fields[0]);
            assert_eq!(table.te, unhex(fields[6]), "{}", fields[0]);
            assert_eq!(output.active(false), unhex(fields[7]), "{}", fields[0]);
            assert_eq!(output.active(true), unhex(fields[8]), "{}", fields[0]);
            for abit in [false, true] {
                for bbit in [false, true] {
                    let expected = unhex(fields[if abit & bbit { 8 } else { 7 }]);
                    assert_eq!(
                        evaluate_and(&hasher, gate, &a.active(abit), &b.active(bbit), &table),
                        expected,
                        "{} a={abit} b={bbit}",
                        fields[0],
                    );
                }
            }
            rows += 1;
        }
        assert_eq!(rows, 8);
    }

    #[test]
    fn equality_all_65536_pairs_with_fresh_garblings() {
        let hasher = GateHasher::new();
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                // Every pair gets a distinct PRG query, not one reused circuit.
                let query = (u64::from(a) << 8) | u64::from(b);
                let (alice, garbling) =
                    prepare_equality8([0xa7; 32], &[0x93; 32], query, a, &hasher).unwrap();
                let selected =
                    core::array::from_fn(|i| alice.bob_inputs()[i].active((b >> i) & 1 != 0));
                let output = BobQueryState::new(garbling, selected).evaluate(&hasher);
                assert_eq!(alice.decode(&output), Ok(a == b), "a={a} b={b}");
            }
        }
    }

    #[test]
    fn cached_session_preparation_matches_cold_garblings_and_private_pairs() {
        let hasher = GateHasher::new();
        for seed in [[0; 32], [0xff; 32], [0xa7; 32]] {
            let session = [0x93; 32];
            let cached = PrgSession::new(seed, &session);
            for query in [0, 1, 255, 256, u64::from(u32::MAX), 1 << 63, u64::MAX] {
                for a in [0u8, 1, 0x55, 0x80, 0xff] {
                    for b in [a, a ^ 1, a ^ 0x80] {
                        // Identical domains are intentional here: one cold and
                        // one cached oracle must produce identical garblings.
                        let (cold, cold_garbling) =
                            prepare_equality8(seed, &session, query, a, &hasher).unwrap();
                        let (prepared, prepared_garbling) =
                            prepare_equality8_with_session(&cached, query, a, &hasher).unwrap();
                        assert_eq!(prepared_garbling.alice_labels, cold_garbling.alice_labels);
                        assert_eq!(prepared_garbling.tables, cold_garbling.tables);
                        for bit in 0..8 {
                            for value in [false, true] {
                                assert_eq!(
                                    prepared.alice_inputs()[bit].active(value),
                                    cold.alice_inputs()[bit].active(value),
                                );
                                assert_eq!(
                                    prepared.bob_inputs()[bit].active(value),
                                    cold.bob_inputs()[bit].active(value),
                                );
                            }
                        }
                        let cold_selected = core::array::from_fn(|i| {
                            cold.bob_inputs()[i].active((b >> i) & 1 != 0)
                        });
                        let prepared_selected = core::array::from_fn(|i| {
                            prepared.bob_inputs()[i].active((b >> i) & 1 != 0)
                        });
                        let cold_output =
                            BobQueryState::new(cold_garbling, cold_selected).evaluate(&hasher);
                        let prepared_output =
                            BobQueryState::new(prepared_garbling, prepared_selected)
                                .evaluate(&hasher);
                        assert_eq!(prepared_output, cold_output);
                        assert_eq!(cold.decode(&cold_output), Ok(a == b));
                        assert_eq!(prepared.decode(&prepared_output), Ok(a == b));
                    }
                }
            }
        }
    }

    #[test]
    fn malformed_output_rejects_and_both_valid_labels_decode() {
        let hasher = GateHasher::new();
        for seed in 0..64 {
            let (delta, a, b) = input_pairs(seed);
            let (output, _) = garble_and(&hasher, 0, &a, &b, &delta);
            let secret = OutputSecret::from_pair(output);
            assert_eq!(secret.decode(&secret.zero), Ok(false));
            assert_eq!(secret.decode(&secret.one), Ok(true));
            let mut invalid = secret.zero;
            invalid[1] ^= 0x80;
            if invalid == secret.one {
                invalid[2] ^= 1;
            }
            assert_eq!(secret.decode(&invalid), Err(Error::InvalidOutput));
        }
        let ambiguous = OutputSecret {
            zero: [0; 16],
            one: [0; 16],
        };
        assert_eq!(ambiguous.decode(&[0; 16]), Err(Error::InvalidOutput));
    }

    #[test]
    fn fresh_query_changes_garbling_and_fixture_has_exact_tables() {
        let hasher = GateHasher::new();
        let (alice0, garbling0) = prepare_equality8([1; 32], &[2; 32], 0, 0x53, &hasher).unwrap();
        let (alice1, garbling1) = prepare_equality8([1; 32], &[2; 32], 1, 0x53, &hasher).unwrap();
        assert_ne!(garbling0.alice_labels, garbling1.alice_labels);
        assert_ne!(garbling0.tables, garbling1.tables);
        assert_ne!(
            alice0.bob_inputs()[0].active(false),
            alice1.bob_inputs()[0].active(false)
        );
        assert_eq!(core::mem::size_of::<HalfGateTable>(), 32);
        assert_eq!(core::mem::size_of::<Equality8Garbling>(), 8 * 16 + 7 * 32);
    }

    #[test]
    fn all_party_secret_owners_have_drop_wiping() {
        fn requires_zeroize_drop<T: ZeroizeOnDrop>() {}
        requires_zeroize_drop::<AliceQueryState>();
        requires_zeroize_drop::<BobQueryState>();
        requires_zeroize_drop::<OutputSecret>();
    }

    #[cfg(feature = "instrumentation")]
    #[test]
    fn structural_counts_separate_garbler_and_evaluator() {
        use crate::StructuralCounts;
        let hasher = GateHasher::new();
        let (alice, garbling) = prepare_equality8([1; 32], &[2; 32], 3, 0xa5, &hasher).unwrap();
        assert_eq!(
            hasher.counts(),
            StructuralCounts {
                hashes: 28,
                xors: 8,
                nots: 8,
                ands: 7
            }
        );
        let selected = core::array::from_fn(|i| alice.bob_inputs()[i].active((0xa5 >> i) & 1 != 0));
        hasher.reset_counts();
        let output = BobQueryState::new(garbling, selected).evaluate(&hasher);
        assert_eq!(
            hasher.counts(),
            StructuralCounts {
                hashes: 14,
                xors: 8,
                nots: 8,
                ands: 7
            }
        );
        assert_eq!(alice.decode(&output), Ok(true));
    }
}
