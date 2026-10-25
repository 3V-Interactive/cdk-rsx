use anyhow::{Result, bail, ensure};
use std::collections::BTreeMap;
use wasm_encoder::{
    self as enc, Instruction as I,
    reencode::{Reencode, RoundtripReencoder},
};
use wasmparser::{FunctionBody, Operator as O};

#[derive(Clone, Copy)]
struct Locals {
    addr: u32,
    n: u32,
    other: u32,
    i32v: u32,
    i32n: u32,
    i64v: u32,
    f32v: u32,
    f64v: u32,
    v128v: u32,
}
#[derive(Clone, Copy)]
enum Value {
    I32,
    I64,
    F32,
    F64,
    V128,
}
impl Locals {
    fn val(self, v: Value) -> u32 {
        match v {
            Value::I32 => self.i32v,
            Value::I64 => self.i64v,
            Value::F32 => self.f32v,
            Value::F64 => self.f64v,
            Value::V128 => self.v128v,
        }
    }
}

pub fn body(
    body: FunctionBody<'_>,
    params: usize,
    touch: u32,
    imported: u32,
    host: &BTreeMap<u32, u32>,
    counts: &mut BTreeMap<String, u64>,
) -> Result<enc::Function> {
    let mut locals = Vec::new();
    let mut total = params as u32;
    for x in body.get_locals_reader()? {
        let (n, t) = x?;
        total = total
            .checked_add(n)
            .ok_or_else(|| anyhow::anyhow!("locals overflow"))?;
        locals.push((n, RoundtripReencoder.val_type(t)?));
    }
    let l = Locals {
        addr: total,
        n: total + 1,
        other: total + 2,
        i32v: total + 3,
        i32n: total + 4,
        i64v: total + 5,
        f32v: total + 6,
        f64v: total + 7,
        v128v: total + 8,
    };
    locals.extend([
        (3, enc::ValType::I64),
        (2, enc::ValType::I32),
        (1, enc::ValType::I64),
        (1, enc::ValType::F32),
        (1, enc::ValType::F64),
        (1, enc::ValType::V128),
    ]);
    let mut f = enc::Function::new(locals);
    let mut ops = body.get_operators_reader()?;
    while !ops.eof() {
        let op = ops.read()?;
        let encoded = RoundtripReencoder.instruction(op.clone())?;
        let effect = memory(&op);
        if let Some((arg, width, value, write, lane)) = effect {
            ensure!(arg.memory == 0, "multiple memories unsupported");
            *counts
                .entry(format!("{op:?}").split([' ', '{']).next().unwrap().into())
                .or_default() += 1;
            let val = l.val(value);
            if write || lane {
                f.instruction(&I::LocalSet(val));
            }
            f.instruction(&I::LocalTee(l.addr));
            if write || lane {
                f.instruction(&I::LocalGet(val));
            }
            f.instruction(&encoded);
            if !write {
                f.instruction(&I::LocalSet(val));
            }
            touch_fixed(&mut f, touch, l.addr, arg.offset, width, write);
            if !write {
                f.instruction(&I::LocalGet(val));
            }
        } else {
            match op {
                O::Call { function_index } | O::ReturnCall { function_index }
                    if host.contains_key(&function_index) =>
                {
                    let mapped = host[&function_index];
                    f.instruction(&if matches!(op, O::ReturnCall { .. }) {
                        I::ReturnCall(mapped)
                    } else {
                        I::Call(mapped)
                    });
                }
                O::MemoryCopy { dst_mem, src_mem } => {
                    ensure!(
                        dst_mem == 0 && src_mem == 0,
                        "multiple memories unsupported"
                    );
                    f.instruction(&I::LocalSet(l.n))
                        .instruction(&I::LocalSet(l.other))
                        .instruction(&I::LocalSet(l.addr));
                    f.instruction(&I::LocalGet(l.addr))
                        .instruction(&I::LocalGet(l.other))
                        .instruction(&I::LocalGet(l.n))
                        .instruction(&encoded);
                    touch_range(&mut f, touch, l.other, l.n, false);
                    touch_range(&mut f, touch, l.addr, l.n, true);
                    *counts.entry("MemoryCopy".into()).or_default() += 1;
                }
                O::MemoryFill { mem } => {
                    ensure!(mem == 0, "multiple memories unsupported");
                    f.instruction(&I::LocalSet(l.n))
                        .instruction(&I::LocalSet(l.i32v))
                        .instruction(&I::LocalSet(l.addr));
                    f.instruction(&I::LocalGet(l.addr))
                        .instruction(&I::LocalGet(l.i32v))
                        .instruction(&I::LocalGet(l.n))
                        .instruction(&encoded);
                    touch_range(&mut f, touch, l.addr, l.n, true);
                    *counts.entry("MemoryFill".into()).or_default() += 1;
                }
                O::MemoryInit { mem, .. } => {
                    ensure!(mem == 0, "multiple memories unsupported");
                    // memory64 init keeps passive-data offset AND length i32.
                    f.instruction(&I::LocalSet(l.i32n))
                        .instruction(&I::LocalSet(l.i32v))
                        .instruction(&I::LocalSet(l.addr));
                    f.instruction(&I::LocalGet(l.addr))
                        .instruction(&I::LocalGet(l.i32v))
                        .instruction(&I::LocalGet(l.i32n))
                        .instruction(&encoded);
                    f.instruction(&I::LocalGet(l.i32n))
                        .instruction(&I::I64ExtendI32U)
                        .instruction(&I::LocalSet(l.n));
                    touch_range(&mut f, touch, l.addr, l.n, true);
                    *counts.entry("MemoryInit".into()).or_default() += 1;
                }
                O::MemoryGrow { mem } | O::MemorySize { mem } => {
                    ensure!(mem == 0, "multiple memories unsupported");
                    f.instruction(&encoded);
                    *counts
                        .entry(
                            if matches!(op, O::MemoryGrow { .. }) {
                                "MemoryGrow"
                            } else {
                                "MemorySize"
                            }
                            .into(),
                        )
                        .or_default() += 1;
                }
                O::RefFunc { function_index } if function_index < imported => {
                    bail!("imported ref.func target bypasses host instrumentation")
                }
                O::TableSet { .. }
                | O::TableInit { .. }
                | O::TableCopy { .. }
                | O::TableFill { .. }
                | O::TableGrow { .. } => {
                    bail!("mutable table targets cannot be qualified for callback entry coverage")
                }
                _ => {
                    f.instruction(&encoded);
                }
            }
        }
    }
    Ok(f)
}
fn touch_fixed(f: &mut enc::Function, touch: u32, addr: u32, offset: u64, width: u64, write: bool) {
    f.instruction(&I::I32Const(0))
        .instruction(&I::LocalGet(addr));
    if offset != 0 {
        f.instruction(&I::I64Const(offset as i64))
            .instruction(&I::I64Add);
    }
    f.instruction(&I::I64Const(width as i64))
        .instruction(&I::I32Const(write as i32))
        .instruction(&I::Call(touch));
}
fn touch_range(f: &mut enc::Function, touch: u32, addr: u32, n: u32, write: bool) {
    f.instruction(&I::I32Const(0))
        .instruction(&I::LocalGet(addr))
        .instruction(&I::LocalGet(n))
        .instruction(&I::I32Const(write as i32))
        .instruction(&I::Call(touch));
}

fn memory(op: &O<'_>) -> Option<(wasmparser::MemArg, u64, Value, bool, bool)> {
    use Value::*;
    let (arg, n, v, w, lane) = match *op {
        O::I32Load { memarg } => (memarg, 4, I32, false, false),
        O::I64Load { memarg } => (memarg, 8, I64, false, false),
        O::F32Load { memarg } => (memarg, 4, F32, false, false),
        O::F64Load { memarg } => (memarg, 8, F64, false, false),
        O::I32Load8S { memarg } | O::I32Load8U { memarg } => (memarg, 1, I32, false, false),
        O::I32Load16S { memarg } | O::I32Load16U { memarg } => (memarg, 2, I32, false, false),
        O::I64Load8S { memarg } | O::I64Load8U { memarg } => (memarg, 1, I64, false, false),
        O::I64Load16S { memarg } | O::I64Load16U { memarg } => (memarg, 2, I64, false, false),
        O::I64Load32S { memarg } | O::I64Load32U { memarg } => (memarg, 4, I64, false, false),
        O::I32Store { memarg } => (memarg, 4, I32, true, false),
        O::I64Store { memarg } => (memarg, 8, I64, true, false),
        O::F32Store { memarg } => (memarg, 4, F32, true, false),
        O::F64Store { memarg } => (memarg, 8, F64, true, false),
        O::I32Store8 { memarg } => (memarg, 1, I32, true, false),
        O::I32Store16 { memarg } => (memarg, 2, I32, true, false),
        O::I64Store8 { memarg } => (memarg, 1, I64, true, false),
        O::I64Store16 { memarg } => (memarg, 2, I64, true, false),
        O::I64Store32 { memarg } => (memarg, 4, I64, true, false),
        O::V128Load { memarg } => (memarg, 16, V128, false, false),
        O::V128Store { memarg } => (memarg, 16, V128, true, false),
        O::V128Load8x8S { memarg }
        | O::V128Load8x8U { memarg }
        | O::V128Load16x4S { memarg }
        | O::V128Load16x4U { memarg }
        | O::V128Load32x2S { memarg }
        | O::V128Load32x2U { memarg } => (memarg, 8, V128, false, false),
        O::V128Load8Splat { memarg } => (memarg, 1, V128, false, false),
        O::V128Load16Splat { memarg } => (memarg, 2, V128, false, false),
        O::V128Load32Splat { memarg } | O::V128Load32Zero { memarg } => {
            (memarg, 4, V128, false, false)
        }
        O::V128Load64Splat { memarg } | O::V128Load64Zero { memarg } => {
            (memarg, 8, V128, false, false)
        }
        O::V128Load8Lane { memarg, .. } => (memarg, 1, V128, false, true),
        O::V128Load16Lane { memarg, .. } => (memarg, 2, V128, false, true),
        O::V128Load32Lane { memarg, .. } => (memarg, 4, V128, false, true),
        O::V128Load64Lane { memarg, .. } => (memarg, 8, V128, false, true),
        O::V128Store8Lane { memarg, .. } => (memarg, 1, V128, true, true),
        O::V128Store16Lane { memarg, .. } => (memarg, 2, V128, true, true),
        O::V128Store32Lane { memarg, .. } => (memarg, 4, V128, true, true),
        O::V128Store64Lane { memarg, .. } => (memarg, 8, V128, true, true),
        _ => return None,
    };
    Some((arg, n, v, w, lane))
}
