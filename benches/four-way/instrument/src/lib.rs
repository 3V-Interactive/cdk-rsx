//! Benchmark observer; it never changes the SDK or original function bodies.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use wasm_encoder::{self as enc, Encode, Instruction as I, Section};
use wasmparser::{BinaryReader, ExternalKind, Parser, Payload, TypeRef, ValType, Validator};

/// Observer response protocol is an explicit property of the control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseFormat {
    Wire,
    ReferenceCandid,
}
impl ResponseFormat {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "wire" => Ok(Self::Wire),
            "reference-candid" => Ok(Self::ReferenceCandid),
            _ => bail!("expected wire or reference-candid"),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Wire => "wire",
            Self::ReferenceCandid => "reference-candid",
        }
    }
}

/// Authoritative typed contract for the appended RSX observer.
pub type ObserverTotals = [u64; 6];
pub fn decode_totals(bytes: &[u8]) -> std::result::Result<ObserverTotals, cdk_rsx_wire::Error> {
    cdk_rsx_wire::decode(bytes, cdk_rsx_wire::DEFAULT_LIMITS)
}
pub fn observer_wire_interface() -> Value {
    use cdk_rsx_wire::{DEFAULT_LIMITS, Registry, WireType};
    let mut registry = Registry::default();
    let request = <()>::wire_type(&mut registry);
    let response = ObserverTotals::wire_type(&mut registry);
    json!({"format":"cdk-rsx-wire-v1", "encoding":"postcard", "constructor":null,
    "types":registry.types, "methods":[{
        "name":"benchmark_instruction_totals", "mode":"query", "request":request, "response":response,
        "requestBytes":DEFAULT_LIMITS.bytes,"responseBytes":DEFAULT_LIMITS.bytes,
        "requestAllocation":DEFAULT_LIMITS.allocation,"responseAllocation":DEFAULT_LIMITS.allocation,
        "requestNodes":DEFAULT_LIMITS.nodes,"responseNodes":DEFAULT_LIMITS.nodes,
        "requestDepth":DEFAULT_LIMITS.depth,"responseDepth":DEFAULT_LIMITS.depth
    }]})
}

pub const TOTALS: &str = "canister_query benchmark_instruction_totals";
pub const METHODS: [&str; 2] = [
    "canister_update measure",
    "canister_update benchmark_warmup",
];
const GLOBALS: [&str; 6] = [
    "__benchmark_measure_sum",
    "__benchmark_measure_count",
    "__benchmark_measure_last",
    "__benchmark_noop_sum",
    "__benchmark_noop_count",
    "__benchmark_noop_last",
];

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn section_payload(section: &impl Section) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    section.encode(&mut bytes);
    let mut reader = BinaryReader::new(&bytes, 0);
    let len = reader.read_var_u32()? as usize;
    let payload = &bytes[reader.original_position() as usize..];
    ensure!(payload.len() == len, "encoder section length mismatch");
    Ok(payload.to_vec())
}
fn vector(bytes: &[u8]) -> Result<(u32, &[u8])> {
    let mut reader = BinaryReader::new(bytes, 0);
    let count = reader.read_var_u32()?;
    Ok((count, &bytes[reader.original_position() as usize..]))
}
fn append(original: Option<&[u8]>, extra: &impl Section) -> Result<Vec<u8>> {
    let extra = section_payload(extra)?;
    let (n, tail) = vector(&extra)?;
    let (old, prefix) = match original {
        Some(bytes) => vector(bytes)?,
        None => (0, &[][..]),
    };
    let mut out = Vec::new();
    old.checked_add(n)
        .context("section count overflow")?
        .encode(&mut out);
    out.extend_from_slice(prefix);
    out.extend_from_slice(tail);
    Ok(out)
}

pub fn instrument(raw: &[u8], format: ResponseFormat) -> Result<(Vec<u8>, Value)> {
    instrument_methods(raw, &METHODS[..1], METHODS[1], format)
}

/// Aggregate complete generated wrappers into the same six benchmark counters.
/// Business exports share sum/count/last; the no-op has separate counters.
pub fn instrument_methods(
    raw: &[u8],
    measured: &[&str],
    noop: &str,
    format: ResponseFormat,
) -> Result<(Vec<u8>, Value)> {
    ensure!(
        !measured.is_empty(),
        "at least one measured export required"
    );
    let methods: Vec<_> = measured.iter().copied().chain([noop]).collect();
    for (i, name) in methods.iter().enumerate() {
        ensure!(
            !methods[..i].contains(name),
            "duplicate measured export: {name}"
        );
        ensure!(
            name.starts_with("canister_update "),
            "only update exports can be measured"
        );
    }
    Validator::new()
        .validate_all(raw)
        .context("invalid input Wasm")?;
    let mut sections = Vec::new();
    let mut types = Vec::new();
    let mut functions = Vec::new();
    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut global_count = 0;
    let mut memory64 = None;
    let mut bodies = Vec::new();
    for payload in Parser::new(0).parse_all(raw) {
        let payload = payload?;
        if let Some(section) = payload.as_section() {
            sections.push(section);
        }
        match payload {
            Payload::TypeSection(r) => types.extend(
                r.into_iter_err_on_gc_types()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::ImportSection(r) => {
                for import in r.into_imports() {
                    let import = import?;
                    let TypeRef::Func(ty) = import.ty else {
                        bail!("only function imports supported")
                    };
                    imports.push((import.module, import.name, ty));
                }
            }
            Payload::FunctionSection(r) => {
                functions.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?)
            }
            Payload::GlobalSection(r) => global_count = r.count(),
            Payload::ExportSection(r) => {
                exports.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?)
            }
            Payload::MemorySection(r) => {
                ensure!(r.count() == 1, "exactly one defined memory required");
                let memory = r.into_iter().next().unwrap()?;
                ensure!(
                    !memory.shared && memory.page_size_log2.is_none(),
                    "ordinary nonshared memory required"
                );
                memory64 = Some(memory.memory64);
            }
            Payload::CodeSectionEntry(body) => bodies.push(body.range()),
            _ => {}
        }
    }
    let memory64 = memory64.context("missing defined memory")?;
    let address_type = if memory64 { ValType::I64 } else { ValType::I32 };
    let import = |name: &str, params: &[ValType], results: &[ValType]| -> Result<u32> {
        let (index, (_, _, ty)) = imports
            .iter()
            .enumerate()
            .find(|(_, (module, field, _))| *module == "ic0" && *field == name)
            .with_context(|| format!("missing ic0.{name}"))?;
        let ty = &types[*ty as usize];
        ensure!(
            ty.params() == params && ty.results() == results,
            "wrong ic0.{name} signature"
        );
        Ok(index as u32)
    };
    let counter = import("performance_counter", &[ValType::I32], &[ValType::I64])?;
    let append_reply = import("msg_reply_data_append", &[address_type, address_type], &[])?;
    let reply = import("msg_reply", &[], &[])?;
    ensure!(
        !exports
            .iter()
            .any(|e| e.name == TOTALS || GLOBALS.contains(&e.name)),
        "already instrumented or observer export collision"
    );
    let mut originals = vec![0; methods.len()];
    for (slot, name) in methods.iter().enumerate() {
        let export = exports
            .iter()
            .find(|e| e.name == *name)
            .with_context(|| format!("missing {name}"))?;
        ensure!(
            export.kind == ExternalKind::Func,
            "{name} is not a function"
        );
        ensure!(
            export.index >= imports.len() as u32,
            "{name} must be a defined function"
        );
        let ty = &types[functions[(export.index as usize) - imports.len()] as usize];
        ensure!(
            ty.params().is_empty() && ty.results().is_empty(),
            "{name} must have () -> () signature"
        );
        originals[slot] = export.index;
    }
    let first = u32::try_from(imports.len() + functions.len())?;
    let void_type = u32::try_from(types.len())?;
    let mut extra_types = enc::TypeSection::new();
    extra_types.ty().function([], []);
    let mut extra_functions = enc::FunctionSection::new();
    for _ in 0..methods.len() + 1 {
        extra_functions.function(void_type);
    }
    let mut extra_globals = enc::GlobalSection::new();
    for _ in 0..6 {
        extra_globals.global(
            enc::GlobalType {
                val_type: enc::ValType::I64,
                mutable: true,
                shared: false,
            },
            &enc::ConstExpr::i64_const(0),
        );
    }
    let mut new_exports = enc::ExportSection::new();
    for e in &exports {
        let index = methods
            .iter()
            .position(|n| *n == e.name)
            .map_or(e.index, |i| first + i as u32);
        let kind = match e.kind {
            ExternalKind::Func => enc::ExportKind::Func,
            ExternalKind::Table => enc::ExportKind::Table,
            ExternalKind::Memory => enc::ExportKind::Memory,
            ExternalKind::Global => enc::ExportKind::Global,
            ExternalKind::Tag => enc::ExportKind::Tag,
            _ => bail!("unsupported export kind"),
        };
        new_exports.export(e.name, kind, index);
    }
    new_exports.export(TOTALS, enc::ExportKind::Func, first + methods.len() as u32);
    for (index, name) in GLOBALS.iter().enumerate() {
        new_exports.export(name, enc::ExportKind::Global, global_count + index as u32);
    }
    let mut extra_code = enc::CodeSection::new();
    for (index, original) in originals.iter().copied().enumerate() {
        let base = global_count + u32::from(index == measured.len()) * 3;
        let mut f = enc::Function::new([]);
        f.instruction(&I::Call(original))
            .instruction(&I::I32Const(0))
            .instruction(&I::Call(counter))
            .instruction(&I::GlobalSet(base + 2))
            .instruction(&I::GlobalGet(base))
            .instruction(&I::GlobalGet(base + 2))
            .instruction(&I::I64Add)
            .instruction(&I::GlobalSet(base))
            .instruction(&I::GlobalGet(base + 1))
            .instruction(&I::I64Const(1))
            .instruction(&I::I64Add)
            .instruction(&I::GlobalSet(base + 1))
            .instruction(&I::End);
        extra_code.function(&f);
    }
    extra_code.function(&totals_query(
        memory64,
        global_count,
        append_reply,
        reply,
        format,
    ));

    let replacement = |id: u8, old: Option<&[u8]>| -> Result<Vec<u8>> {
        match id {
            1 => append(old, &extra_types),
            3 => append(old, &extra_functions),
            6 => append(old, &extra_globals),
            7 => section_payload(&new_exports),
            10 => append(old, &extra_code),
            _ => unreachable!(),
        }
    };
    let mut out = enc::Module::new();
    let mut globals_emitted = false;
    for (id, range) in &sections {
        if !globals_emitted && *id > 6 {
            let data = replacement(6, None)?;
            out.section(&enc::RawSection { id: 6, data: &data });
            globals_emitted = true;
        }
        let old = &raw[range.start as usize..range.end as usize];
        if [1, 3, 6, 7, 10].contains(id) {
            let data = replacement(*id, Some(old))?;
            out.section(&enc::RawSection {
                id: *id,
                data: &data,
            });
            if *id == 6 {
                globals_emitted = true;
            }
        } else {
            out.section(&enc::RawSection { id: *id, data: old });
        }
    }
    let out = out.finish();
    Validator::new()
        .validate_all(&out)
        .context("invalid instrumented Wasm")?;
    let actual_bodies = Parser::new(0)
        .parse_all(&out)
        .filter_map(|p| match p {
            Ok(Payload::CodeSectionEntry(body)) => Some(body.range()),
            _ => None,
        })
        .collect::<Vec<_>>();
    ensure!(
        actual_bodies.len() == bodies.len() + methods.len() + 1,
        "wrong appended function count"
    );
    for (old, new) in bodies.iter().zip(&actual_bodies) {
        ensure!(
            raw[old.start as usize..old.end as usize] == out[new.start as usize..new.end as usize],
            "original function body changed"
        );
    }
    let untouched = |bytes: &[u8]| -> Result<Vec<(u8, Vec<u8>)>> {
        let mut result = Vec::new();
        for p in Parser::new(0).parse_all(bytes) {
            if let Some((id, range)) = p?.as_section() {
                if ![1, 3, 6, 7, 10].contains(&id) {
                    result.push((id, bytes[range.start as usize..range.end as usize].to_vec()));
                }
            }
        }
        Ok(result)
    };
    ensure!(
        untouched(raw)? == untouched(&out)?,
        "original import/data/layout/custom section changed"
    );
    let receipt = json!({
        "format":"four-way-whole-instructions-v2", "memory64":memory64,
        "input_sha256":sha(raw), "output_sha256":sha(&out),
        "input_bytes":raw.len(), "output_bytes":out.len(),
        "original_functions":bodies.len(), "original_function_bodies_unchanged":true,
        "import_data_memory_table_custom_sections_unchanged":true,
        "redirected_exports":methods, "original_function_indices":originals,
        "wrapper_function_indices":(first..first + methods.len() as u32).collect::<Vec<_>>(), "query_export":TOTALS,
        "counter_globals":GLOBALS, "counter_order":"measure_sum,measure_count,measure_last,noop_sum,noop_count,noop_last",
        "metric":"metered original generated wrapper through return, including tiny observer call/counter/basic-block overhead; excludes later bookkeeping except IC block precharging",
        "measured_linear_memory_writes":false,
        "query":"grows one temporary page, encodes six u64 on it, replies; query memory changes discarded",
        "response_protocol":format.name(),
        "observer_wire_interface":if format == ResponseFormat::Wire { observer_wire_interface() } else { Value::Null },
        "interface_metadata":"original bytes unchanged; added observer query intentionally absent"
    });
    Ok((out, receipt))
}

fn totals_query(
    memory64: bool,
    first_global: u32,
    append_reply: u32,
    reply: u32,
    format: ResponseFormat,
) -> enc::Function {
    let address = if memory64 {
        enc::ValType::I64
    } else {
        enc::ValType::I32
    };
    // cursor, current u64, output byte, reply start
    let mut f = enc::Function::new([
        (1, address),
        (1, enc::ValType::I64),
        (1, enc::ValType::I32),
        (1, address),
    ]);
    let constant = |n: i64| {
        if memory64 {
            I::I64Const(n)
        } else {
            I::I32Const(n as i32)
        }
    };
    let add = || if memory64 { I::I64Add } else { I::I32Add };
    let sub = || if memory64 { I::I64Sub } else { I::I32Sub };
    let arg = |offset| enc::MemArg {
        offset,
        align: 0,
        memory_index: 0,
    };
    f.instruction(&constant(1))
        .instruction(&I::MemoryGrow(0))
        .instruction(&I::LocalTee(0))
        .instruction(&constant(-1))
        .instruction(&if memory64 { I::I64Eq } else { I::I32Eq })
        .instruction(&I::If(enc::BlockType::Empty))
        .instruction(&I::Unreachable)
        .instruction(&I::End)
        .instruction(&I::LocalGet(0))
        .instruction(&constant(16))
        .instruction(&if memory64 { I::I64Shl } else { I::I32Shl })
        .instruction(&I::LocalTee(0))
        .instruction(&I::LocalSet(3));
    match format {
        ResponseFormat::Wire => {
            // Native Wire/Postcard serializes each u64 as unsigned LEB128;
            // tuples and fixed arrays carry no length or frame header.
            for index in 0..6 {
                f.instruction(&I::GlobalGet(first_global + index))
                    .instruction(&I::LocalSet(1))
                    .instruction(&I::Loop(enc::BlockType::Empty))
                    .instruction(&I::LocalGet(1))
                    .instruction(&I::I32WrapI64)
                    .instruction(&I::I32Const(127))
                    .instruction(&I::I32And)
                    .instruction(&I::LocalSet(2))
                    .instruction(&I::LocalGet(1))
                    .instruction(&I::I64Const(7))
                    .instruction(&I::I64ShrU)
                    .instruction(&I::LocalTee(1))
                    .instruction(&I::I64Eqz)
                    .instruction(&I::I32Eqz)
                    .instruction(&I::If(enc::BlockType::Empty))
                    .instruction(&I::LocalGet(2))
                    .instruction(&I::I32Const(128))
                    .instruction(&I::I32Or)
                    .instruction(&I::LocalSet(2))
                    .instruction(&I::End)
                    .instruction(&I::LocalGet(0))
                    .instruction(&I::LocalGet(2))
                    .instruction(&I::I32Store8(arg(0)))
                    .instruction(&I::LocalGet(0))
                    .instruction(&constant(1))
                    .instruction(&add())
                    .instruction(&I::LocalSet(0))
                    .instruction(&I::LocalGet(1))
                    .instruction(&I::I64Eqz)
                    .instruction(&I::I32Eqz)
                    .instruction(&I::BrIf(0))
                    .instruction(&I::End);
            }
            f.instruction(&I::LocalGet(3))
                .instruction(&I::LocalGet(0))
                .instruction(&I::LocalGet(3))
                .instruction(&sub());
        }
        ResponseFormat::ReferenceCandid => {
            let header = *b"DIDL\0\x06\x78\x78\x78\x78\x78\x78";
            f.instruction(&I::LocalGet(0))
                .instruction(&I::I64Const(i64::from_le_bytes(
                    header[..8].try_into().unwrap(),
                )))
                .instruction(&I::I64Store(arg(0)))
                .instruction(&I::LocalGet(0))
                .instruction(&I::I32Const(i32::from_le_bytes(
                    header[8..].try_into().unwrap(),
                )))
                .instruction(&I::I32Store(arg(8)));
            for index in 0..6 {
                f.instruction(&I::LocalGet(0))
                    .instruction(&I::GlobalGet(first_global + index))
                    .instruction(&I::I64Store(arg(12 + u64::from(index) * 8)));
            }
            f.instruction(&I::LocalGet(0)).instruction(&constant(60));
        }
    }
    f.instruction(&I::Call(append_reply))
        .instruction(&I::Call(reply))
        .instruction(&I::End);
    f
}
