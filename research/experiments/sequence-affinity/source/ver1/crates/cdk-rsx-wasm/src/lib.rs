//! Build-time validation and controlled startup for the cdk-rsx memory profile.
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use wasm_encoder as enc;
use wasmparser::{
    DataKind, ExternalKind, FuncType, Operator, Parser, Payload, TypeRef, ValType, Validator,
    WasmFeatures,
};

pub const STACK_SIZE: u64 = 1024 * 1024;
pub const STATIC_LIMIT: u64 = 2 * 1024 * 1024;
pub const ARENA_BASE: u64 = 16 * 1024 * 1024;
pub const ARENA_LIMIT: u64 = 6 * 1024 * 1024 * 1024;
pub const EOP_NAME: &str = "icp:private enhanced-orthogonal-persistence";
pub const PROFILE_NAME: &str = "icp:public icrustmem-memory-profile";
pub const CANDID_NAME: &str = "icp:public candid:service";

/// Deliberate IC feature allowlist; new wasmparser defaults cannot broaden it.
pub fn features() -> WasmFeatures {
    WasmFeatures::FLOATS
        | WasmFeatures::MUTABLE_GLOBAL
        | WasmFeatures::SATURATING_FLOAT_TO_INT
        | WasmFeatures::SIGN_EXTENSION
        | WasmFeatures::REFERENCE_TYPES
        | WasmFeatures::MULTI_VALUE
        | WasmFeatures::BULK_MEMORY
        | WasmFeatures::SIMD
        | WasmFeatures::TAIL_CALL
        | WasmFeatures::MEMORY64
}

fn constant(expr: wasmparser::ConstExpr<'_>) -> Result<i64> {
    let mut ops = expr.get_operators_reader();
    let Operator::I64Const { value } = ops.read()? else {
        bail!("constant i64 initializer required")
    };
    ensure!(
        matches!(ops.read()?, Operator::End) && ops.eof(),
        "unsupported constant expression"
    );
    Ok(value)
}

/// Independent wasm64 system ABI, checked against IC revision 661a9806c9eef7106475c396e6348fba63e74066.
fn check_import(name: &str, ty: &FuncType) -> Result<()> {
    use ValType::{I32, I64};
    let (params, results): (&[ValType], &[ValType]) = match name {
        "msg_arg_data_size"
        | "msg_caller_size"
        | "msg_caller_info_data_size"
        | "msg_caller_info_signer_size"
        | "msg_reject_msg_size"
        | "msg_deadline"
        | "canister_self_size"
        | "canister_version"
        | "subnet_self_size"
        | "msg_method_name_size"
        | "root_key_size"
        | "data_certificate_size"
        | "time"
        | "env_var_count"
        | "stable64_size" => (&[], &[I64]),
        "msg_arg_data_copy"
        | "msg_caller_copy"
        | "msg_caller_info_data_copy"
        | "msg_caller_info_signer_copy"
        | "msg_reject_msg_copy"
        | "msg_cycles_accept128"
        | "cycles_burn128"
        | "canister_self_copy"
        | "subnet_self_copy"
        | "msg_method_name_copy"
        | "root_key_copy"
        | "data_certificate_copy"
        | "cost_call"
        | "cost_http_request"
        | "cost_http_request_v2"
        | "stable64_read"
        | "stable64_write" => (&[I64, I64, I64], &[]),
        "msg_reject_code"
        | "canister_status"
        | "subnet_self_node_count"
        | "call_perform"
        | "data_certificate_present"
        | "in_replicated_execution" => (&[], &[I32]),
        "msg_reply_data_append"
        | "msg_reject"
        | "call_on_cleanup"
        | "call_data_append"
        | "call_cycles_add128"
        | "certified_data_set"
        | "debug_print"
        | "trap" => (&[I64, I64], &[]),
        "msg_reply" | "accept_message" => (&[], &[]),
        "msg_cycles_available128"
        | "msg_cycles_refunded128"
        | "canister_cycle_balance128"
        | "canister_liquid_cycle_balance128"
        | "cost_create_canister" => (&[I64], &[]),
        "call_new" => (&[I64, I64, I64, I64, I64, I64, I64, I64], &[]),
        "call_with_best_effort_response" => (&[I32], &[]),
        "global_timer_set" | "env_var_name_size" | "stable64_grow" => (&[I64], &[I64]),
        "performance_counter" => (&[I32], &[I64]),
        "is_controller" | "env_var_name_exists" => (&[I64, I64], &[I32]),
        "cost_sign_with_ecdsa" | "cost_sign_with_schnorr" | "cost_vetkd_derive_key" => {
            (&[I64, I64, I32, I64], &[I32])
        }
        "env_var_name_copy" => (&[I64, I64, I64, I64], &[]),
        "env_var_value_size" => (&[I64, I64], &[I64]),
        "env_var_value_copy" => (&[I64, I64, I64, I64, I64], &[]),
        _ => bail!("unsupported ic0 import {name}"),
    };
    ensure!(
        ty.params() == params && ty.results() == results,
        "wrong wasm64 IC signature for ic0.{name}"
    );
    Ok(())
}

pub fn transform(raw: &[u8], candid: Option<&str>) -> Result<(Vec<u8>, Value)> {
    Validator::new_with_features(features())
        .validate_all(raw)
        .context("input is not valid for the IC feature profile")?;
    let mut sections = Vec::new();
    let mut types = Vec::new();
    let mut functions = Vec::new();
    let mut imported = Vec::new();
    let mut globals = Vec::new();
    let mut exports = Vec::new();
    let mut bodies = Vec::new();
    let mut data = Vec::new();
    let mut copies = Vec::new();
    for payload in Parser::new(0).parse_all(raw) {
        let payload = payload?;
        if let Some(section) = payload.as_section() {
            sections.push(section);
        }
        match payload {
            Payload::TypeSection(reader) => types.extend(
                reader
                    .into_iter_err_on_gc_types()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    let import = import?;
                    ensure!(import.module == "ic0", "only IC system imports supported");
                    let TypeRef::Func(index) = import.ty else {
                        bail!("only function imports supported")
                    };
                    check_import(import.name, &types[index as usize])?;
                    imported.push(index);
                }
            }
            Payload::FunctionSection(reader) => functions.extend(
                reader
                    .into_iter()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::MemorySection(reader) => {
                ensure!(reader.count() == 1, "exactly one user memory required");
                let memory = reader.into_iter().next().unwrap()?;
                ensure!(
                    memory.memory64 && !memory.shared && memory.page_size_log2.is_none(),
                    "non-shared memory64 with ordinary pages required"
                );
                ensure!(
                    memory.maximum == Some(ARENA_LIMIT / 65536),
                    "link with --max-memory=6442450944"
                );
                ensure!(
                    memory.initial > ARENA_BASE / 65536,
                    "link with --initial-memory=16842752"
                );
            }
            Payload::GlobalSection(reader) => {
                for global in reader {
                    let global = global?;
                    ensure!(
                        global.ty.content_type == ValType::I64 && !global.ty.shared,
                        "only non-shared i64 globals supported"
                    );
                    globals.push((constant(global.init_expr)?, global.ty.mutable));
                }
            }
            Payload::ExportSection(reader) => exports.extend(
                reader
                    .into_iter()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::CodeSectionEntry(body) => bodies.push(body.range()),
            Payload::DataSection(reader) => {
                for (index, item) in reader.into_iter().enumerate() {
                    let item = item?;
                    if let DataKind::Active {
                        memory_index,
                        offset_expr,
                    } = item.kind
                    {
                        ensure!(memory_index == 0, "multiple memories unsupported");
                        let offset = constant(offset_expr)?;
                        ensure!(
                            offset >= STACK_SIZE as i64
                                && (offset as u64)
                                    .checked_add(item.data.len() as u64)
                                    .is_some_and(|end| end <= STATIC_LIMIT),
                            "active data crosses protected zones"
                        );
                        copies.push((
                            u32::try_from(index)?,
                            offset,
                            u32::try_from(item.data.len())?,
                        ));
                    }
                    data.push(item.data);
                }
            }
            Payload::StartSection { .. } => {
                bail!("start functions require a separately qualified startup profile")
            }
            Payload::TagSection(_) => bail!("exception tags unsupported"),
            Payload::CustomSection(section) => {
                ensure!(
                    !matches!(
                        section.name(),
                        EOP_NAME
                            | PROFILE_NAME
                            | "icp:public enhanced-orthogonal-persistence"
                            | "icp:private icrustmem-memory-profile"
                    ),
                    "already transformed"
                );
                ensure!(
                    !matches!(section.name(), CANDID_NAME | "icp:private candid:service"),
                    "Candid metadata already present"
                );
            }
            _ => {}
        }
    }
    for id in [1, 3, 5, 6, 7, 10] {
        ensure!(
            sections.iter().any(|(present, _)| *present == id),
            "missing required section {id}"
        );
    }
    let mut methods = std::collections::BTreeSet::new();
    for e in &exports {
        if !e.name.starts_with("canister_") {
            continue;
        }
        ensure!(
            e.kind == ExternalKind::Func,
            "IC entrypoint must be a function"
        );
        if let Some(name) = e
            .name
            .strip_prefix("canister_update ")
            .or_else(|| e.name.strip_prefix("canister_query "))
            .or_else(|| e.name.strip_prefix("canister_composite_query "))
        {
            ensure!(methods.insert(name), "duplicate IC method {name}");
            if name.starts_with("<cdk-rsx internal>") {
                ensure!(
                    e.name == "canister_update <cdk-rsx internal> timer_executor",
                    "unknown reserved SDK entrypoint"
                );
                ensure!(
                    exports.iter().any(|e| e.name == "canister_global_timer"),
                    "timer executor requires global timer entrypoint"
                );
            }
        } else {
            ensure!(
                matches!(
                    e.name,
                    "canister_init"
                        | "canister_pre_upgrade"
                        | "canister_post_upgrade"
                        | "canister_inspect_message"
                        | "canister_heartbeat"
                        | "canister_global_timer"
                        | "canister_on_low_wasm_memory"
                ),
                "unknown IC export {}",
                e.name
            );
        }
        let index = e.index as usize;
        let type_index = if index < imported.len() {
            imported[index]
        } else {
            functions[index - imported.len()]
        };
        let ty = &types[type_index as usize];
        ensure!(
            ty.params().is_empty() && ty.results().is_empty(),
            "IC entrypoint {} must have signature () -> ()",
            e.name
        );
    }
    let export = |name: &str| {
        exports
            .iter()
            .find(|e| e.name == name)
            .with_context(|| format!("missing required export {name}"))
    };
    ensure!(
        !exports
            .iter()
            .any(|e| e.name == "canister_query __get_candid_interface_tmp_hack"),
        "obsolete Candid discovery export"
    );
    let global = |name: &str, mutable: bool| -> Result<i64> {
        let e = export(name)?;
        ensure!(e.kind == ExternalKind::Global, "{name} must be a global");
        let &(value, actual_mutable) = globals.get(e.index as usize).context("unknown global")?;
        ensure!(actual_mutable == mutable, "wrong mutability for {name}");
        Ok(value)
    };
    let heap_base = global("__heap_base", false)?;
    let data_end = global("__data_end", false)?;
    ensure!(
        (STACK_SIZE as i64..=STATIC_LIMIT as i64).contains(&heap_base)
            && (STACK_SIZE as i64..=heap_base).contains(&data_end),
        "stack/statics exceed their reserved zone"
    );
    ensure!(
        global("__stack_pointer", true)? == STACK_SIZE as i64,
        "stack pointer does not match profile"
    );
    let startup = |name: &str| -> Result<u32> {
        let e = export(name)?;
        ensure!(e.kind == ExternalKind::Func, "{name} must be a function");
        ensure!(
            (e.index as usize) >= imported.len(),
            "startup must be a defined function"
        );
        let ty = &types[functions[e.index as usize - imported.len()] as usize];
        ensure!(
            ty.params().is_empty() && ty.results().is_empty(),
            "{name} must have signature () -> ()"
        );
        Ok(e.index)
    };
    let original_init = startup("canister_init")?;
    let original_upgrade = startup("canister_post_upgrade")?;
    let void_type = u32::try_from(types.len())?;
    let initializer = u32::try_from(imported.len() + functions.len())?;
    let mut new_types = enc::TypeSection::new();
    for ty in &types {
        let params = ty
            .params()
            .iter()
            .copied()
            .map(enc::ValType::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let results = ty
            .results()
            .iter()
            .copied()
            .map(enc::ValType::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        new_types.ty().function(params, results);
    }
    new_types.ty().function([], []);
    let mut new_functions = enc::FunctionSection::new();
    for index in &functions {
        new_functions.function(*index);
    }
    for _ in 0..3 {
        new_functions.function(void_type);
    }
    let mut new_exports = enc::ExportSection::new();
    for e in &exports {
        let index = match e.name {
            "canister_init" => initializer + 1,
            "canister_post_upgrade" => initializer + 2,
            _ => e.index,
        };
        let kind = match e.kind {
            ExternalKind::Func => enc::ExportKind::Func,
            ExternalKind::Table => enc::ExportKind::Table,
            ExternalKind::Memory => enc::ExportKind::Memory,
            ExternalKind::Global => enc::ExportKind::Global,
            _ => bail!("unsupported export kind"),
        };
        new_exports.export(e.name, kind, index);
    }
    let mut new_data = enc::DataSection::new();
    for bytes in &data {
        new_data.passive(bytes.iter().copied());
    }
    let mut new_code = enc::CodeSection::new();
    for range in &bodies {
        new_code.raw(&raw[range.start as usize..range.end as usize]);
    }
    let mut reset = enc::Function::new([]);
    reset
        .instruction(&enc::Instruction::I64Const(0))
        .instruction(&enc::Instruction::I32Const(0))
        .instruction(&enc::Instruction::I64Const(ARENA_BASE as i64))
        .instruction(&enc::Instruction::MemoryFill(0));
    for &(index, offset, len) in &copies {
        reset
            .instruction(&enc::Instruction::I64Const(offset))
            .instruction(&enc::Instruction::I32Const(0))
            .instruction(&enc::Instruction::I32Const(len as i32))
            .instruction(&enc::Instruction::MemoryInit {
                mem: 0,
                data_index: index,
            })
            .instruction(&enc::Instruction::DataDrop(index));
    }
    reset.instruction(&enc::Instruction::End);
    new_code.function(&reset);
    for original in [original_init, original_upgrade] {
        let mut wrapper = enc::Function::new([]);
        wrapper
            .instruction(&enc::Instruction::Call(initializer))
            .instruction(&enc::Instruction::Call(original))
            .instruction(&enc::Instruction::End);
        new_code.function(&wrapper);
    }
    let manifest = json!({"profile":"icrustmem-retained-wasm64-v1", "memory64":true, "pointer_width":64,
        "stack_bytes":STACK_SIZE,"static_limit":STATIC_LIMIT,"transient_begin":STATIC_LIMIT,
        "transient_end":ARENA_BASE,"durable_begin":ARENA_BASE,"address_limit":ARENA_LIMIT,
        "heap_base":heap_base,"active_data_segments":copies.len(),"startup":"passive-reinitialize-runtime-zone",
        "upgrade_option":"wasm_memory_persistence=keep", "validator":"cdk-rsx-wasm/0.1.0 wasmparser/0.262.0"});
    let mut out = enc::Module::new();
    let mut emitted_data = false;
    for (id, range) in sections {
        match id {
            1 => {
                out.section(&new_types);
            }
            3 => {
                out.section(&new_functions);
            }
            7 => {
                out.section(&new_exports);
            }
            10 => {
                out.section(&enc::DataCountSection {
                    count: u32::try_from(data.len())?,
                });
                out.section(&new_code);
            }
            11 => {
                out.section(&new_data);
                emitted_data = true;
            }
            12 => {}
            _ => {
                out.section(&enc::RawSection {
                    id,
                    data: &raw[range.start as usize..range.end as usize],
                });
            }
        }
    }
    if !emitted_data {
        out.section(&new_data);
    }
    out.section(&enc::CustomSection {
        name: EOP_NAME.into(),
        data: (&[1][..]).into(),
    });
    out.section(&enc::CustomSection {
        name: PROFILE_NAME.into(),
        data: serde_json::to_vec(&manifest)?.into(),
    });
    if let Some(did) = candid {
        ensure!(!did.trim().is_empty(), "empty Candid interface");
        out.section(&enc::CustomSection {
            name: CANDID_NAME.into(),
            data: did.as_bytes().into(),
        });
    }
    let out = out.finish();
    Validator::new_with_features(features())
        .validate_all(&out)
        .context("transformed module failed validation")?;
    if let Some(did) = candid {
        check_candid(&out, did.as_bytes())?;
    }
    Ok((out, manifest))
}

pub fn check_candid(raw: &[u8], expected: &[u8]) -> Result<()> {
    Validator::new_with_features(features()).validate_all(raw)?;
    let program: candid_parser::IDLProg = std::str::from_utf8(expected)?.parse()?;
    let mut env = candid::TypeEnv::new();
    let actor =
        candid_parser::check_prog(&mut env, &program)?.context("Candid must describe a service")?;
    let mut declared = std::collections::BTreeMap::new();
    for (name, ty) in env.as_service(&actor)? {
        ensure!(
            !name.starts_with("<cdk-rsx internal>"),
            "reserved SDK method cannot appear in public Candid"
        );
        let func = env.as_func(ty)?;
        let mode = match func.modes.as_slice() {
            [] => "update",
            [candid::types::FuncMode::Query] => "query",
            [candid::types::FuncMode::CompositeQuery] => "composite_query",
            _ => bail!("unsupported Candid method mode for {name}"),
        };
        declared.insert(name.as_str(), mode);
    }
    let mut exported = std::collections::BTreeMap::new();
    let mut found = 0;
    for p in Parser::new(0).parse_all(raw) {
        match p? {
            Payload::CustomSection(s) if s.name() == CANDID_NAME => {
                ensure!(
                    s.data() == expected,
                    "Candid metadata differs from generated interface"
                );
                found += 1;
            }
            Payload::CustomSection(s) if s.name() == "icp:private candid:service" => {
                bail!("private Candid metadata is not supported")
            }
            Payload::ExportSection(reader) => {
                for e in reader {
                    let e = e?;
                    ensure!(
                        e.name != "canister_query __get_candid_interface_tmp_hack",
                        "obsolete Candid discovery export"
                    );
                    // This exact SDK-owned update accepts a private raw timer ID and
                    // authenticates self-calls. It is not a public Candid endpoint.
                    // transform() still checks its Wasm signature and uniqueness.
                    if e.name == "canister_update <cdk-rsx internal> timer_executor" {
                        continue;
                    }
                    for mode in ["query", "update", "composite_query"] {
                        if let Some(name) = e.name.strip_prefix(&format!("canister_{mode} ")) {
                            ensure!(
                                exported.insert(name, mode).is_none(),
                                "duplicate method export {name}"
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
    ensure!(found == 1, "expected exactly one public Candid section");
    ensure!(
        declared == exported,
        "Candid methods/modes differ from Wasm exports: declared {declared:?}, exported {exported:?}"
    );
    Ok(())
}

/// Count emitted vector operators, for build comparisons rather than runtime dispatch.
pub fn inspect(raw: &[u8]) -> Result<Value> {
    Validator::new_with_features(features()).validate_all(raw)?;
    let mut simd = 0;
    let mut total = 0;
    for p in Parser::new(0).parse_all(raw) {
        if let Payload::CodeSectionEntry(body) = p? {
            let mut reader = body.get_operators_reader()?;
            while !reader.eof() {
                let offset = reader.original_position() as usize;
                reader.read()?;
                total += 1;
                // The validated 0xfd opcode prefix identifies SIMD operators.
                if raw[offset] == 0xfd {
                    simd += 1;
                }
            }
        }
    }
    Ok(json!({"bytes":raw.len(),"operators":total,"simd_operators":simd}))
}
