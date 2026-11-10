//! Raw wasm64 diagnostic. No Rust allocator, SDK, graph or collection machinery.
use wasm_encoder::{self as w, Instruction as I};
pub const PAGE: u64 = 65_536;
pub const CHUNK: u64 = 16 * 1024 * 1024;
pub const INITIAL: u64 = 0x0101_0101_0101_0101;
const SIZE: u32 = 0;
const PREPARED: u32 = 1;
const PERF: u32 = 2;
const REPLY_AT: i64 = 128;

fn ops(f: &mut w::Function, instructions: impl IntoIterator<Item = I<'static>>) {
    for op in instructions {
        f.instruction(&op);
    }
}
fn mem(offset: u64) -> w::MemArg {
    w::MemArg {
        offset,
        align: 0,
        memory_index: 0,
    }
}
fn require(f: &mut w::Function) {
    ops(
        f,
        [
            I::I32Eqz,
            I::If(w::BlockType::Empty),
            I::Unreachable,
            I::End,
        ],
    );
}
fn counter(f: &mut w::Function) {
    ops(f, [I::I32Const(0), I::Call(PERF)]);
}
fn observe(f: &mut w::Function, base: u32) {
    counter(f);
    ops(
        f,
        [
            I::GlobalSet(base + 2),
            I::GlobalGet(base),
            I::GlobalGet(base + 2),
            I::I64Add,
            I::GlobalSet(base),
            I::GlobalGet(base + 1),
            I::I64Const(1),
            I::I64Add,
            I::GlobalSet(base + 1),
        ],
    );
}
const CURSOR: u32 = 11;
const INPUT_END: u32 = 12;
const READ_U64: u32 = 10;
const WRITE_U64: u32 = 11;
fn arguments(f: &mut w::Function, count: usize) {
    ops(f, [I::Call(0), I::I64Const((count * 10) as i64), I::I64LeU]);
    require(f);
    ops(
        f,
        [
            I::I64Const(512),
            I::Call(0),
            I::I64Add,
            I::GlobalSet(INPUT_END),
            I::I64Const(512),
            I::I64Const(0),
            I::Call(0),
            I::Call(1),
            I::I64Const(512),
            I::GlobalSet(CURSOR),
        ],
    );
    for index in 0..count {
        ops(
            f,
            [
                I::I64Const(0),
                I::Call(READ_U64),
                I::I64Store(mem((index * 8) as u64)),
            ],
        );
    }
    ops(f, [I::GlobalGet(CURSOR), I::GlobalGet(INPUT_END), I::I64Eq]);
    require(f);
}
fn read_u64() -> w::Function {
    // Native Wire/Postcard unsigned LEB128, bounded to at most ten bytes.
    let mut f = w::Function::new([(2, w::ValType::I64)]);
    f.instruction(&I::Block(w::BlockType::Empty));
    for shift in (0..=63).step_by(7) {
        ops(
            &mut f,
            [I::GlobalGet(CURSOR), I::GlobalGet(INPUT_END), I::I64LtU],
        );
        require(&mut f);
        ops(
            &mut f,
            [
                I::GlobalGet(CURSOR),
                I::I64Load8U(mem(0)),
                I::LocalSet(1),
                I::GlobalGet(CURSOR),
                I::I64Const(1),
                I::I64Add,
                I::GlobalSet(CURSOR),
            ],
        );
        if shift == 63 {
            ops(&mut f, [I::LocalGet(1), I::I64Const(1), I::I64LeU]);
            require(&mut f);
        }
        ops(
            &mut f,
            [
                I::LocalGet(0),
                I::LocalGet(1),
                I::I64Const(127),
                I::I64And,
                I::I64Const(shift),
                I::I64Shl,
                I::I64Or,
                I::LocalSet(0),
                I::LocalGet(1),
                I::I64Const(128),
                I::I64LtU,
                I::BrIf(0),
            ],
        );
    }
    ops(&mut f, [I::Unreachable, I::End, I::LocalGet(0), I::End]);
    f
}
fn write_u64() -> w::Function {
    let mut f = w::Function::new([(1, w::ValType::I64)]);
    ops(
        &mut f,
        [
            I::Loop(w::BlockType::Empty),
            I::LocalGet(0),
            I::I64Const(127),
            I::I64And,
            I::LocalSet(1),
            I::LocalGet(0),
            I::I64Const(7),
            I::I64ShrU,
            I::LocalTee(0),
            I::I64Eqz,
            I::I32Eqz,
            I::If(w::BlockType::Empty),
            I::LocalGet(1),
            I::I64Const(128),
            I::I64Or,
            I::LocalSet(1),
            I::End,
            I::GlobalGet(CURSOR),
            I::LocalGet(1),
            I::I64Store8(mem(0)),
            I::GlobalGet(CURSOR),
            I::I64Const(1),
            I::I64Add,
            I::GlobalSet(CURSOR),
            I::LocalGet(0),
            I::I64Eqz,
            I::I32Eqz,
            I::BrIf(0),
            I::End,
            I::End,
        ],
    );
    f
}
enum Value {
    Local(u32),
    Global(u32),
}
fn reply(f: &mut w::Function, values: &[Value]) {
    ops(f, [I::I64Const(REPLY_AT), I::GlobalSet(CURSOR)]);
    for value in values {
        f.instruction(&match *value {
            Value::Local(n) => I::LocalGet(n),
            Value::Global(n) => I::GlobalGet(n),
        });
        f.instruction(&I::Call(WRITE_U64));
    }
    ops(
        f,
        [
            I::I64Const(REPLY_AT),
            I::GlobalGet(CURSOR),
            I::I64Const(REPLY_AT),
            I::I64Sub,
            I::Call(3),
            I::Call(4),
        ],
    );
}
fn configure() -> w::Function {
    let mut f = w::Function::new([(1, w::ValType::I64)]);
    arguments(&mut f, 1);
    ops(
        &mut f,
        [
            I::I64Const(0),
            I::I64Load(mem(0)),
            I::LocalSet(0),
            I::GlobalGet(SIZE),
            I::I64Eqz,
        ],
    );
    require(&mut f);
    ops(&mut f, [I::LocalGet(0), I::I64Const(0), I::I64GtU]);
    require(&mut f);
    ops(
        &mut f,
        [
            I::LocalGet(0),
            I::I64Const(2 * 1024 * 1024 * 1024),
            I::I64LeU,
        ],
    );
    require(&mut f);
    ops(
        &mut f,
        [
            I::LocalGet(0),
            I::I64Const(PAGE as i64 - 1),
            I::I64And,
            I::I64Eqz,
        ],
    );
    require(&mut f);
    ops(
        &mut f,
        [
            I::LocalGet(0),
            I::I64Const(16),
            I::I64ShrU,
            I::I64Const(1),
            I::I64Add,
            I::MemorySize(0),
            I::I64Sub,
            I::MemoryGrow(0),
            I::I64Const(-1),
            I::I64Ne,
        ],
    );
    require(&mut f);
    ops(&mut f, [I::LocalGet(0), I::GlobalSet(SIZE)]);
    reply(&mut f, &[]);
    observe(&mut f, 2);
    f.instruction(&I::End);
    f
}
fn populate() -> w::Function {
    let mut f = w::Function::new([(1, w::ValType::I64)]);
    ops(
        &mut f,
        [I::GlobalGet(SIZE), I::GlobalGet(PREPARED), I::I64GtU],
    );
    require(&mut f);
    ops(
        &mut f,
        [
            I::GlobalGet(SIZE),
            I::GlobalGet(PREPARED),
            I::I64Sub,
            I::LocalSet(0),
            I::LocalGet(0),
            I::I64Const(CHUNK as i64),
            I::I64GtU,
            I::If(w::BlockType::Empty),
            I::I64Const(CHUNK as i64),
            I::LocalSet(0),
            I::End,
            I::I64Const(PAGE as i64),
            I::GlobalGet(PREPARED),
            I::I64Add,
            I::I32Const(1),
            I::LocalGet(0),
            I::MemoryFill(0),
            I::GlobalGet(PREPARED),
            I::LocalGet(0),
            I::I64Add,
            I::GlobalSet(PREPARED),
        ],
    );
    reply(&mut f, &[Value::Global(PREPARED)]);
    observe(&mut f, 2);
    f.instruction(&I::End);
    f
}
fn noop() -> w::Function {
    let mut f = w::Function::new([]);
    reply(&mut f, &[]);
    observe(&mut f, 8);
    f.instruction(&I::End);
    f
}
fn is(f: &mut w::Function, n: i64) {
    ops(f, [I::LocalGet(0), I::I64Const(n), I::I64Eq]);
}
fn either(f: &mut w::Function, a: i64, b: i64) {
    is(f, a);
    is(f, b);
    f.instruction(&I::I32Or);
}
fn measure() -> w::Function {
    // opcode,index,iterations,i,selected,checksum,start,end,words,extra
    let mut f = w::Function::new([(10, w::ValType::I64)]);
    arguments(&mut f, 2);
    ops(
        &mut f,
        [
            I::I64Const(0),
            I::I64Load(mem(0)),
            I::LocalSet(0),
            I::I64Const(0),
            I::I64Load(mem(8)),
            I::LocalSet(1),
            I::GlobalGet(SIZE),
            I::GlobalGet(PREPARED),
            I::I64Eq,
        ],
    );
    require(&mut f);
    ops(&mut f, [I::LocalGet(0), I::I64Const(9), I::I64LeU]);
    require(&mut f);
    ops(
        &mut f,
        [
            I::GlobalGet(SIZE),
            I::I64Const(3),
            I::I64ShrU,
            I::LocalSet(8),
            I::LocalGet(1),
            I::LocalGet(8),
            I::I64LtU,
        ],
    );
    require(&mut f);
    either(&mut f, 3, 7);
    ops(
        &mut f,
        [
            I::If(w::BlockType::Empty),
            I::I64Const(31),
            I::LocalSet(9),
            I::End,
        ],
    );
    is(&mut f, 9);
    ops(
        &mut f,
        [
            I::If(w::BlockType::Empty),
            I::I64Const(131071),
            I::LocalSet(9),
            I::End,
        ],
    );
    ops(
        &mut f,
        [
            I::LocalGet(9),
            I::LocalGet(8),
            I::LocalGet(1),
            I::I64Sub,
            I::I64LtU,
        ],
    );
    require(&mut f);
    ops(&mut f, [I::I64Const(32), I::LocalSet(2)]);
    either(&mut f, 1, 5);
    ops(
        &mut f,
        [
            I::If(w::BlockType::Empty),
            I::I64Const(1),
            I::LocalSet(2),
            I::End,
        ],
    );
    is(&mut f, 0);
    ops(
        &mut f,
        [
            I::If(w::BlockType::Empty),
            I::I64Const(0),
            I::LocalSet(2),
            I::End,
        ],
    );
    is(&mut f, 9);
    ops(
        &mut f,
        [
            I::If(w::BlockType::Empty),
            I::I64Const(131072),
            I::LocalSet(2),
            I::End,
        ],
    );
    counter(&mut f);
    f.instruction(&I::LocalSet(6));
    ops(
        &mut f,
        [
            I::Block(w::BlockType::Empty),
            I::Loop(w::BlockType::Empty),
            I::LocalGet(3),
            I::LocalGet(2),
            I::I64GeU,
            I::BrIf(1),
            I::LocalGet(1),
            I::LocalSet(4),
        ],
    );
    either(&mut f, 3, 7);
    is(&mut f, 9);
    f.instruction(&I::I32Or);
    ops(
        &mut f,
        [
            I::If(w::BlockType::Empty),
            I::LocalGet(1),
            I::LocalGet(3),
            I::I64Add,
            I::LocalSet(4),
            I::End,
        ],
    );
    either(&mut f, 4, 8);
    ops(
        &mut f,
        [
            I::If(w::BlockType::Empty),
            I::LocalGet(3),
            I::LocalGet(8),
            I::I64Const(1),
            I::I64Sub,
            I::I64Mul,
            I::I64Const(31),
            I::I64DivU,
            I::LocalSet(4),
            I::End,
            I::LocalGet(4),
            I::I64Const(8),
            I::I64Mul,
            I::I64Const(PAGE as i64),
            I::I64Add,
            I::LocalSet(4),
            I::LocalGet(0),
            I::I64Const(5),
            I::I64GeU,
            I::LocalGet(0),
            I::I64Const(8),
            I::I64LeU,
            I::I32And,
            I::If(w::BlockType::Empty),
            I::LocalGet(4),
            I::I64Const(2),
            I::I64Store(mem(0)),
            I::End,
            I::LocalGet(5),
            I::LocalGet(4),
            I::I64Load(mem(0)),
            I::I64Add,
            I::LocalSet(5),
            I::LocalGet(3),
            I::I64Const(1),
            I::I64Add,
            I::LocalSet(3),
            I::Br(0),
            I::End,
            I::End,
        ],
    );
    counter(&mut f);
    f.instruction(&I::LocalSet(7));
    reply(&mut f, &[Value::Local(5), Value::Local(6), Value::Local(7)]);
    observe(&mut f, 5);
    f.instruction(&I::End);
    f
}
fn stats() -> w::Function {
    let mut f = w::Function::new([]);
    reply(&mut f, &(0..11).map(Value::Global).collect::<Vec<_>>());
    f.instruction(&I::End);
    f
}

pub fn wasm() -> Vec<u8> {
    let mut m = w::Module::new();
    let mut types = w::TypeSection::new();
    types.ty().function([], [w::ValType::I64]);
    types.ty().function([w::ValType::I64; 3], []);
    types.ty().function([w::ValType::I32], [w::ValType::I64]);
    types.ty().function([w::ValType::I64; 2], []);
    types.ty().function([], []);
    types.ty().function([w::ValType::I64], []);
    m.section(&types);
    let mut imports = w::ImportSection::new();
    for (name, ty) in [
        ("msg_arg_data_size", 0),
        ("msg_arg_data_copy", 1),
        ("performance_counter", 2),
        ("msg_reply_data_append", 3),
        ("msg_reply", 4),
    ] {
        imports.import("ic0", name, w::EntityType::Function(ty));
    }
    m.section(&imports);
    let mut functions = w::FunctionSection::new();
    for _ in 0..5 {
        functions.function(4);
    }
    functions.function(0);
    functions.function(5);
    m.section(&functions);
    let mut memories = w::MemorySection::new();
    memories.memory(w::MemoryType {
        minimum: 1,
        maximum: Some(98304),
        memory64: true,
        shared: false,
        page_size_log2: None,
    });
    m.section(&memories);
    let mut globals = w::GlobalSection::new();
    for _ in 0..13 {
        globals.global(
            w::GlobalType {
                val_type: w::ValType::I64,
                mutable: true,
                shared: false,
            },
            &w::ConstExpr::i64_const(0),
        );
    }
    m.section(&globals);
    let mut exports = w::ExportSection::new();
    exports.export("memory", w::ExportKind::Memory, 0);
    for (name, index) in [
        ("canister_update configure", 5),
        ("canister_update populate", 6),
        ("canister_update noop", 7),
        ("canister_update measure", 8),
        ("canister_query stats", 9),
        ("canister_query inspect", 8),
    ] {
        exports.export(name, w::ExportKind::Func, index);
    }
    for i in 0..11 {
        exports.export(&format!("__probe_global_{i}"), w::ExportKind::Global, i);
    }
    m.section(&exports);
    let mut code = w::CodeSection::new();
    for function in [
        configure(),
        populate(),
        noop(),
        measure(),
        stats(),
        read_u64(),
        write_u64(),
    ] {
        code.function(&function);
    }
    m.section(&code);
    let bytes = m.finish();
    wasmparser::Validator::new().validate_all(&bytes).unwrap();
    bytes
}

#[test]
fn valid_wasm64_with_one_nonzero_chunk_fill_outside_measurement() {
    use wasmparser::{Operator, Parser, Payload};
    let bytes = wasm();
    let mut fills = Vec::new();
    let mut bodies = 0;
    for p in Parser::new(0).parse_all(&bytes) {
        if let Payload::CodeSectionEntry(body) = p.unwrap() {
            fills.push(
                body.get_operators_reader()
                    .unwrap()
                    .into_iter()
                    .filter(|op| matches!(op, Ok(Operator::MemoryFill { .. })))
                    .count(),
            );
            bodies += 1;
        }
    }
    assert_eq!(bodies, 7);
    assert_eq!(fills, [0, 1, 0, 0, 0, 0, 0]);
}
