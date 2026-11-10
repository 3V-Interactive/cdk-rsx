//! Trusted generated program contracts. Public geometry compiles in build.rs;
//! the online runtime does not compile or register incoming programs.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InputLength,
    Workspace,
    ProgramMismatch,
    MaterialUnavailable,
    QueryPending,
    QueryConsumed,
    RequestUnavailable,
    BobLabelsUnavailable,
    OutputUnavailable,
    BufferLength,
    Frame,
    Crypto,
    InvalidOutput,
}

/// A public wall between integer grid vertices in 0..=16.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Wall {
    pub x1: u8,
    pub y1: u8,
    pub x2: u8,
    pub y2: u8,
}

/// A wire reference: `wire_index << 1 | inversion`.
/// Wire zero is false; inversion represents NOT without a table or hash.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Lit(pub u32);

impl Lit {
    pub const fn wire(self) -> usize {
        (self.0 >> 1) as usize
    }
    pub const fn inverted(self) -> bool {
        self.0 & 1 != 0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    Xor,
    And,
}

/// Output wires append in gate execution order after declared primary inputs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Gate {
    pub op: Op,
    pub a: Lit,
    pub b: Lit,
}

/// A build-time generated program. Counts, topological order and liveness are
/// checked by the compiler; this is not an untrusted bytecode format.
#[derive(Debug)]
pub struct Program {
    pub name: &'static str,
    pub walls: &'static [Wall],
    pub declared_alice_inputs: u16,
    pub declared_bob_inputs: u16,
    pub gates: &'static [Gate],
    pub output: Lit,
    pub wire_count: u32,
    pub and_count: u32,
    pub xor_count: u32,
    pub and_depth: u32,
    pub used_alice_inputs: &'static [u16],
    pub used_bob_inputs: &'static [u16],
    pub needs_constant: bool,
}

impl Program {
    pub const fn first_gate_wire(&self) -> usize {
        1 + self.declared_alice_inputs as usize + self.declared_bob_inputs as usize
    }

    /// Exact logical OT count after dead-input elimination.
    pub const fn logical_ot_count(&self) -> usize {
        self.used_bob_inputs.len()
    }

    pub const fn request_payload_bytes(&self) -> usize {
        self.used_alice_inputs.len() * 16
            + self.and_count as usize * 32
            + if self.needs_constant { 16 } else { 0 }
    }

    pub const fn request_frame_bytes(&self) -> usize {
        84 + self.request_payload_bytes()
    }

    /// PRG output bytes: one delta, then live Alice/Bob zero labels and an
    /// optional constant-false zero label. This never computes a visibility mask.
    pub const fn random_material_bytes(&self) -> usize {
        16 * (1
            + self.used_alice_inputs.len()
            + self.used_bob_inputs.len()
            + if self.needs_constant { 1 } else { 0 })
    }

    /// Public test/reference evaluator using caller-owned reusable scratch.
    /// Do not use its Boolean branches for private online evaluation.
    #[cfg(any(test, feature = "fixture-label-selection"))]
    pub fn evaluate_plain(
        &self,
        alice: PackedBits<'_>,
        bob: PackedBits<'_>,
        wires: &mut [bool],
    ) -> Result<bool, Error> {
        if alice.len() != self.declared_alice_inputs as usize
            || bob.len() != self.declared_bob_inputs as usize
        {
            return Err(Error::InputLength);
        }
        if wires.len() != self.wire_count as usize {
            return Err(Error::Workspace);
        }
        wires.fill(false);
        for index in 0..alice.len() {
            wires[1 + index] = alice.bit(index);
        }
        for index in 0..bob.len() {
            wires[1 + self.declared_alice_inputs as usize + index] = bob.bit(index);
        }
        for (index, gate) in self.gates.iter().enumerate() {
            let a = wires[gate.a.wire()] ^ gate.a.inverted();
            let b = wires[gate.b.wire()] ^ gate.b.inverted();
            wires[self.first_gate_wire() + index] = match gate.op {
                Op::Xor => a ^ b,
                Op::And => a & b,
            };
        }
        let output = wires[self.output.wire()] ^ self.output.inverted();
        wires.fill(false);
        Ok(output)
    }
}

/// Borrowed packed bits, least significant bit first in each byte.
/// Construction checks exact byte length and never allocates or copies input.
#[derive(Clone, Copy)]
pub struct PackedBits<'a> {
    bytes: &'a [u8],
    bit_len: usize,
}

impl<'a> PackedBits<'a> {
    pub fn new(bytes: &'a [u8], bit_len: usize) -> Result<Self, Error> {
        if bit_len.div_ceil(8) != bytes.len() {
            return Err(Error::InputLength);
        }
        Ok(Self { bytes, bit_len })
    }

    pub const fn from_byte(byte: &'a u8) -> Self {
        Self {
            bytes: core::slice::from_ref(byte),
            bit_len: 8,
        }
    }

    pub const fn len(self) -> usize {
        self.bit_len
    }
    pub const fn is_empty(self) -> bool {
        self.bit_len == 0
    }

    #[inline]
    pub(crate) fn bit(self, index: usize) -> bool {
        ((self.bytes[index / 8] >> (index % 8)) & 1) != 0
    }
}
