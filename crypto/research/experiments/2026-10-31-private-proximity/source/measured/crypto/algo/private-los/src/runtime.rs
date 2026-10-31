//! Staged online execution. No entropy, allocation, geometry compilation or OT
//! occurs in the garbling/evaluation functions.

use alloc::{vec, vec::Vec};
use core::ops::Deref;
use gc::frame::{Direction, HEADER_BYTES, Header, MAX_PAYLOAD_BYTES, Phase};
use gc::{
    Delta, GateHasher, HalfGateTable, Label, PrgSession, Purpose, QueryId, WirePair, evaluate_and,
    evaluate_and_two, evaluate_xor, free_not, free_xor, garble_and, garble_and_two,
};
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

pub use crate::program::Error;
use crate::program::{Lit, Op, PackedBits, Program};

fn same_program(a: &'static Program, b: &'static Program) -> Result<(), Error> {
    if core::ptr::eq(a, b) {
        Ok(())
    } else {
        Err(Error::ProgramMismatch)
    }
}

/// Reusable private PRG-output buffer. `fill` refuses to overwrite unconsumed
/// material, and garbling consumes/wipes it even before online circuit work.
/// A caller must also avoid repeating query IDs under the same private seed.
#[must_use]
pub struct RandomMaterial {
    program: &'static Program,
    bytes: Vec<u8>,
    query: Option<QueryId>,
}

impl RandomMaterial {
    pub fn new(program: &'static Program) -> Self {
        Self {
            program,
            bytes: vec![0; program.random_material_bytes()],
            query: None,
        }
    }

    pub fn fill(&mut self, session: &PrgSession, query: QueryId) -> Result<(), Error> {
        if self.query.is_some() {
            return Err(Error::MaterialUnavailable);
        }
        self.bytes.as_mut_slice().zeroize();
        session
            .stream(query, Purpose::Garbling)
            .fill(&mut self.bytes)
            .map_err(|_| Error::Crypto)?;
        // Delta's permutation bit must differ between the two wire labels.
        self.bytes[0] |= 1;
        self.query = Some(query);
        Ok(())
    }

    pub fn is_ready(&self) -> bool {
        self.query.is_some()
    }

    fn clear(&mut self) {
        self.bytes.as_mut_slice().zeroize();
        self.query = None;
    }
}

impl Drop for RandomMaterial {
    fn drop(&mut self) {
        self.clear();
    }
}
impl ZeroizeOnDrop for RandomMaterial {}

/// Garbler scratch. Every pair is dropped/wiped at the end of a garbling;
/// storage capacity remains reusable. No raw label-pair accessor is exposed.
#[must_use]
pub struct AliceWorkspace {
    program: &'static Program,
    wires: Vec<Option<WirePair>>,
}

impl AliceWorkspace {
    pub fn new(program: &'static Program) -> Self {
        let mut wires = Vec::with_capacity(program.wire_count as usize);
        wires.resize_with(program.wire_count as usize, || None);
        Self { program, wires }
    }

    fn clear(&mut self) {
        for wire in &mut self.wires {
            *wire = None;
        }
    }
}

impl Drop for AliceWorkspace {
    fn drop(&mut self) {
        self.clear();
    }
}
impl ZeroizeOnDrop for AliceWorkspace {}

/// Evaluator scratch containing active labels only. Used storage is wiped at
/// the end of evaluation, while capacity remains reusable.
#[must_use]
pub struct BobWorkspace {
    program: &'static Program,
    wires: Vec<Label>,
}

impl BobWorkspace {
    pub fn new(program: &'static Program) -> Self {
        Self {
            program,
            wires: vec![[0; 16]; program.wire_count as usize],
        }
    }

    fn clear(&mut self) {
        self.wires.as_mut_slice().as_flattened_mut().zeroize();
    }
}

impl Drop for BobWorkspace {
    fn drop(&mut self) {
        self.clear();
    }
}
impl ZeroizeOnDrop for BobWorkspace {}

/// Garbler-only state retained until Alice recognizes Bob's output. It owns
/// exactly the live Bob pairs required by the external OT adapter and the
/// output map. Neither the delta nor the output map is evaluator data.
#[must_use]
pub struct AliceQuery {
    program: &'static Program,
    bob_pairs: Vec<WirePair>,
    output: Option<WirePair>,
}

impl AliceQuery {
    pub fn new(program: &'static Program) -> Self {
        Self {
            program,
            bob_pairs: Vec::with_capacity(program.used_bob_inputs.len()),
            output: None,
        }
    }

    pub fn is_pending(&self) -> bool {
        self.output.is_some()
    }

    /// Borrow exactly the live zero-based Bob input indices and their pairs.
    /// An actual OT sender consumes these pairs without learning Bob's choices.
    /// This boundary implements no OT operation or backend simulation.
    pub fn ot_sender_inputs(&self) -> Result<OtSenderInputs<'_>, Error> {
        if !self.is_pending() {
            return Err(Error::QueryConsumed);
        }
        Ok(OtSenderInputs {
            indices: self.program.used_bob_inputs,
            pairs: &self.bob_pairs,
        })
    }

    /// Recognize both full output labels in constant time, then consume the
    /// map even on rejection. The owner may subsequently hold a fresh query.
    pub fn decode(&mut self, output: &Label) -> Result<bool, Error> {
        let pair = self.output.as_ref().ok_or(Error::QueryConsumed)?;
        let zero = Zeroizing::new(pair.active(false));
        let one = Zeroizing::new(pair.active(true));
        let is_zero = zero.ct_eq(output);
        let is_one = one.ct_eq(output);
        // Drop the map in its retained slot rather than moving it out and
        // leaving a stale copy in the reusable Option payload.
        self.output = None;
        self.bob_pairs.clear();
        if bool::from(is_zero ^ is_one) {
            Ok(bool::from(is_one))
        } else {
            Err(Error::InvalidOutput)
        }
    }

    /// Local circuit fixture only: directly choose the active labels. This
    /// does not execute OT and must never be reported as a private protocol.
    #[cfg(feature = "fixture-label-selection")]
    pub fn fixture_select_bob(
        &self,
        bits: PackedBits<'_>,
        output: &mut BobLabels,
    ) -> Result<(), Error> {
        same_program(self.program, output.program)?;
        if !self.is_pending() {
            return Err(Error::QueryConsumed);
        }
        if bits.len() != self.program.declared_bob_inputs as usize {
            return Err(Error::InputLength);
        }
        output.clear();
        for (slot, (index, pair)) in output
            .labels
            .iter_mut()
            .zip(self.program.used_bob_inputs.iter().zip(&self.bob_pairs))
        {
            *slot = pair.active(bits.bit(*index as usize));
        }
        output.ready = true;
        Ok(())
    }

    fn clear(&mut self) {
        self.output = None;
        self.bob_pairs.clear();
    }
}

impl Drop for AliceQuery {
    fn drop(&mut self) {
        self.clear();
    }
}
impl ZeroizeOnDrop for AliceQuery {}

/// Borrowed sender boundary for an external OT implementation. The list has
/// no dead declared inputs: index `i` and pair `i` are one logical transfer.
pub struct OtSenderInputs<'a> {
    indices: &'a [u16],
    pairs: &'a [WirePair],
}

impl<'a> OtSenderInputs<'a> {
    pub fn input_indices(&self) -> &'a [u16] {
        self.indices
    }
    pub fn pairs(&self) -> &'a [WirePair] {
        self.pairs
    }
    pub fn len(&self) -> usize {
        self.pairs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}

/// Bob's OT-received active labels, one per live input in program order.
#[must_use]
pub struct BobLabels {
    program: &'static Program,
    labels: Vec<Label>,
    ready: bool,
}

impl BobLabels {
    pub fn new(program: &'static Program) -> Self {
        Self {
            program,
            labels: vec![[0; 16]; program.used_bob_inputs.len()],
            // Constant circuits correctly require no OT/backend call.
            ready: program.used_bob_inputs.is_empty(),
        }
    }

    /// Copy the exact active-label batch produced by an actual external OT
    /// receiver. Length mismatch rejects before changing the current labels.
    pub fn receive(&mut self, labels: &[Label]) -> Result<(), Error> {
        if labels.len() != self.labels.len() {
            return Err(Error::InputLength);
        }
        self.clear();
        self.labels.copy_from_slice(labels);
        self.ready = true;
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.labels.len()
    }
    pub fn is_empty(&self) -> bool {
        self.labels.is_empty()
    }
    pub fn as_labels(&self) -> &[Label] {
        &self.labels
    }

    fn clear(&mut self) {
        self.labels.as_mut_slice().as_flattened_mut().zeroize();
        self.ready = false;
    }
}

impl Drop for BobLabels {
    fn drop(&mut self) {
        self.clear();
    }
}
impl ZeroizeOnDrop for BobLabels {}

/// Bob-visible request. No delta, unselected pair or output mapping is stored.
#[must_use]
pub struct GarbledRequest {
    program: &'static Program,
    alice_labels: Vec<Label>,
    constant: Option<Label>,
    tables: Vec<HalfGateTable>,
    ready: bool,
}

impl GarbledRequest {
    pub fn new(program: &'static Program) -> Self {
        Self {
            program,
            alice_labels: vec![[0; 16]; program.used_alice_inputs.len()],
            constant: program.needs_constant.then_some([0; 16]),
            tables: vec![
                HalfGateTable {
                    tg: [0; 16],
                    te: [0; 16]
                };
                program.and_count as usize
            ],
            ready: false,
        }
    }

    pub fn alice_labels(&self) -> &[Label] {
        &self.alice_labels
    }
    pub fn tables(&self) -> &[HalfGateTable] {
        &self.tables
    }
    pub fn constant_label(&self) -> Option<&Label> {
        self.constant.as_ref()
    }
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    fn clear(&mut self) {
        self.alice_labels.as_mut_slice().as_flattened_mut().zeroize();
        if let Some(label) = self.constant.as_mut() {
            label.zeroize();
        }
        for table in &mut self.tables {
            table.tg.zeroize();
            table.te.zeroize();
        }
        self.ready = false;
    }
}

impl Drop for GarbledRequest {
    fn drop(&mut self) {
        self.clear();
    }
}
impl ZeroizeOnDrop for GarbledRequest {}

/// Single active output label, with no decoding metadata.
#[must_use]
pub struct OutputLabel {
    label: Label,
    ready: bool,
}

impl OutputLabel {
    pub const fn new() -> Self {
        Self {
            label: [0; 16],
            ready: false,
        }
    }
    pub fn as_label(&self) -> &Label {
        &self.label
    }
    pub fn is_ready(&self) -> bool {
        self.ready
    }
    fn clear(&mut self) {
        self.label.zeroize();
        self.ready = false;
    }
}

impl Default for OutputLabel {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for OutputLabel {
    fn drop(&mut self) {
        self.clear();
    }
}
impl ZeroizeOnDrop for OutputLabel {}

enum PairInput<'a> {
    Borrowed(&'a WirePair),
    Inverted(WirePair),
}
impl Deref for PairInput<'_> {
    type Target = WirePair;
    fn deref(&self) -> &WirePair {
        match self {
            Self::Borrowed(pair) => pair,
            Self::Inverted(pair) => pair,
        }
    }
}

fn pair_input<'a>(hasher: &GateHasher, wires: &'a [Option<WirePair>], lit: Lit) -> PairInput<'a> {
    let pair = wires[lit.wire()].as_ref().expect("generated live wire");
    if lit.inverted() {
        PairInput::Inverted(free_not(hasher, pair))
    } else {
        PairInput::Borrowed(pair)
    }
}

fn random_label(bytes: &[u8], index: &mut usize) -> Zeroizing<Label> {
    let label = bytes[*index..*index + 16]
        .try_into()
        .expect("compiled material length");
    *index += 16;
    Zeroizing::new(label)
}

/// Garble one query using only preallocated storage and previously filled
/// material. Wiping scratch and raw random bytes is part of this stage.
pub fn garble_into(
    program: &'static Program,
    hasher: &GateHasher,
    material: &mut RandomMaterial,
    alice: PackedBits<'_>,
    workspace: &mut AliceWorkspace,
    query: &mut AliceQuery,
    request: &mut GarbledRequest,
) -> Result<(), Error> {
    same_program(program, material.program)?;
    same_program(program, workspace.program)?;
    same_program(program, query.program)?;
    same_program(program, request.program)?;
    if alice.len() != program.declared_alice_inputs as usize {
        return Err(Error::InputLength);
    }
    if query.is_pending() {
        return Err(Error::QueryPending);
    }
    if material.query.take().is_none() {
        return Err(Error::MaterialUnavailable);
    }
    workspace.clear();
    request.clear();
    query.clear();
    let mut offset = 0;
    let delta = Delta::from_label(*random_label(&material.bytes, &mut offset))
        .map_err(|_| Error::Crypto)?;
    for (slot, index) in program.used_alice_inputs.iter().enumerate() {
        let zero = random_label(&material.bytes, &mut offset);
        let pair = WirePair::from_zero(*zero, &delta);
        request.alice_labels[slot] = pair.active(alice.bit(*index as usize));
        workspace.wires[1 + *index as usize] = Some(pair);
    }
    for index in program.used_bob_inputs {
        let zero = random_label(&material.bytes, &mut offset);
        workspace.wires[1 + program.declared_alice_inputs as usize + *index as usize] =
            Some(WirePair::from_zero(*zero, &delta));
    }
    if program.needs_constant {
        let zero = random_label(&material.bytes, &mut offset);
        let pair = WirePair::from_zero(*zero, &delta);
        request.constant = Some(pair.active(false));
        workspace.wires[0] = Some(pair);
    }
    debug_assert_eq!(offset, material.bytes.len());
    material.clear();

    let mut index = 0;
    let mut and_index = 0;
    while index < program.gates.len() {
        let gate = program.gates[index];
        let output_wire = program.first_gate_wire() + index;
        // Adjacent ANDs are paired only when the second cannot depend on the
        // first. The build compiler also schedules independent depth levels.
        let paired = gate.op == Op::And
            && program.gates.get(index + 1).is_some_and(|next| {
                next.op == Op::And && next.a.wire() < output_wire && next.b.wire() < output_wire
            });
        if paired {
            let next = program.gates[index + 1];
            let [(left, left_table), (right, right_table)] = {
                let a = pair_input(hasher, &workspace.wires, gate.a);
                let b = pair_input(hasher, &workspace.wires, gate.b);
                let c = pair_input(hasher, &workspace.wires, next.a);
                let d = pair_input(hasher, &workspace.wires, next.b);
                garble_and_two(
                    hasher,
                    [and_index as u64, and_index as u64 + 1],
                    [(&a, &b), (&c, &d)],
                    &delta,
                )
            };
            workspace.wires[output_wire] = Some(left);
            workspace.wires[output_wire + 1] = Some(right);
            request.tables[and_index] = left_table;
            request.tables[and_index + 1] = right_table;
            and_index += 2;
            index += 2;
        } else {
            let (output, table) = {
                let a = pair_input(hasher, &workspace.wires, gate.a);
                let b = pair_input(hasher, &workspace.wires, gate.b);
                match gate.op {
                    Op::Xor => (free_xor(hasher, &a, &b, &delta), None),
                    Op::And => {
                        let (pair, table) = garble_and(hasher, and_index as u64, &a, &b, &delta);
                        (pair, Some(table))
                    }
                }
            };
            workspace.wires[output_wire] = Some(output);
            if let Some(table) = table {
                request.tables[and_index] = table;
                and_index += 1;
            }
            index += 1;
        }
    }
    debug_assert_eq!(and_index, request.tables.len());
    let output = pair_input(hasher, &workspace.wires, program.output);
    let output_zero = Zeroizing::new(output.active(false));
    query.output = Some(WirePair::from_zero(*output_zero, &delta));
    drop(output);
    for index in program.used_bob_inputs {
        let wire = 1 + program.declared_alice_inputs as usize + *index as usize;
        let pair = workspace.wires[wire]
            .as_ref()
            .expect("generated live Bob wire");
        let zero = Zeroizing::new(pair.active(false));
        query.bob_pairs.push(WirePair::from_zero(*zero, &delta));
    }
    workspace.clear();
    request.ready = true;
    Ok(())
}

mod sealed {
    pub trait Sealed {}
}

/// Read-only request interface shared by owned garblings and borrowed exact
/// payload views. Implementations are sealed so length checks cannot be bypassed.
pub trait RequestSource: sealed::Sealed {
    #[doc(hidden)]
    fn program(&self) -> &'static Program;
    #[doc(hidden)]
    fn ready(&self) -> bool;
    #[doc(hidden)]
    fn alice_label(&self, index: usize) -> Label;
    #[doc(hidden)]
    fn constant(&self) -> Option<Label>;
    #[doc(hidden)]
    fn table(&self, index: usize) -> HalfGateTable;
}

impl sealed::Sealed for GarbledRequest {}
impl RequestSource for GarbledRequest {
    fn program(&self) -> &'static Program {
        self.program
    }
    fn ready(&self) -> bool {
        self.ready
    }
    fn alice_label(&self, index: usize) -> Label {
        self.alice_labels[index]
    }
    fn constant(&self) -> Option<Label> {
        self.constant
    }
    fn table(&self, index: usize) -> HalfGateTable {
        self.tables[index]
    }
}

/// A checked borrowed payload, with no allocation, descriptor registry or
/// garbler secrets. Payload order is Alice labels, constant (if live), tables.
pub struct RequestView<'a> {
    program: &'static Program,
    bytes: &'a [u8],
}

impl<'a> RequestView<'a> {
    pub fn parse(program: &'static Program, bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() != program.request_payload_bytes() || bytes.len() > MAX_PAYLOAD_BYTES {
            return Err(Error::BufferLength);
        }
        Ok(Self { program, bytes })
    }

    pub fn as_bytes(&self) -> &'a [u8] {
        self.bytes
    }
}

impl sealed::Sealed for RequestView<'_> {}
impl RequestSource for RequestView<'_> {
    fn program(&self) -> &'static Program {
        self.program
    }
    fn ready(&self) -> bool {
        true
    }
    fn alice_label(&self, index: usize) -> Label {
        self.bytes[index * 16..index * 16 + 16].try_into().unwrap()
    }
    fn constant(&self) -> Option<Label> {
        if self.program.needs_constant {
            let offset = self.program.used_alice_inputs.len() * 16;
            Some(self.bytes[offset..offset + 16].try_into().unwrap())
        } else {
            None
        }
    }
    fn table(&self, index: usize) -> HalfGateTable {
        let offset = self.program.used_alice_inputs.len() * 16
            + if self.program.needs_constant { 16 } else { 0 }
            + index * 32;
        HalfGateTable::from_bytes(self.bytes[offset..offset + 32].try_into().unwrap())
    }
}

/// Evaluate a garbling with active labels supplied by the external OT boundary.
/// No input-dependent branch, table lookup or geometry computation occurs.
/// Complemented literals preserve the active label; Alice alone swaps meanings.
pub fn evaluate_into(
    program: &'static Program,
    hasher: &GateHasher,
    request: &impl RequestSource,
    bob: &BobLabels,
    workspace: &mut BobWorkspace,
    output: &mut OutputLabel,
) -> Result<(), Error> {
    same_program(program, request.program())?;
    same_program(program, bob.program)?;
    same_program(program, workspace.program)?;
    if !request.ready() {
        return Err(Error::RequestUnavailable);
    }
    if !bob.ready {
        return Err(Error::BobLabelsUnavailable);
    }
    output.clear();
    workspace.clear();
    for (slot, index) in program.used_alice_inputs.iter().enumerate() {
        workspace.wires[1 + *index as usize] = request.alice_label(slot);
    }
    for (slot, index) in program.used_bob_inputs.iter().enumerate() {
        workspace.wires[1 + program.declared_alice_inputs as usize + *index as usize] =
            bob.labels[slot];
    }
    if let Some(constant) = request.constant() {
        workspace.wires[0] = constant;
    }
    let mut index = 0;
    let mut and_index = 0;
    while index < program.gates.len() {
        let gate = program.gates[index];
        let output_wire = program.first_gate_wire() + index;
        let paired = gate.op == Op::And
            && program.gates.get(index + 1).is_some_and(|next| {
                next.op == Op::And && next.a.wire() < output_wire && next.b.wire() < output_wire
            });
        if paired {
            let next = program.gates[index + 1];
            let tables = [request.table(and_index), request.table(and_index + 1)];
            let mut labels = evaluate_and_two(
                hasher,
                [and_index as u64, and_index as u64 + 1],
                [
                    (
                        &workspace.wires[gate.a.wire()],
                        &workspace.wires[gate.b.wire()],
                    ),
                    (
                        &workspace.wires[next.a.wire()],
                        &workspace.wires[next.b.wire()],
                    ),
                ],
                [&tables[0], &tables[1]],
            );
            workspace.wires[output_wire] = labels[0];
            workspace.wires[output_wire + 1] = labels[1];
            labels.zeroize();
            index += 2;
            and_index += 2;
        } else {
            let label = Zeroizing::new(match gate.op {
                Op::Xor => evaluate_xor(
                    hasher,
                    &workspace.wires[gate.a.wire()],
                    &workspace.wires[gate.b.wire()],
                ),
                Op::And => {
                    let table = request.table(and_index);
                    and_index += 1;
                    evaluate_and(
                        hasher,
                        and_index as u64 - 1,
                        &workspace.wires[gate.a.wire()],
                        &workspace.wires[gate.b.wire()],
                        &table,
                    )
                }
            });
            workspace.wires[output_wire] = *label;
            index += 1;
        }
    }
    debug_assert_eq!(and_index, program.and_count as usize);
    output.label = workspace.wires[program.output.wire()];
    output.ready = true;
    workspace.clear();
    Ok(())
}

/// Encode exactly the logical request, excluding the 84-byte public header.
pub fn encode_request_into(
    program: &'static Program,
    request: &GarbledRequest,
    bytes: &mut [u8],
) -> Result<(), Error> {
    same_program(program, request.program)?;
    if !request.ready {
        return Err(Error::RequestUnavailable);
    }
    if bytes.len() != program.request_payload_bytes() || bytes.len() > MAX_PAYLOAD_BYTES {
        return Err(Error::BufferLength);
    }
    let mut offset = 0;
    for label in &request.alice_labels {
        bytes[offset..offset + 16].copy_from_slice(label);
        offset += 16;
    }
    if let Some(label) = &request.constant {
        bytes[offset..offset + 16].copy_from_slice(label);
        offset += 16;
    }
    for table in &request.tables {
        bytes[offset..offset + 16].copy_from_slice(&table.tg);
        bytes[offset + 16..offset + 32].copy_from_slice(&table.te);
        offset += 32;
    }
    debug_assert_eq!(offset, bytes.len());
    Ok(())
}

fn check_header(
    header: &Header,
    phase: Phase,
    direction: Direction,
    length: usize,
) -> Result<(), Error> {
    if header.phase != phase
        || header.direction != direction
        || header.payload_length as usize != length
    {
        return Err(Error::Frame);
    }
    Ok(())
}

/// Framing is public routing only. The host must authenticate the complete
/// frame and bind its suite/session/query to this exact compiled program.
pub fn encode_request_frame_into(
    program: &'static Program,
    request: &GarbledRequest,
    header: &Header,
    bytes: &mut [u8],
) -> Result<(), Error> {
    check_header(
        header,
        Phase::GarbledInputs,
        Direction::AliceToBob,
        program.request_payload_bytes(),
    )?;
    if bytes.len() != program.request_frame_bytes() {
        return Err(Error::BufferLength);
    }
    let encoded = header.encode().map_err(|_| Error::Frame)?;
    // Check all fallible conditions before changing the caller's output.
    same_program(program, request.program)?;
    if !request.ready {
        return Err(Error::RequestUnavailable);
    }
    bytes[..HEADER_BYTES].copy_from_slice(&encoded);
    encode_request_into(program, request, &mut bytes[HEADER_BYTES..])
}

pub fn parse_request_frame<'a>(
    program: &'static Program,
    bytes: &'a [u8],
    expected: &Header,
) -> Result<RequestView<'a>, Error> {
    check_header(
        expected,
        Phase::GarbledInputs,
        Direction::AliceToBob,
        program.request_payload_bytes(),
    )?;
    let (header, payload) = Header::parse(bytes).map_err(|_| Error::Frame)?;
    header.expect(expected).map_err(|_| Error::Frame)?;
    RequestView::parse(program, payload)
}

pub fn encode_output_into(output: &OutputLabel, bytes: &mut [u8]) -> Result<(), Error> {
    if !output.ready {
        return Err(Error::OutputUnavailable);
    }
    if bytes.len() != 16 {
        return Err(Error::BufferLength);
    }
    bytes.copy_from_slice(output.as_label());
    Ok(())
}

pub fn parse_output(bytes: &[u8]) -> Result<&Label, Error> {
    bytes.try_into().map_err(|_| Error::BufferLength)
}

pub fn encode_output_frame_into(
    output: &OutputLabel,
    header: &Header,
    bytes: &mut [u8],
) -> Result<(), Error> {
    check_header(header, Phase::Output, Direction::BobToAlice, 16)?;
    if bytes.len() != HEADER_BYTES + 16 {
        return Err(Error::BufferLength);
    }
    let encoded = header.encode().map_err(|_| Error::Frame)?;
    if !output.ready {
        return Err(Error::OutputUnavailable);
    }
    bytes[..HEADER_BYTES].copy_from_slice(&encoded);
    encode_output_into(output, &mut bytes[HEADER_BYTES..])
}

pub fn parse_output_frame<'a>(bytes: &'a [u8], expected: &Header) -> Result<&'a Label, Error> {
    check_header(expected, Phase::Output, Direction::BobToAlice, 16)?;
    let (header, payload) = Header::parse(bytes).map_err(|_| Error::Frame)?;
    header.expect(expected).map_err(|_| Error::Frame)?;
    parse_output(payload)
}

#[cfg(all(test, feature = "fixture-label-selection"))]
mod tests {
    use super::*;
    use crate::{EQUALITY_8, MAP_0, MAP_4};

    struct Fixture {
        material: RandomMaterial,
        alice: AliceWorkspace,
        bob: BobWorkspace,
        query: AliceQuery,
        request: GarbledRequest,
        labels: BobLabels,
        output: OutputLabel,
    }

    impl Fixture {
        fn new(program: &'static Program) -> Self {
            Self {
                material: RandomMaterial::new(program),
                alice: AliceWorkspace::new(program),
                bob: BobWorkspace::new(program),
                query: AliceQuery::new(program),
                request: GarbledRequest::new(program),
                labels: BobLabels::new(program),
                output: OutputLabel::new(),
            }
        }

        fn garble(&mut self, program: &'static Program, hasher: &GateHasher, a: &u8) {
            garble_into(
                program,
                hasher,
                &mut self.material,
                PackedBits::from_byte(a),
                &mut self.alice,
                &mut self.query,
                &mut self.request,
            )
            .unwrap();
        }

        fn evaluate(&mut self, program: &'static Program, hasher: &GateHasher, b: &u8) {
            self.query
                .fixture_select_bob(PackedBits::from_byte(b), &mut self.labels)
                .unwrap();
            evaluate_into(
                program,
                hasher,
                &self.request,
                &self.labels,
                &mut self.bob,
                &mut self.output,
            )
            .unwrap();
        }
    }

    #[test]
    fn repeated_queries_reuse_buffers_and_wipe_all_scratch() {
        let program = &EQUALITY_8;
        let hasher = GateHasher::new();
        let session = PrgSession::new([0x71; 32], &[0xa5; 32]);
        let mut fixture = Fixture::new(program);
        let addresses = (
            fixture.material.bytes.as_ptr(),
            fixture.alice.wires.as_ptr(),
            fixture.bob.wires.as_ptr(),
            fixture.query.bob_pairs.as_ptr(),
            fixture.request.alice_labels.as_ptr(),
            fixture.request.tables.as_ptr(),
        );
        let mut previous = vec![0; program.request_payload_bytes()];
        for (id, (a, b)) in [(0u8, 0u8), (255, 255), (255, 0), (17, 17), (17, 18)]
            .into_iter()
            .enumerate()
        {
            fixture.material.fill(&session, id as u64).unwrap();
            fixture.garble(program, &hasher, &a);
            assert!(!fixture.material.is_ready());
            assert!(fixture.material.bytes.iter().all(|byte| *byte == 0));
            assert!(fixture.alice.wires.iter().all(Option::is_none));
            let sender = fixture.query.ot_sender_inputs().unwrap();
            assert_eq!(sender.input_indices(), program.used_bob_inputs);
            assert_eq!(sender.len(), program.logical_ot_count());
            fixture.evaluate(program, &hasher, &b);
            assert!(fixture.bob.wires.iter().all(|label| *label == [0; 16]));
            assert_eq!(fixture.query.decode(fixture.output.as_label()), Ok(a == b));
            assert!(!fixture.query.is_pending());
            assert!(fixture.query.bob_pairs.is_empty());
            let mut encoded = vec![0; program.request_payload_bytes()];
            encode_request_into(program, &fixture.request, &mut encoded).unwrap();
            if id != 0 {
                assert_ne!(encoded, previous);
            }
            previous.copy_from_slice(&encoded);
            assert_eq!(
                addresses,
                (
                    fixture.material.bytes.as_ptr(),
                    fixture.alice.wires.as_ptr(),
                    fixture.bob.wires.as_ptr(),
                    fixture.query.bob_pairs.as_ptr(),
                    fixture.request.alice_labels.as_ptr(),
                    fixture.request.tables.as_ptr(),
                )
            );
        }
        fixture.labels.clear();
        assert!(fixture.labels.labels.iter().all(|label| *label == [0; 16]));
        fixture.request.clear();
        assert!(
            fixture
                .request
                .alice_labels
                .iter()
                .all(|label| *label == [0; 16])
        );
        assert!(
            fixture
                .request
                .tables
                .iter()
                .all(|table| table.tg == [0; 16] && table.te == [0; 16])
        );
        fixture.output.clear();
        assert_eq!(fixture.output.as_label(), &[0; 16]);
    }

    #[test]
    fn random_material_and_output_maps_have_single_use_lifetimes() {
        let program = &EQUALITY_8;
        let session = PrgSession::new([1; 32], &[2; 32]);
        let hasher = GateHasher::new();
        let mut fixture = Fixture::new(program);
        fixture.material.fill(&session, 3).unwrap();
        assert_eq!(
            fixture.material.fill(&session, 4),
            Err(Error::MaterialUnavailable)
        );
        fixture.garble(program, &hasher, &9);
        fixture.evaluate(program, &hasher, &9);
        let mut invalid = *fixture.output.as_label();
        invalid[7] ^= 0x80;
        assert_eq!(fixture.query.decode(&invalid), Err(Error::InvalidOutput));
        assert_eq!(
            fixture.query.decode(fixture.output.as_label()),
            Err(Error::QueryConsumed)
        );
        assert_eq!(
            garble_into(
                program,
                &hasher,
                &mut fixture.material,
                PackedBits::from_byte(&9),
                &mut fixture.alice,
                &mut fixture.query,
                &mut fixture.request
            ),
            Err(Error::MaterialUnavailable)
        );
        fixture.material.fill(&session, 4).unwrap();
        fixture.garble(program, &hasher, &9);
        fixture.material.fill(&session, 5).unwrap();
        assert_eq!(
            garble_into(
                program,
                &hasher,
                &mut fixture.material,
                PackedBits::from_byte(&9),
                &mut fixture.alice,
                &mut fixture.query,
                &mut fixture.request
            ),
            Err(Error::QueryPending)
        );
        assert!(fixture.material.is_ready());
    }

    fn header(program: &'static Program, output: bool) -> Header {
        Header {
            suite_id: [0x31; 32],
            session_id: [0x52; 32],
            query_id: 7,
            phase: if output {
                Phase::Output
            } else {
                Phase::GarbledInputs
            },
            direction: if output {
                Direction::BobToAlice
            } else {
                Direction::AliceToBob
            },
            sequence: if output { 1 } else { 0 },
            payload_length: if output {
                16
            } else {
                program.request_payload_bytes() as u32
            },
        }
    }

    #[test]
    fn exact_framing_and_borrowed_evaluation_validate_route_and_lengths() {
        let program = &MAP_4;
        let session = PrgSession::new([3; 32], &[4; 32]);
        let hasher = GateHasher::new();
        let mut fixture = Fixture::new(program);
        fixture.material.fill(&session, 7).unwrap();
        fixture.garble(program, &hasher, &0x29);
        fixture.evaluate(program, &hasher, &0xc2);
        let owned_output = *fixture.output.as_label();
        let mut request_frame = vec![0; program.request_frame_bytes()];
        let request_header = header(program, false);
        encode_request_frame_into(
            program,
            &fixture.request,
            &request_header,
            &mut request_frame,
        )
        .unwrap();
        let view = parse_request_frame(program, &request_frame, &request_header).unwrap();
        assert_eq!(view.as_bytes().len(), program.request_payload_bytes());
        evaluate_into(
            program,
            &hasher,
            &view,
            &fixture.labels,
            &mut fixture.bob,
            &mut fixture.output,
        )
        .unwrap();
        assert_eq!(fixture.output.as_label(), &owned_output);
        let mut reply = vec![0; 100];
        let reply_header = header(program, true);
        encode_output_frame_into(&fixture.output, &reply_header, &mut reply).unwrap();
        let reply_label = parse_output_frame(&reply, &reply_header).unwrap();
        let mut clear = vec![false; program.wire_count as usize];
        let expected = program
            .evaluate_plain(
                PackedBits::from_byte(&0x29),
                PackedBits::from_byte(&0xc2),
                &mut clear,
            )
            .unwrap();
        assert_eq!(fixture.query.decode(reply_label), Ok(expected));
        for length in [0, 1, 83, request_frame.len() - 1] {
            assert!(
                parse_request_frame(program, &request_frame[..length], &request_header).is_err()
            );
        }
        let mut wrong = request_header;
        wrong.query_id += 1;
        assert!(parse_request_frame(program, &request_frame, &wrong).is_err());
        wrong = request_header;
        wrong.sequence += 1;
        assert!(parse_request_frame(program, &request_frame, &wrong).is_err());
        assert!(parse_output(&[0; 15]).is_err());
        assert!(RequestView::parse(program, &request_frame).is_err());
        let mut sentinel = vec![0xa5; program.request_frame_bytes()];
        wrong = request_header;
        wrong.direction = Direction::BobToAlice;
        assert!(
            encode_request_frame_into(program, &fixture.request, &wrong, &mut sentinel).is_err()
        );
        assert!(sentinel.iter().all(|byte| *byte == 0xa5));
    }

    #[test]
    fn constant_true_sends_one_active_label_and_needs_no_ot() {
        let program = &MAP_0;
        assert_eq!(program.declared_bob_inputs, 8);
        assert_eq!(program.logical_ot_count(), 0);
        assert_eq!(program.request_payload_bytes(), 16);
        assert_eq!(program.request_frame_bytes(), 100);
        let session = PrgSession::new([7; 32], &[8; 32]);
        let hasher = GateHasher::new();
        let mut fixture = Fixture::new(program);
        fixture.material.fill(&session, 1).unwrap();
        fixture.garble(program, &hasher, &0x35);
        assert!(fixture.request.alice_labels().is_empty());
        assert!(fixture.request.tables().is_empty());
        assert!(fixture.query.ot_sender_inputs().unwrap().is_empty());
        // No local selection helper or actual OT is required for a dead Bob input.
        evaluate_into(
            program,
            &hasher,
            &fixture.request,
            &fixture.labels,
            &mut fixture.bob,
            &mut fixture.output,
        )
        .unwrap();
        assert_eq!(
            fixture.request.constant_label(),
            Some(fixture.output.as_label())
        );
        assert_eq!(fixture.query.decode(fixture.output.as_label()), Ok(true));
    }

    #[test]
    fn owner_mismatch_does_not_consume_randomness() {
        let session = PrgSession::new([1; 32], &[2; 32]);
        let hasher = GateHasher::new();
        let mut fixture = Fixture::new(&EQUALITY_8);
        fixture.material.fill(&session, 0).unwrap();
        assert_eq!(
            garble_into(
                &MAP_4,
                &hasher,
                &mut fixture.material,
                PackedBits::from_byte(&0),
                &mut fixture.alice,
                &mut fixture.query,
                &mut fixture.request
            ),
            Err(Error::ProgramMismatch)
        );
        assert!(fixture.material.is_ready());
    }

    #[test]
    fn all_private_owners_have_drop_wiping_contracts() {
        fn wiping<T: ZeroizeOnDrop>() {}
        wiping::<RandomMaterial>();
        wiping::<AliceWorkspace>();
        wiping::<BobWorkspace>();
        wiping::<AliceQuery>();
        wiping::<BobLabels>();
        wiping::<GarbledRequest>();
        wiping::<OutputLabel>();
    }
}
