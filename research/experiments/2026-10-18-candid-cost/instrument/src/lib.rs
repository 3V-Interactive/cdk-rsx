//! Hash-pinned experimental probes for historical application artifacts.
//! Original operators are copied verbatim; only stack-neutral calls are inserted.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use wasm_encoder::{self as enc, Encode, Instruction as I, Section};
use wasmparser::{
    BinaryReader, ExternalKind, Name, Operator, Parser, Payload, TypeRef, ValType, Validator,
};

pub const TOTALS: &str = "canister_query candid_cost_totals";
const PHASES: [&str; 5] = ["whole", "input", "decode", "encode", "reply"];
const METHODS: [&str; 3] = [
    "canister_update transfer",
    "canister_update checkout",
    "canister_update preview",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn payload(section: &impl Section) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    section.encode(&mut bytes);
    let mut reader = BinaryReader::new(&bytes, 0);
    let len = reader.read_var_u32()? as usize;
    let p = &bytes[reader.original_position() as usize..];
    ensure!(p.len() == len);
    Ok(p.to_vec())
}
fn vector(b: &[u8]) -> Result<(u32, &[u8])> {
    let mut r = BinaryReader::new(b, 0);
    let n = r.read_var_u32()?;
    Ok((n, &b[r.original_position() as usize..]))
}
fn append(old: Option<&[u8]>, extra: &impl Section) -> Result<Vec<u8>> {
    let e = payload(extra)?;
    let (n, tail) = vector(&e)?;
    let (o, prefix) = match old {
        Some(x) => vector(x)?,
        None => (0, &[][..]),
    };
    let mut out = Vec::new();
    o.checked_add(n).context("count overflow")?.encode(&mut out);
    out.extend(prefix);
    out.extend(tail);
    Ok(out)
}
fn field(v: &Value, key: &str) -> Result<u32> {
    u32::try_from(v[key].as_u64().with_context(|| format!("missing {key}"))?).map_err(Into::into)
}
fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v[key].as_str().with_context(|| format!("missing {key}"))
}

pub fn instrument(raw: &[u8], plan: &Value) -> Result<(Vec<u8>, Value)> {
    ensure!(sha(raw) == text(plan, "sha256")?, "original SHA mismatch");
    Validator::new().validate_all(raw)?;
    let mut sections = vec![];
    let mut types = vec![];
    let mut imports = vec![];
    let mut functions = vec![];
    let mut exports = vec![];
    let mut globals = 0;
    let mut bodies = vec![];
    let mut names = BTreeMap::new();
    let mut memory_seen = false;
    for item in Parser::new(0).parse_all(raw) {
        let item = item?;
        if let Some(s) = item.as_section() {
            sections.push(s);
        }
        match item {
            Payload::TypeSection(r) => types.extend(
                r.into_iter_err_on_gc_types()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::ImportSection(r) => {
                for i in r.into_imports() {
                    let i = i?;
                    let TypeRef::Func(t) = i.ty else {
                        bail!("non-function import")
                    };
                    imports.push((i.module, i.name, t));
                }
            }
            Payload::FunctionSection(r) => {
                functions.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?)
            }
            Payload::GlobalSection(r) => globals = r.count(),
            Payload::ExportSection(r) => {
                exports.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?)
            }
            Payload::MemorySection(r) => {
                ensure!(r.count() == 1);
                let m = r.into_iter().next().unwrap()?;
                ensure!(
                    !m.memory64 && !m.shared,
                    "historical memory32 fixture required"
                );
                memory_seen = true;
            }
            Payload::CodeSectionEntry(b) => bodies.push(b),
            Payload::CustomSection(r) if r.name() == "name" => {
                for sub in wasmparser::NameSectionReader::new(r.data_reader()) {
                    if let Name::Function(n) = sub? {
                        for n in n {
                            let n = n?;
                            ensure!(
                                names.insert(n.index, n.name).is_none(),
                                "duplicate function name"
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
    ensure!(memory_seen);
    let import = |name: &str, p: &[ValType], r: &[ValType]| -> Result<u32> {
        let (i, (_, _, t)) = imports
            .iter()
            .enumerate()
            .find(|(_, (m, n, _))| *m == "ic0" && *n == name)
            .with_context(|| format!("missing ic0.{name}"))?;
        ensure!(
            types[*t as usize].params() == p && types[*t as usize].results() == r,
            "import signature"
        );
        Ok(i as u32)
    };
    let counter = import("performance_counter", &[ValType::I32], &[ValType::I64])?;
    let append_reply = import("msg_reply_data_append", &[ValType::I32, ValType::I32], &[])?;
    let reply = import("msg_reply", &[], &[])?;
    ensure!(
        !exports
            .iter()
            .any(|e| e.name == TOTALS || e.name.starts_with("__candid_phase_")),
        "already instrumented"
    );
    let first = (imports.len() + functions.len()) as u32;
    let helper_first = first + 3;
    let query_index = helper_first + 8;
    // 15 output metrics, four phase starts, four phase states, active flag.
    let start_global = globals + 15;
    let state_global = globals + 19;
    let active = globals + 23;
    let mut original_exports = vec![];
    for method in METHODS {
        let e = exports
            .iter()
            .find(|e| e.name == method)
            .with_context(|| format!("missing {method}"))?;
        ensure!(e.kind == ExternalKind::Func && e.index >= imports.len() as u32);
        let t = &types[functions[e.index as usize - imports.len()] as usize];
        ensure!(t.params().is_empty() && t.results().is_empty());
        original_exports.push(e.index);
    }
    let mut extra_types = enc::TypeSection::new();
    extra_types.ty().function([], []);
    let mut extra_functions = enc::FunctionSection::new();
    for _ in 0..12 {
        extra_functions.function(types.len() as u32);
    }
    let mut extra_globals = enc::GlobalSection::new();
    for _ in 0..24 {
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
        let index = METHODS
            .iter()
            .position(|x| *x == e.name)
            .map_or(e.index, |i| first + i as u32);
        let kind = match e.kind {
            ExternalKind::Func => enc::ExportKind::Func,
            ExternalKind::Memory => enc::ExportKind::Memory,
            ExternalKind::Table => enc::ExportKind::Table,
            ExternalKind::Global => enc::ExportKind::Global,
            ExternalKind::Tag => enc::ExportKind::Tag,
            _ => bail!("export kind"),
        };
        new_exports.export(e.name, kind, index);
    }
    new_exports.export(TOTALS, enc::ExportKind::Func, query_index);
    for index in 0..24 {
        new_exports.export(
            &format!("__candid_phase_{index}"),
            enc::ExportKind::Global,
            globals + index,
        );
    }
    let points = plan["points"].as_array().context("points")?;
    let mut resolved = vec![];
    let mut edits: BTreeMap<u32, BTreeMap<usize, Vec<u32>>> = BTreeMap::new();
    for p in points {
        let function = field(p, "function")?;
        let ordinal = field(p, "ordinal")?;
        ensure!(
            names.get(&function).copied() == Some(text(p, "function_name")?),
            "caller name mismatch {function}: actual {:?}, planned {}",
            names.get(&function),
            text(p, "function_name")?
        );
        let body = bodies
            .get(
                function
                    .checked_sub(imports.len() as u32)
                    .context("imported probe target")? as usize,
            )
            .context("missing body")?;
        let mut reader = body.get_operators_reader()?;
        let mut found = None;
        for n in 0..=ordinal {
            let before = reader.original_position() as usize;
            let op = reader.read()?;
            let after = reader.original_position() as usize;
            if n == ordinal {
                found = Some((before, after, op));
            }
        }
        let (before, after, op) = found.unwrap();
        let Operator::Call {
            function_index: callee,
        } = op
        else {
            bail!("probe target not call")
        };
        let expected = format!("call ${}", names.get(&callee).context("unnamed callee")?);
        ensure!(
            expected == text(p, "expected_operator")?,
            "callee mismatch f{function} op{ordinal}: {expected}"
        );
        let phase = PHASES
            .iter()
            .position(|s| *s == text(p, "phase").unwrap())
            .context("unknown phase")?;
        ensure!(phase > 0);
        let stop = match text(p, "action")? {
            "start" => false,
            "stop" => true,
            _ => bail!("action"),
        };
        let offset = match text(p, "side")? {
            "before" => before,
            "after" => after,
            _ => bail!("side"),
        };
        let helper = helper_first + (phase as u32 - 1) * 2 + u32::from(stop);
        edits
            .entry(function)
            .or_default()
            .entry(offset)
            .or_default()
            .push(helper);
        let mut r = p.clone();
        r["offset"] = json!(offset);
        r["callee"] = json!(callee);
        r["helper"] = json!(helper);
        resolved.push(r);
    }
    // Rebuild bodies by byte splicing; retain exact local declarations and all original bytes.
    let mut new_code = enc::CodeSection::new();
    let mut modified = vec![];
    let mut expected_bodies = vec![];
    let mut insertions = vec![];
    for (index, body) in bodies.iter().enumerate() {
        let function = imports.len() as u32 + index as u32;
        let r = body.range();
        let range = r.start as usize..r.end as usize;
        let old = &raw[range.clone()];
        let mut out = vec![];
        let mut cursor = range.start;
        let mut proof = vec![];
        if let Some(e) = edits.get(&function) {
            for (&offset, helpers) in e {
                ensure!(offset >= cursor && offset <= range.end);
                out.extend_from_slice(&raw[cursor..offset]);
                for helper in helpers {
                    let start = out.len();
                    I::Call(*helper).encode(&mut out);
                    proof.push((start, out.len()));
                }
                cursor = offset;
            }
        }
        out.extend_from_slice(&raw[cursor..range.end]);
        let mut stripped = vec![];
        let mut c = 0;
        for &(a, b) in &proof {
            stripped.extend_from_slice(&out[c..a]);
            c = b;
        }
        stripped.extend_from_slice(&out[c..]);
        ensure!(stripped == old, "splicing proof failed");
        if !proof.is_empty() {
            modified.push(function);
        }
        insertions.push(proof);
        expected_bodies.push(out.clone());
        new_code.raw(&out);
    }
    for original in &original_exports {
        let mut f = enc::Function::new([]);
        // No linear-memory or allocator work in observers. Reset per-call phase state.
        f.instruction(&I::GlobalGet(active))
            .instruction(&I::I64Eqz)
            .instruction(&I::If(enc::BlockType::Empty))
            .instruction(&I::Else)
            .instruction(&I::Unreachable)
            .instruction(&I::End);
        for phase in 0..4 {
            f.instruction(&I::I64Const(0))
                .instruction(&I::GlobalSet(state_global + phase));
        }
        f.instruction(&I::I64Const(1))
            .instruction(&I::GlobalSet(active))
            .instruction(&I::Call(*original));
        f.instruction(&I::I32Const(0))
            .instruction(&I::Call(counter))
            .instruction(&I::GlobalSet(globals + 2));
        record(&mut f, globals);
        for phase in 0..4 {
            f.instruction(&I::GlobalGet(state_global + phase))
                .instruction(&I::I64Const(2))
                .instruction(&I::I64Ne)
                .instruction(&I::If(enc::BlockType::Empty))
                .instruction(&I::Unreachable)
                .instruction(&I::End);
        }
        f.instruction(&I::I64Const(0))
            .instruction(&I::GlobalSet(active))
            .instruction(&I::End);
        new_code.function(&f);
    }
    for phase in 0..4 {
        for stop in [false, true] {
            let mut f = enc::Function::new([]);
            f.instruction(&I::GlobalGet(active))
                .instruction(&I::I64Eqz)
                .instruction(&I::If(enc::BlockType::Empty))
                .instruction(&I::Return)
                .instruction(&I::End);
            f.instruction(&I::GlobalGet(state_global + phase))
                .instruction(&I::I64Const(if stop { 1 } else { 0 }))
                .instruction(&I::I64Ne)
                .instruction(&I::If(enc::BlockType::Empty))
                .instruction(&I::Unreachable)
                .instruction(&I::End);
            f.instruction(&I::I32Const(0))
                .instruction(&I::Call(counter));
            if stop {
                let metric = globals + (phase + 1) * 3;
                f.instruction(&I::GlobalGet(start_global + phase))
                    .instruction(&I::I64Sub)
                    .instruction(&I::GlobalSet(metric + 2));
                record(&mut f, metric);
            } else {
                f.instruction(&I::GlobalSet(start_global + phase));
            }
            f.instruction(&I::I64Const(if stop { 2 } else { 1 }))
                .instruction(&I::GlobalSet(state_global + phase))
                .instruction(&I::End);
            new_code.function(&f);
        }
    }
    new_code.function(&query(globals, append_reply, reply));
    let replacement = |id: u8, old: Option<&[u8]>| -> Result<Vec<u8>> {
        match id {
            1 => append(old, &extra_types),
            3 => append(old, &extra_functions),
            6 => append(old, &extra_globals),
            7 => payload(&new_exports),
            10 => payload(&new_code),
            _ => unreachable!(),
        }
    };
    let mut out = enc::Module::new();
    let mut emitted_globals = false;
    for (id, range) in &sections {
        if !emitted_globals && *id > 6 {
            let data = replacement(6, None)?;
            out.section(&enc::RawSection { id: 6, data: &data });
            emitted_globals = true;
        }
        let old = &raw[range.start as usize..range.end as usize];
        if [1, 3, 6, 7, 10].contains(id) {
            let data = replacement(*id, Some(old))?;
            out.section(&enc::RawSection {
                id: *id,
                data: &data,
            });
            if *id == 6 {
                emitted_globals = true;
            }
        } else {
            out.section(&enc::RawSection { id: *id, data: old });
        }
    }
    let out = out.finish();
    Validator::new()
        .validate_all(&out)
        .context("instrumented module validation")?;
    let new_bodies = Parser::new(0)
        .parse_all(&out)
        .filter_map(|p| match p {
            Ok(Payload::CodeSectionEntry(b)) => Some(b.range()),
            _ => None,
        })
        .collect::<Vec<_>>();
    ensure!(new_bodies.len() == bodies.len() + 12);
    for (index, range) in new_bodies.iter().take(bodies.len()).enumerate() {
        ensure!(
            out[range.start as usize..range.end as usize] == expected_bodies[index],
            "final body splice mismatch"
        );
    }
    let untouched = |bytes: &[u8]| -> Result<Vec<(u8, Vec<u8>)>> {
        let mut sections = vec![];
        for p in Parser::new(0).parse_all(bytes) {
            if let Some((id, r)) = p?.as_section() {
                if ![1, 3, 6, 7, 10].contains(&id) {
                    sections.push((id, bytes[r.start as usize..r.end as usize].to_vec()));
                }
            }
        }
        Ok(sections)
    };
    ensure!(
        untouched(raw)? == untouched(&out)?,
        "original data/layout/import/custom section changed"
    );
    let receipt = json!({"format":"candid-phase-probes-v1","control":plan["control"],"input_sha256":sha(raw),"output_sha256":sha(&out),"input_bytes":raw.len(),"output_bytes":out.len(),"plan":plan,"resolved_points":resolved,"modified_functions":modified,"original_function_count":bodies.len(),"original_operator_bytes_preserved_after_removing_probes":true,"original_import_data_memory_table_custom_sections_unchanged":true,"original_function_indices_unchanged":true,"measured_linear_memory_writes":false,"appended_functions":12,"appended_i64_globals":24,"query_export":TOTALS,"counter_order":"whole,input,decode,encode,reply; each sum,count,last","phase_guard":"active selected export; each phase starts and stops exactly once per successful call","serialization_interval_metric":"metered constructor-through-successful-destructor intervals; caller setup and transport excluded; includes tiny probes/basic-block precharge; no subtraction","input_interval_metric":"bounded argument-buffer acquisition, including allocation and IC input copy; later input-buffer destruction excluded","reply_interval_metric":"reply append through reply completion; output-buffer destruction excluded","whole_metric":"actual original generated endpoint through return with all phase probes; excludes later validation bookkeeping except precharged block","query":"15 top-level Nat64 on temporary grown page; IC discards query writes and growth"});
    Ok((out, receipt))
}
fn record(f: &mut enc::Function, base: u32) {
    f.instruction(&I::GlobalGet(base))
        .instruction(&I::GlobalGet(base + 2))
        .instruction(&I::I64Add)
        .instruction(&I::GlobalSet(base))
        .instruction(&I::GlobalGet(base + 1))
        .instruction(&I::I64Const(1))
        .instruction(&I::I64Add)
        .instruction(&I::GlobalSet(base + 1));
}
fn query(base: u32, append: u32, reply: u32) -> enc::Function {
    let mut f = enc::Function::new([(1, enc::ValType::I32)]);
    f.instruction(&I::I32Const(1))
        .instruction(&I::MemoryGrow(0))
        .instruction(&I::LocalTee(0))
        .instruction(&I::I32Const(-1))
        .instruction(&I::I32Eq)
        .instruction(&I::If(enc::BlockType::Empty))
        .instruction(&I::Unreachable)
        .instruction(&I::End)
        .instruction(&I::LocalGet(0))
        .instruction(&I::I32Const(16))
        .instruction(&I::I32Shl)
        .instruction(&I::LocalSet(0));
    let arg = |offset| enc::MemArg {
        offset,
        align: 0,
        memory_index: 0,
    };
    let mut header = b"DIDL\0\x0f".to_vec();
    header.extend([0x78; 15]);
    for (i, b) in header.into_iter().enumerate() {
        f.instruction(&I::LocalGet(0))
            .instruction(&I::I32Const(b.into()))
            .instruction(&I::I32Store8(arg(i as u64)));
    }
    for i in 0..15 {
        f.instruction(&I::LocalGet(0))
            .instruction(&I::GlobalGet(base + i))
            .instruction(&I::I64Store(arg(21 + u64::from(i) * 8)));
    }
    f.instruction(&I::LocalGet(0))
        .instruction(&I::I32Const(141))
        .instruction(&I::Call(append))
        .instruction(&I::Call(reply))
        .instruction(&I::End);
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Vec<u8>, Value) {
        let raw = wat::parse_str(
            r#"(module
          (import "ic0" "performance_counter" (func $counter (param i32) (result i64)))
          (import "ic0" "msg_reply_data_append" (func $append (param i32 i32)))
          (import "ic0" "msg_reply" (func $reply))
          (memory 1)
          (func $pure (param i32) (result i32) local.get 0)
          (func $work
            i32.const 7 call $pure drop
            i32.const 7 call $pure drop
            i32.const 7 call $pure drop
            i32.const 7 call $pure drop)
          (export "canister_update transfer" (func $work))
          (export "canister_update checkout" (func $work))
          (export "canister_update preview" (func $work)))"#,
        )
        .unwrap();
        let mut points = vec![];
        for (i, phase) in PHASES[1..].iter().enumerate() {
            for (side, action) in [("before", "start"), ("after", "stop")] {
                points.push(json!({"function":4,"function_name":"work","ordinal":i*3+1,"side":side,"phase":phase,"action":action,"expected_operator":"call $pure"}));
            }
        }
        let plan = json!({"sha256":sha(&raw),"control":"fixture","points":points});
        (raw, plan)
    }
    #[test]
    fn neutral_calls_preserve_live_operand_stack_and_original_bytes() {
        let (raw, plan) = fixture();
        let (out, r) = instrument(&raw, &plan).unwrap();
        assert!(out.len() > raw.len());
        assert_eq!(r["modified_functions"], json!([4]));
        assert_eq!(
            r["original_operator_bytes_preserved_after_removing_probes"],
            true
        );
    }
    #[test]
    fn wrong_original_or_callee_is_rejected() {
        let (raw, mut plan) = fixture();
        plan["sha256"] = json!("wrong");
        assert!(
            instrument(&raw, &plan)
                .unwrap_err()
                .to_string()
                .contains("SHA")
        );
        plan["sha256"] = json!(sha(&raw));
        plan["points"][0]["expected_operator"] = json!("call $different");
        assert!(
            instrument(&raw, &plan)
                .unwrap_err()
                .to_string()
                .contains("callee mismatch")
        );
    }
}
