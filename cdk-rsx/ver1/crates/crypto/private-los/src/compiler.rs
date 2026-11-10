//! Build-only Boolean compiler. No compiler, hash-cons table, arithmetic on
//! private positions, or public-geometry preprocessing enters the online path.

use crate::program::{Gate, Lit, Op, Wall};
use std::collections::{HashMap, HashSet};
use std::fmt::{self, Write};

const FALSE: Lit = Lit(0);
const TRUE: Lit = Lit(1);
const ORIENTATION_BITS: usize = 10;

fn not(value: Lit) -> Lit {
    Lit(value.0 ^ 1)
}
fn wire(value: Lit) -> usize {
    (value.0 >> 1) as usize
}

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
struct Key {
    and: bool,
    a: u32,
    b: u32,
}

#[derive(Clone, Copy)]
struct Node {
    gate: Gate,
    depth: u32,
}

struct Builder {
    alice_inputs: u16,
    bob_inputs: u16,
    nodes: Vec<Node>,
    common: HashMap<Key, Lit>,
}

impl Builder {
    fn new(alice_inputs: u16, bob_inputs: u16) -> Self {
        Self {
            alice_inputs,
            bob_inputs,
            nodes: Vec::new(),
            common: HashMap::new(),
        }
    }

    fn first_gate(&self) -> usize {
        1 + usize::from(self.alice_inputs) + usize::from(self.bob_inputs)
    }

    fn alice(&self, index: u16) -> Lit {
        assert!(index < self.alice_inputs);
        Lit((1 + u32::from(index)) << 1)
    }

    fn bob(&self, index: u16) -> Lit {
        assert!(index < self.bob_inputs);
        Lit((1 + u32::from(self.alice_inputs) + u32::from(index)) << 1)
    }

    fn depth(&self, value: Lit) -> u32 {
        let index = wire(value);
        if index < self.first_gate() {
            0
        } else {
            self.nodes[index - self.first_gate()].depth
        }
    }

    fn intern(&mut self, op: Op, mut a: Lit, mut b: Lit) -> Lit {
        if a.0 > b.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let key = Key {
            and: matches!(op, Op::And),
            a: a.0,
            b: b.0,
        };
        if let Some(&existing) = self.common.get(&key) {
            return existing;
        }
        let result = Lit(u32::try_from(self.first_gate() + self.nodes.len()).unwrap() << 1);
        let depth = self.depth(a).max(self.depth(b)) + u32::from(matches!(op, Op::And));
        self.nodes.push(Node {
            gate: Gate { op, a, b },
            depth,
        });
        self.common.insert(key, result);
        result
    }

    fn xor(&mut self, a: Lit, b: Lit) -> Lit {
        // Normalize complemented edges before hash-consing XOR. Both a XOR b
        // and !a XOR !b therefore use the same underlying wire.
        let inversion = (a.0 ^ b.0) & 1;
        let a = Lit(a.0 & !1);
        let b = Lit(b.0 & !1);
        let result = if a == b {
            FALSE
        } else if a == FALSE {
            b
        } else if b == FALSE {
            a
        } else {
            self.intern(Op::Xor, a, b)
        };
        Lit(result.0 ^ inversion)
    }

    fn and(&mut self, a: Lit, b: Lit) -> Lit {
        if a == FALSE || b == FALSE || a == not(b) {
            FALSE
        } else if a == TRUE || a == b {
            b
        } else if b == TRUE {
            a
        } else {
            self.intern(Op::And, a, b)
        }
    }

    fn or(&mut self, a: Lit, b: Lit) -> Lit {
        not(self.and(not(a), not(b)))
    }

    fn majority(&mut self, a: Lit, b: Lit, c: Lit) -> Lit {
        if a == b || a == c {
            a
        } else if b == c {
            b
        } else if a == not(b) {
            c
        } else if a == not(c) {
            b
        } else if b == not(c) {
            a
        } else if a == FALSE {
            self.and(b, c)
        } else if b == FALSE {
            self.and(a, c)
        } else if c == FALSE {
            self.and(a, b)
        } else if a == TRUE {
            self.or(b, c)
        } else if b == TRUE {
            self.or(a, c)
        } else if c == TRUE {
            self.or(a, b)
        } else {
            // Majority = a XOR ((a XOR b) AND (a XOR c)): one AND.
            let ab = self.xor(a, b);
            let ac = self.xor(a, c);
            let product = self.and(ab, ac);
            self.xor(a, product)
        }
    }

    fn add_carry(&mut self, a: &[Lit], b: &[Lit], mut carry: Lit) -> Vec<Lit> {
        assert_eq!(a.len(), b.len());
        let width = a.len();
        let mut result = Vec::with_capacity(width);
        for (index, (&a, &b)) in a.iter().zip(b).enumerate() {
            let ab = self.xor(a, b);
            result.push(self.xor(ab, carry));
            if index + 1 != width {
                carry = self.majority(a, b, carry);
            }
        }
        result
    }

    fn add(&mut self, a: &[Lit], b: &[Lit]) -> Vec<Lit> {
        self.add_carry(a, b, FALSE)
    }

    fn sub(&mut self, a: &[Lit], b: &[Lit]) -> Vec<Lit> {
        let complemented: Vec<_> = b.iter().copied().map(not).collect();
        self.add_carry(a, &complemented, TRUE)
    }

    fn multiply_unsigned(&mut self, a: &[Lit], b: &[Lit]) -> Vec<Lit> {
        let width = a.len() + b.len();
        let mut columns = vec![Vec::new(); width];
        for (i, &a) in a.iter().enumerate() {
            for (j, &b) in b.iter().enumerate() {
                columns[i + j].push(self.and(a, b));
            }
        }
        let mut result = Vec::with_capacity(width);
        for column in 0..width {
            while columns[column].len() >= 3 {
                let a = columns[column].pop().unwrap();
                let b = columns[column].pop().unwrap();
                let c = columns[column].pop().unwrap();
                let ab = self.xor(a, b);
                let sum = self.xor(ab, c);
                columns[column].push(sum);
                if column + 1 < width {
                    let carry = self.majority(a, b, c);
                    columns[column + 1].push(carry);
                }
            }
            result.push(match columns[column].len() {
                0 => FALSE,
                1 => columns[column][0],
                2 => {
                    let a = columns[column][0];
                    let b = columns[column][1];
                    if column + 1 < width {
                        let carry = self.and(a, b);
                        columns[column + 1].push(carry);
                    }
                    self.xor(a, b)
                }
                _ => unreachable!(),
            });
        }
        result
    }

    fn scale_signed(&mut self, bits: &[Lit], coefficient: u8, width: usize) -> Vec<Lit> {
        let value = sign_extend(bits, width);
        let mut result = vec![FALSE; width];
        for shift in 0..8 {
            if (coefficient >> shift) & 1 != 0 {
                result = self.add(&result, &shift_left(&value, shift, width));
            }
        }
        result
    }

    fn less_than_constant(&mut self, bits: &[Lit], value: u8) -> Lit {
        assert!(u16::from(value) <= (1u16 << bits.len()));
        if u16::from(value) == (1u16 << bits.len()) {
            return TRUE;
        }
        let mut less = FALSE;
        for (index, &bit) in bits.iter().enumerate() {
            less = if (value >> index) & 1 == 0 {
                self.and(not(bit), less)
            } else {
                self.or(not(bit), less)
            };
        }
        less
    }

    /// Exact |a-b| <= 2^k for unsigned four-bit coordinates. The zero-extended
    /// subtraction is signed five bits in [-15,15]; no wrapped four-bit
    /// distance or intermediate sign is used.
    fn within_power_of_two(&mut self, a: &[Lit], b: &[Lit], k: usize) -> Lit {
        assert_eq!((a.len(), b.len()), (4, 4));
        assert!(k <= 2);
        let difference = self.sub(&zero_extend(a, 5), &zero_extend(b, 5));
        let sign = difference[4];
        let outside_boundary = if k == 0 {
            // The low bit permits 0 and +1; a negative value must end in 1.
            self.and(sign, not(difference[0]))
        } else {
            // Low subtraction bits are all zero iff the input residues are
            // equal. Reusing input XORs avoids computing an unused low sum.
            let low_differences: Vec<_> = a[..k]
                .iter()
                .zip(&b[..k])
                .map(|(&a, &b)| self.xor(a, b))
                .collect();
            let low_nonzero = self.any(&low_differences);
            let different = self.xor(difference[k], sign);
            let excludes_boundary = self.or(sign, low_nonzero);
            self.and(different, excludes_boundary)
        };
        // Bits above k must equal the sign. At bit k, matching the sign
        // permits [0,R-1] or [-R,-1]; the only extra value is +R, whose
        // lower bits must be zero. Balanced OR keeps the AND depth bounded.
        let mut violations = vec![outside_boundary];
        for &bit in &difference[k + 1..4] {
            violations.push(self.xor(bit, sign));
        }
        not(self.any(&violations))
    }

    fn any(&mut self, bits: &[Lit]) -> Lit {
        match bits.len() {
            0 => FALSE,
            1 => bits[0],
            _ => {
                let middle = bits.len() / 2;
                let left = self.any(&bits[..middle]);
                let right = self.any(&bits[middle..]);
                self.or(left, right)
            }
        }
    }

    fn finish(self, name: &str, walls: &[Wall], output: Lit) -> CompiledProgram {
        let first_gate = self.first_gate();
        let mut live = vec![false; first_gate + self.nodes.len()];
        let mut pending = vec![wire(output)];
        while let Some(index) = pending.pop() {
            if live[index] {
                continue;
            }
            live[index] = true;
            if index >= first_gate {
                let gate = self.nodes[index - first_gate].gate;
                pending.extend([wire(gate.a), wire(gate.b)]);
            }
        }
        let used_alice_inputs = (0..self.alice_inputs)
            .filter(|&index| live[1 + usize::from(index)])
            .collect();
        let used_bob_inputs = (0..self.bob_inputs)
            .filter(|&index| live[1 + usize::from(self.alice_inputs) + usize::from(index)])
            .collect();
        let and_depth = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(index, node)| live[first_gate + index] && matches!(node.gate.op, Op::And))
            .map(|(_, node)| node.depth)
            .max()
            .unwrap_or(0);
        let mut remap: Vec<_> = (0..first_gate).collect();
        remap.resize(live.len(), usize::MAX);
        let mut gates = Vec::new();
        let mut and_count = 0;
        let mut xor_count = 0;
        // Every AND at depth d depends only on depths < d. XORs at depth d
        // retain insertion order and follow those ANDs. Thus consecutive ANDs
        // at equal depth are independent and may use paired Half-Gates.
        for depth in 0..=and_depth {
            for and in [true, false] {
                for (index, node) in self.nodes.iter().enumerate() {
                    if !live[first_gate + index]
                        || node.depth != depth
                        || matches!(node.gate.op, Op::And) != and
                    {
                        continue;
                    }
                    let convert = |value: Lit| {
                        let mapped = remap[wire(value)];
                        assert_ne!(mapped, usize::MAX, "non-topological depth schedule");
                        Lit((u32::try_from(mapped).unwrap() << 1) | (value.0 & 1))
                    };
                    let gate = Gate {
                        op: node.gate.op,
                        a: convert(node.gate.a),
                        b: convert(node.gate.b),
                    };
                    remap[first_gate + index] = first_gate + gates.len();
                    gates.push(gate);
                    if and {
                        and_count += 1;
                    } else {
                        xor_count += 1;
                    }
                }
            }
        }
        let output = Lit((u32::try_from(remap[wire(output)]).unwrap() << 1) | (output.0 & 1));
        let program = CompiledProgram {
            name: name.to_owned(),
            walls: walls.to_vec(),
            alice_inputs: self.alice_inputs,
            bob_inputs: self.bob_inputs,
            wire_count: u32::try_from(first_gate + gates.len()).unwrap(),
            gates,
            output,
            and_count,
            xor_count,
            and_depth,
            used_alice_inputs,
            used_bob_inputs,
            needs_constant: live[0],
        };
        program.validate();
        program
    }
}

fn zero_extend(bits: &[Lit], width: usize) -> Vec<Lit> {
    assert!(bits.len() <= width);
    let mut result = bits.to_vec();
    result.resize(width, FALSE);
    result
}

fn sign_extend(bits: &[Lit], width: usize) -> Vec<Lit> {
    assert!(!bits.is_empty() && bits.len() <= width);
    let mut result = bits.to_vec();
    result.resize(width, *bits.last().unwrap());
    result
}

fn shift_left(bits: &[Lit], shift: usize, width: usize) -> Vec<Lit> {
    (0..width)
        .map(|index| {
            if index < shift {
                FALSE
            } else {
                bits.get(index - shift).copied().unwrap_or(FALSE)
            }
        })
        .collect()
}

/// Owned host representation; only static immutable slices are emitted.
pub struct CompiledProgram {
    pub name: String,
    pub walls: Vec<Wall>,
    pub alice_inputs: u16,
    pub bob_inputs: u16,
    pub gates: Vec<Gate>,
    pub output: Lit,
    pub wire_count: u32,
    pub and_count: u32,
    pub xor_count: u32,
    pub and_depth: u32,
    pub used_alice_inputs: Vec<u16>,
    pub used_bob_inputs: Vec<u16>,
    pub needs_constant: bool,
}

impl CompiledProgram {
    fn first_gate(&self) -> usize {
        1 + usize::from(self.alice_inputs) + usize::from(self.bob_inputs)
    }

    fn validate(&self) {
        let first_gate = self.first_gate();
        assert_eq!(self.wire_count as usize, first_gate + self.gates.len());
        let mut depth = vec![0; self.wire_count as usize];
        let mut last_schedule = (0, false);
        let mut and_count = 0;
        let mut xor_count = 0;
        for (index, gate) in self.gates.iter().enumerate() {
            let output = first_gate + index;
            assert!(wire(gate.a) < output && wire(gate.b) < output);
            let and = matches!(gate.op, Op::And);
            let level = depth[wire(gate.a)].max(depth[wire(gate.b)]) + u32::from(and);
            let schedule = (level, !and);
            assert!(schedule >= last_schedule);
            last_schedule = schedule;
            depth[output] = level;
            if and {
                and_count += 1;
            } else {
                xor_count += 1;
            }
        }
        assert_eq!(self.and_count, and_count);
        assert_eq!(self.xor_count, xor_count);
        assert!(wire(self.output) < self.wire_count as usize);
    }

    /// Pure Boolean clear evaluator, build/test only. Each u64 holds 64
    /// independent Boolean assignments; this makes exhaustive width checks
    /// inexpensive without exporting a plaintext private-input online API.
    pub fn evaluate_clear(&self, alice: &[u64], bob: &[u64], wires: &mut [u64]) -> u64 {
        assert_eq!(alice.len(), usize::from(self.alice_inputs));
        assert_eq!(bob.len(), usize::from(self.bob_inputs));
        assert_eq!(wires.len(), self.wire_count as usize);
        wires.fill(0);
        wires[1..1 + alice.len()].copy_from_slice(alice);
        wires[1 + alice.len()..self.first_gate()].copy_from_slice(bob);
        for (index, gate) in self.gates.iter().enumerate() {
            let a = wires[wire(gate.a)] ^ (0u64.wrapping_sub(u64::from(gate.a.0 & 1)));
            let b = wires[wire(gate.b)] ^ (0u64.wrapping_sub(u64::from(gate.b.0 & 1)));
            wires[self.first_gate() + index] = match gate.op {
                Op::Xor => a ^ b,
                Op::And => a & b,
            };
        }
        wires[wire(self.output)] ^ (0u64.wrapping_sub(u64::from(self.output.0 & 1)))
    }

    pub fn emit_rust(&self, symbol: &str, walls_expression: &str, out: &mut String) -> fmt::Result {
        writeln!(out, "static {symbol}_GATES: &[Gate] = &[")?;
        for gate in &self.gates {
            writeln!(
                out,
                "Gate {{ op: Op::{:?}, a: Lit({}), b: Lit({}) }},",
                gate.op, gate.a.0, gate.b.0
            )?;
        }
        writeln!(out, "];\npub static {symbol}: Program = Program {{")?;
        writeln!(out, "name: {:?}, walls: {walls_expression},", self.name)?;
        writeln!(
            out,
            "declared_alice_inputs: {}, declared_bob_inputs: {},",
            self.alice_inputs, self.bob_inputs
        )?;
        writeln!(
            out,
            "gates: {symbol}_GATES, output: Lit({}), wire_count: {},",
            self.output.0, self.wire_count
        )?;
        writeln!(
            out,
            "and_count: {}, xor_count: {}, and_depth: {},",
            self.and_count, self.xor_count, self.and_depth
        )?;
        writeln!(
            out,
            "used_alice_inputs: &{:?}, used_bob_inputs: &{:?},",
            self.used_alice_inputs, self.used_bob_inputs
        )?;
        writeln!(out, "needs_constant: {},\n}};", self.needs_constant)
    }
}

/// Check every corner of the six-variable public/private coordinate box.
/// Reduced orientation is affine in each coordinate separately, so its extrema
/// occur at these corners. Exact range is [-480,480], fitting signed ten bits.
/// Products are unsigned eight bits [0,225], their difference signed nine bits;
/// dx/dy are signed five bits and shared T is signed ten bits.
pub fn verify_geometry_widths() {
    let mut orientation_range = (i64::MAX, i64::MIN);
    let mut t_range = (i64::MAX, i64::MIN);
    for ax in [0i64, 15] {
        for ay in [0i64, 15] {
            for bx in [0i64, 15] {
                for by in [0i64, 15] {
                    let dx = bx - ax;
                    let dy = by - ay;
                    assert!((-15..=15).contains(&dx) && (-15..=15).contains(&dy));
                    let a_by = ax * by;
                    let b_ay = bx * ay;
                    assert!((0..=225).contains(&a_by) && (0..=225).contains(&b_ay));
                    let determinant = a_by - b_ay;
                    assert!((-225..=225).contains(&determinant));
                    let t = 2 * determinant + dy - dx;
                    t_range = (t_range.0.min(t), t_range.1.max(t));
                    for k in [0i64, 16] {
                        for l in [0i64, 16] {
                            let orientation = t + 2 * dx * l - 2 * dy * k;
                            orientation_range = (
                                orientation_range.0.min(orientation),
                                orientation_range.1.max(orientation),
                            );
                        }
                    }
                }
            }
        }
    }
    assert_eq!(t_range, (-480, 480));
    assert_eq!(orientation_range, (-480, 480));
    assert!(-480 >= -(1 << (ORIENTATION_BITS - 1)) && 480 < (1 << (ORIENTATION_BITS - 1)));
}

pub fn compile_los(name: &str, walls: &[Wall]) -> CompiledProgram {
    compile_los_with_width(name, walls, ORIENTATION_BITS)
}

/// The 12-bit build-only reference keeps the conservative independent-term
/// bound of +/-1440. Production uses ten-bit modular additions/multiplications:
/// no intermediate sign is inspected, and the final exact value fits ten bits.
pub fn compile_los_with_width(name: &str, walls: &[Wall], width: usize) -> CompiledProgram {
    assert!(width == 10 || width == 12);
    let mut unique = HashSet::new();
    for wall in walls {
        assert!(
            [wall.x1, wall.y1, wall.x2, wall.y2]
                .iter()
                .all(|&v| v <= 16)
        );
        let a = (wall.x1, wall.y1);
        let b = (wall.x2, wall.y2);
        assert_ne!(a, b);
        assert!(a.0 == b.0 || a.1 == b.1, "only axis-aligned public walls");
        assert!(unique.insert((a.min(b), a.max(b))), "duplicate wall");
    }
    let mut builder = Builder::new(8, 8);
    if walls.is_empty() {
        return builder.finish(name, walls, TRUE);
    }
    let ax: Vec<_> = (0..4).map(|i| builder.alice(i)).collect();
    let ay: Vec<_> = (4..8).map(|i| builder.alice(i)).collect();
    let bx: Vec<_> = (0..4).map(|i| builder.bob(i)).collect();
    let by: Vec<_> = (4..8).map(|i| builder.bob(i)).collect();
    let dx = builder.sub(&zero_extend(&bx, 5), &zero_extend(&ax, 5));
    let dy = builder.sub(&zero_extend(&by, 5), &zero_extend(&ay, 5));
    let a_by = builder.multiply_unsigned(&ax, &by);
    let b_ay = builder.multiply_unsigned(&bx, &ay);
    // Zero extension is essential: products >=128 remain positive before the
    // signed nine-bit subtraction. Its sign then extends into shared T.
    let determinant = builder.sub(&zero_extend(&a_by, 9), &zero_extend(&b_ay, 9));
    let doubled = shift_left(&sign_extend(&determinant, width), 1, width);
    let with_dy = builder.add(&doubled, &sign_extend(&dy, width));
    let t = builder.sub(&with_dy, &sign_extend(&dx, width));
    let mut scaled_dx: HashMap<u8, Vec<Lit>> = HashMap::new();
    let mut base_x: HashMap<u8, Vec<Lit>> = HashMap::new();
    let mut orientations: HashMap<(u8, u8), Vec<Lit>> = HashMap::new();
    let mut intersections = Vec::with_capacity(walls.len());
    for wall in walls {
        let straddle = if wall.x1 == wall.x2 {
            let a_less = builder.less_than_constant(&ax, wall.x1);
            let b_less = builder.less_than_constant(&bx, wall.x1);
            builder.xor(a_less, b_less)
        } else {
            let a_less = builder.less_than_constant(&ay, wall.y1);
            let b_less = builder.less_than_constant(&by, wall.y1);
            builder.xor(a_less, b_less)
        };
        let mut ends = Vec::with_capacity(2);
        for (k, l) in [(wall.x1, wall.y1), (wall.x2, wall.y2)] {
            if !base_x.contains_key(&k) {
                let scaled_dy = builder.scale_signed(&dy, 2 * k, width);
                base_x.insert(k, builder.sub(&t, &scaled_dy));
            }
            if !scaled_dx.contains_key(&l) {
                scaled_dx.insert(l, builder.scale_signed(&dx, 2 * l, width));
            }
            if !orientations.contains_key(&(k, l)) {
                let value = builder.add(&base_x[&k], &scaled_dx[&l]);
                orientations.insert((k, l), value);
            }
            ends.push(orientations[&(k, l)].clone());
        }
        let opposite_signs = builder.xor(ends[0][width - 1], ends[1][width - 1]);
        let first_zero = not(builder.any(&ends[0]));
        let second_zero = not(builder.any(&ends[1]));
        let endpoint_touch = builder.or(first_zero, second_zero);
        let within_wall = builder.or(opposite_signs, endpoint_touch);
        intersections.push(builder.and(straddle, within_wall));
    }
    let blocked = builder.any(&intersections);
    builder.finish(name, walls, not(blocked))
}

pub fn compile_equality8() -> CompiledProgram {
    let mut builder = Builder::new(8, 8);
    let mut equalities: Vec<_> = (0..8)
        .map(|index| {
            let alice = builder.alice(index);
            let bob = builder.bob(index);
            not(builder.xor(alice, bob))
        })
        .collect();
    while equalities.len() > 1 {
        equalities = equalities
            .chunks_exact(2)
            .map(|pair| builder.and(pair[0], pair[1]))
            .collect();
    }
    builder.finish("equality8", &[], equalities[0])
}

/// Compile the closed axis-aligned square around Alice's position. Radius is
/// public build-time configuration, never a secret input or online lookup.
pub fn compile_proximity(radius: u8) -> CompiledProgram {
    let k = match radius {
        1 => 0,
        2 => 1,
        4 => 2,
        _ => panic!("proximity radius must be 1, 2 or 4"),
    };
    let mut builder = Builder::new(8, 8);
    let ax: Vec<_> = (0..4).map(|i| builder.alice(i)).collect();
    let ay: Vec<_> = (4..8).map(|i| builder.alice(i)).collect();
    let bx: Vec<_> = (0..4).map(|i| builder.bob(i)).collect();
    let by: Vec<_> = (4..8).map(|i| builder.bob(i)).collect();
    let within_x = builder.within_power_of_two(&ax, &bx, k);
    let within_y = builder.within_power_of_two(&ay, &by, k);
    let output = builder.and(within_x, within_y);
    builder.finish(
        &format!("private_proximity_2d/radius-{radius}"),
        &[],
        output,
    )
}

/// Exhaust all 65,536 packed position pairs against ordinary signed integer
/// subtraction and absolute value, independent of the Boolean range formula.
pub fn check_proximity(program: &CompiledProgram, radius: u8) {
    assert!(matches!(radius, 1 | 2 | 4));
    assert_eq!((program.alice_inputs, program.bob_inputs), (8, 8));
    assert!(program.walls.is_empty());
    let mut wires = vec![0; program.wire_count as usize];
    let low_patterns: [u64; 6] = std::array::from_fn(|bit| {
        (0..64).fold(0, |bits, lane| {
            bits | (u64::from((lane >> bit) & 1 != 0) << lane)
        })
    });
    for alice in 0..=255u8 {
        let alice_inputs: [u64; 8] =
            std::array::from_fn(|bit| 0u64.wrapping_sub(u64::from((alice >> bit) & 1 != 0)));
        let ax = i16::from(alice & 15);
        let ay = i16::from(alice >> 4);
        for bob_high in 0..4u8 {
            let bob_inputs: [u64; 8] = std::array::from_fn(|bit| {
                if bit < 6 {
                    low_patterns[bit]
                } else {
                    0u64.wrapping_sub(u64::from((bob_high >> (bit - 6)) & 1 != 0))
                }
            });
            let mut expected = 0u64;
            for lane in 0..64u8 {
                let bob = bob_high * 64 + lane;
                let bx = i16::from(bob & 15);
                let by = i16::from(bob >> 4);
                let close =
                    (ax - bx).abs() <= i16::from(radius) && (ay - by).abs() <= i16::from(radius);
                expected |= u64::from(close) << lane;
            }
            assert_eq!(
                program.evaluate_clear(&alice_inputs, &bob_inputs, &mut wires),
                expected,
                "integer proximity mismatch: {} Alice={alice}, Bob group={bob_high}",
                program.name
            );
        }
    }
}

/// Arbitrary Boolean selector comparator. Alice's 256 inputs are never
/// generated from geometry or a visibility mask by this crate.
pub fn compile_selector256() -> CompiledProgram {
    let mut builder = Builder::new(256, 8);
    let mut layer: Vec<_> = (0..256).map(|i| builder.alice(i)).collect();
    for bit in 0..8 {
        let select = builder.bob(bit);
        layer = layer
            .chunks_exact(2)
            .map(|pair| {
                let difference = builder.xor(pair[0], pair[1]);
                let selected_difference = builder.and(select, difference);
                builder.xor(pair[0], selected_difference)
            })
            .collect();
    }
    let result = builder.finish("synthetic-selector256", &[], layer[0]);
    assert_eq!(
        (result.and_count, result.xor_count, result.and_depth),
        (255, 510, 8)
    );
    result
}

/// Exhaust all 65,536 position pairs, 64 independent Boolean assignments at a
/// time, against the conservative 12-bit build-only compiler reference.
pub fn check_width_equivalence(optimized: &CompiledProgram, reference: &CompiledProgram) {
    assert_eq!((optimized.alice_inputs, optimized.bob_inputs), (8, 8));
    assert_eq!((reference.alice_inputs, reference.bob_inputs), (8, 8));
    assert_eq!(optimized.walls, reference.walls);
    let mut optimized_wires = vec![0; optimized.wire_count as usize];
    let mut reference_wires = vec![0; reference.wire_count as usize];
    let low_patterns: [u64; 6] = std::array::from_fn(|bit| {
        (0..64).fold(0, |bits, lane| {
            bits | (u64::from((lane >> bit) & 1 != 0) << lane)
        })
    });
    for alice in 0..256 {
        let alice_inputs: [u64; 8] =
            std::array::from_fn(|bit| 0u64.wrapping_sub(u64::from((alice >> bit) & 1 != 0)));
        for bob_high in 0..4 {
            let bob_inputs: [u64; 8] = std::array::from_fn(|bit| {
                if bit < 6 {
                    low_patterns[bit]
                } else {
                    0u64.wrapping_sub(u64::from((bob_high >> (bit - 6)) & 1 != 0))
                }
            });
            assert_eq!(
                optimized.evaluate_clear(&alice_inputs, &bob_inputs, &mut optimized_wires),
                reference.evaluate_clear(&alice_inputs, &bob_inputs, &mut reference_wires),
                "ten/twelve-bit mismatch: {} Alice={alice}, Bob group={bob_high}",
                optimized.name
            );
        }
    }
}
