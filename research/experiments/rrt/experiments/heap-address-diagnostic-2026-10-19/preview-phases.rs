//! Diagnostic-only binary rewriting; no canister source compilation.
use anyhow::{Context, Result, ensure};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use wasm_encoder::{self as enc, Encode, Instruction as I, Section};
use wasmparser::{BinaryReader, Name, NameSectionReader, Operator, Parser, Payload, TypeRef, Validator};

fn payload(section: &impl Section) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    section.encode(&mut bytes);
    let mut reader = BinaryReader::new(&bytes, 0);
    let _ = reader.read_var_u32()?;
    Ok(bytes[reader.original_position() as usize..].to_vec())
}
fn append(old: &[u8], extra: &impl Section) -> Result<Vec<u8>> {
    let extra = payload(extra)?;
    let mut a = BinaryReader::new(old, 0);
    let mut b = BinaryReader::new(&extra, 0);
    let count = a.read_var_u32()?.checked_add(b.read_var_u32()?).context("count overflow")?;
    let mut bytes = Vec::new();
    count.encode(&mut bytes);
    bytes.extend_from_slice(&old[a.original_position() as usize..]);
    bytes.extend_from_slice(&extra[b.original_position() as usize..]);
    Ok(bytes)
}
fn patch(bytes: &[u8], base: u64, patches: &[(u64, u64, Vec<u8>)]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut cursor = 0;
    for (start, end, replacement) in patches {
        let start = usize::try_from(start - base)?;
        let end = usize::try_from(end - base)?;
        ensure!(cursor <= start && start <= end && end <= bytes.len(), "overlapping patch");
        out.extend_from_slice(&bytes[cursor..start]);
        out.extend_from_slice(replacement);
        cursor = end;
    }
    out.extend_from_slice(&bytes[cursor..]);
    Ok(out)
}
fn guarded(active: u32, operations: &[I<'_>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    I::GlobalGet(active).encode(&mut bytes);
    I::I64Const(0).encode(&mut bytes);
    I::I64Ne.encode(&mut bytes);
    I::If(enc::BlockType::Empty).encode(&mut bytes);
    for op in operations { op.encode(&mut bytes); }
    I::End.encode(&mut bytes);
    bytes
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    ensure!(args.len() == 3 || args.len() == 4 && (args[3] == "allocation" || args[3] == "headers"), "INPUT.wasm OUTPUT.wasm [allocation|headers]");
    let allocation = args.len() == 4;
    let headers = allocation && args[3] == "headers";
    let raw = std::fs::read(&args[1])?;
    let (observed, mut receipt) = four_way_instrument::instrument_methods(&raw,
        &["canister_update transfer", "canister_update checkout", "canister_update preview"],
        "canister_update benchmark_warmup")?;
    let mut sections = Vec::new();
    let mut functions = Vec::new();
    let mut bodies = Vec::new();
    let mut exports = Vec::new();
    let mut names = BTreeMap::new();
    let mut globals = 0;
    let mut imports = Vec::new();
    for p in Parser::new(0).parse_all(&observed) {
        let p = p?;
        if let Some(section) = p.as_section() { sections.push(section); }
        match p {
            Payload::ImportSection(r) => for i in r.into_imports() {
                let i = i?; ensure!(matches!(i.ty, TypeRef::Func(_)), "function imports only");
                imports.push((i.module, i.name));
            },
            Payload::FunctionSection(r) => functions.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?),
            Payload::GlobalSection(r) => globals = r.count(),
            Payload::ExportSection(r) => exports.extend(r.into_iter().collect::<std::result::Result<Vec<_>, _>>()?),
            Payload::CodeSectionEntry(body) => bodies.push(body),
            Payload::CustomSection(r) if r.name() == "name" => {
                for subsection in NameSectionReader::new(BinaryReader::new(r.data(), r.data_offset())) {
                    if let Name::Function(r) = subsection? {
                        for n in r { let n = n?; names.insert(n.index, n.name); }
                    }
                }
            }
            _ => {}
        }
    }
    let exported = |name| exports.iter().find(|e| e.name == name).map(|e| e.index).context("missing export");
    // Appending observer functions never changes an original function index.
    let preview = receipt["original_function_indices"][2].as_u64().unwrap() as u32;
    let totals = exported(four_way_instrument::TOTALS)?;
    let old_global = exported("__benchmark_measure_sum")?;
    let counter = imports.iter().position(|x| *x == ("ic0", "performance_counter")).context("counter import")? as u32;
    let patterns = ["4wasm8argument", "10IDLBuilder3new", "10IDLBuilder9serialize", "3sys9msg_reply"];
    let mut selected = [None; 4];
    let mut body_allocate = None;
    let mut argument_release = None;
    let body = &bodies[preview as usize - imports.len()];
    let mut reader = body.get_operators_reader()?;
    let mut previous = Vec::new();
    while !reader.eof() {
        let (op, offset) = reader.read_with_offset()?;
        if let Operator::Call { function_index } = op {
            let name = names.get(&function_index).copied().unwrap_or("");
            if name.contains("16RuntimeAllocator") && name.contains("11GlobalAlloc5alloc") {
                ensure!(body_allocate.is_none(), "one direct body allocation");
                ensure!(matches!(previous.get(previous.len().wrapping_sub(2)), Some(Operator::I64Const { value: 8 }))
                    && matches!(previous.last(), Some(Operator::I64Const { value: 64 })), "64-byte/8-aligned stock allocation");
                ensure!(matches!(reader.clone().read()?, Operator::LocalTee { local_index: 20 }), "stock pointer result local20");
                body_allocate = Some((offset, reader.original_position()));
            }
            if name.contains("16RuntimeAllocator") && name.contains("11GlobalAlloc7dealloc") && argument_release.is_none() {
                let n = previous.len();
                ensure!(n >= 5 && matches!(previous[n-5], Operator::LocalGet { local_index: 9 })
                    && matches!(previous[n-4], Operator::I64Const { value: 8 })
                    && matches!(previous[n-3], Operator::LocalGet { local_index: 10 })
                    && matches!(previous[n-2], Operator::I64Const { value: 3 })
                    && matches!(previous[n-1], Operator::I64Shl), "argument pointer9/capacity10 deallocation operands");
                argument_release = Some((offset, reader.original_position()));
            }
            for (i, pattern) in patterns.iter().enumerate() {
                if name.contains(pattern) {
                    ensure!(selected[i].is_none(), "ambiguous checkpoint {pattern}");
                    selected[i] = Some((offset, reader.original_position(), function_index));
                }
            }
        }
        previous.push(op);
    }
    let selected = selected.map(|p| p.context("missing checkpoint")).into_iter().collect::<Result<Vec<_>>>()?;
    let points = if allocation {
        let (before, after) = body_allocate.context("body allocation")?;
        let (release_before, release_after) = argument_release.context("argument release")?;
        ensure!(after < release_before && release_after < selected[1].0, "body allocation/release interval");
        if headers { vec![before, after] } else { vec![before, after, release_before, release_after] }
    } else {
        vec![selected[0].0, selected[0].1, selected[1].0, selected[2].0, selected[2].1, selected[3].1]
    };
    ensure!(points.windows(2).all(|x| x[0] < x[1]), "checkpoint order");
    let patches: Vec<_> = points.iter().enumerate().map(|(i, &offset)| {
        let mut bytes = Vec::new();
        if headers {
            if i == 0 {
                for j in 0..6 { I::I64Const(0).encode(&mut bytes); I::GlobalSet(globals+j).encode(&mut bytes); }
            }
            I::I64Const(if i == 0 { 1 } else { 0 }).encode(&mut bytes);
            I::GlobalSet(globals + 6).encode(&mut bytes);
            return (offset, offset, bytes);
        }
        if allocation && i == 1 {
            // The allocation's i64 result is still on the stack: record and
            // restore it before the original local.tee20 consumes it.
            I::GlobalSet(globals + 2).encode(&mut bytes);
            I::GlobalGet(globals + 2).encode(&mut bytes);
        }
        if allocation && i == 2 {
            // Both original wrappers load the decoded argument Vec pointer
            // into local9 after argument() and pass it to the first dealloc.
            I::LocalGet(9).encode(&mut bytes);
            I::GlobalSet(globals + 5).encode(&mut bytes);
        }
        I::I32Const(0).encode(&mut bytes);
        I::Call(counter).encode(&mut bytes);
        I::GlobalSet(globals + if allocation && i >= 2 { i as u32 + 1 } else { i as u32 }).encode(&mut bytes);
        (offset, offset, bytes)
    }).collect();
    let range = body.range();
    let changed = patch(&observed[range.start as usize..range.end as usize], range.start, &patches)?;
    let mut changed_bodies = BTreeMap::from([(preview, changed)]);
    if headers {
        // These three original helper shapes are verified on both artifacts.
        // All observations copy scalar locals, never read linear memory.
        for (pattern, path) in [("5Arena6remove", 0), ("5Arena6occupy", 2), ("5Arena10occupy_top", 1)] {
            let matches: Vec<_> = names.iter().filter(|(_, name)| name.contains(pattern)).collect();
            ensure!(matches.len() == 1, "unique allocator helper {pattern}");
            let (&index, _) = matches[0];
            let body = &bodies[index as usize - imports.len()];
            let mut reader = body.get_operators_reader()?;
            let entry = reader.original_position();
            let entry_ops = if path == 0 {
                vec![I::GlobalGet(globals), I::I64Const(1), I::I64Add, I::GlobalSet(globals), I::LocalGet(0), I::GlobalSet(globals+1)]
            } else { vec![I::I64Const(path), I::GlobalSet(globals+5)] };
            let mut patches = vec![(entry, entry, guarded(globals+6, &entry_ops))];
            let mut captured = false;
            while !reader.eof() {
                let (op, offset) = reader.read_with_offset()?;
                if !captured && let Operator::I32Store { memarg } = op {
                    if path == 0 && memarg.offset == 0 {
                        patches.push((offset, offset, guarded(globals+6, &[I::LocalGet(3), I::GlobalSet(globals+2), I::LocalGet(0), I::LocalGet(5), I::I64Const(2), I::I64Shl, I::I64Add, I::GlobalSet(globals+3)])));
                        captured = true;
                    } else if path == 2 && memarg.offset == 4 {
                        patches.push((offset, offset, guarded(globals+6, &[I::LocalGet(4), I::LocalGet(2), I::I64Const(4294967295), I::I64And, I::I64Add, I::I64Const(4), I::I64Add, I::GlobalSet(globals+4)])));
                        captured = true;
                    }
                }
            }
            ensure!(path == 1 || captured, "allocator store capture");
            let r = body.range();
            changed_bodies.insert(index, patch(&observed[r.start as usize..r.end as usize], r.start, &patches)?);
        }
    }
    let query = &bodies[totals as usize - imports.len()];
    let mut reader = query.get_operators_reader()?;
    let mut query_patches = Vec::new();
    while !reader.eof() {
        let (op, offset) = reader.read_with_offset()?;
        if let Operator::GlobalGet { global_index } = op {
            ensure!((old_global..old_global + 6).contains(&global_index), "unexpected query global");
            let mut bytes = Vec::new();
            I::GlobalGet(globals + global_index - old_global).encode(&mut bytes);
            query_patches.push((offset, reader.original_position(), bytes));
        }
    }
    ensure!(query_patches.len() == 6, "six query counters");
    let range = query.range();
    let query = patch(&observed[range.start as usize..range.end as usize], range.start, &query_patches)?;
    let mut new_functions = enc::FunctionSection::new();
    new_functions.function(functions[totals as usize - imports.len()]);
    let mut new_globals = enc::GlobalSection::new();
    for _ in 0..if headers { 7 } else { 6 } {
        new_globals.global(enc::GlobalType { val_type: enc::ValType::I64, mutable: true, shared: false }, &enc::ConstExpr::i64_const(0));
    }
    let mut new_exports = enc::ExportSection::new();
    new_exports.export("canister_query benchmark_preview_phases", enc::ExportKind::Func, (imports.len() + functions.len()) as u32);
    let mut new_code = enc::CodeSection::new();
    for (i, body) in bodies.iter().enumerate() {
        let r = body.range();
        new_code.raw(changed_bodies.get(&((i + imports.len()) as u32)).map_or(&observed[r.start as usize..r.end as usize], Vec::as_slice));
    }
    new_code.raw(&query);
    let mut module = enc::Module::new();
    for (id, range) in &sections {
        let old = &observed[range.start as usize..range.end as usize];
        let bytes = match id {
            3 => append(old, &new_functions)?,
            6 => append(old, &new_globals)?,
            7 => append(old, &new_exports)?,
            10 => payload(&new_code)?,
            _ => old.to_vec(),
        };
        module.section(&enc::RawSection { id: *id, data: &bytes });
    }
    let out = module.finish();
    Validator::new().validate_all(&out)?;
    let mut new_bodies = Vec::new();
    let mut new_sections = Vec::new();
    for p in Parser::new(0).parse_all(&out) {
        let p = p?;
        if let Some((id, range)) = p.as_section() {
            if ![3, 6, 7, 10].contains(&id) { new_sections.push((id, out[range.start as usize..range.end as usize].to_vec())); }
        }
        if let Payload::CodeSectionEntry(b) = p { new_bodies.push(b.range()); }
    }
    ensure!(new_bodies.len() == bodies.len() + 1, "one appended query");
    for (i, (body, r)) in bodies.iter().zip(&new_bodies).enumerate() {
        let old = body.range();
        let expected = changed_bodies.get(&((i + imports.len()) as u32)).map_or(&observed[old.start as usize..old.end as usize], Vec::as_slice);
        ensure!(*expected == out[r.start as usize..r.end as usize], "unexpected body change");
    }
    let old_sections: Vec<_> = sections.iter().filter(|(id, _)| ![3, 6, 7, 10].contains(id))
        .map(|(id, r)| (*id, observed[r.start as usize..r.end as usize].to_vec())).collect();
    ensure!(old_sections == new_sections, "import/type/data/table/memory/custom changed");
    let labels = if headers {
        ["remove_calls", "arena_self", "removed_block_address", "executed_head_store_address", "executed_nonsplit_successor_address", "path_top1_bin2"]
    } else if allocation {
        ["before_stock_allocation", "after_stock_allocation", "stock_allocation_pointer", "before_argument_release", "after_argument_release", "argument_allocation_pointer"]
    } else {
        ["before_argument", "after_argument", "before_reply_builder", "before_reply_serialize", "after_reply_serialize", "after_msg_reply"]
    };
    receipt["output_sha256"] = json!(format!("{:x}", Sha256::digest(&out)));
    receipt["output_bytes"] = json!(out.len());
    receipt["diagnostic_only"] = json!(true);
    receipt["original_function_bodies_unchanged"] = json!(false);
    receipt["only_original_body_change_is_preview_checkpoints"] = json!(!headers);
    receipt["changed_original_function_indices"] = json!(changed_bodies.keys().collect::<Vec<_>>());
    receipt["allocator_register_capture_has_no_added_memory_loads"] = json!(headers);
    receipt["all_other_original_bodies_exact"] = json!(true);
    receipt["checkpoint_order"] = json!(labels);
    receipt["checkpoint_offsets_in_observed_input"] = json!(points);
    receipt["checkpoint_callees"] = json!(selected.iter().map(|(_, _, index)| (index, names[index])).collect::<Vec<_>>());
    receipt["checkpoint_counter_globals"] = json!((globals..globals + 6).collect::<Vec<_>>());
    receipt["phase_query_cloned_from_existing_six_nat64_query"] = json!(true);
    receipt["perturbation"] = json!("Counter calls/global writes and block precharging change diagnostic instruction totals. Original measurements remain primary.");
    std::fs::write(&args[2], out)?;
    std::fs::write(std::path::Path::new(&args[2]).with_extension("instructions.json"), serde_json::to_vec_pretty(&receipt)?)?;
    Ok(())
}
