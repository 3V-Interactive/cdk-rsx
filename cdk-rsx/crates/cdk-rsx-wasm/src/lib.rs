//! Build-time validation and controlled startup for the cdk-rsx memory profile.
use anyhow::{Context, Result, bail, ensure};
use cdk_rsx_platform::profile;
use cdk_rsx_platform::profile::MemoryProfile;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use wasm_encoder as enc;
use wasmparser::{
    DataKind, ExternalKind, FuncType, Operator, Parser, Payload, TypeRef, ValType, Validator,
    WasmFeatures,
};

mod command;
mod compatibility_inventory;
mod wire_runtime;
pub use command::{COMMAND_HELP, run as command, write_wire_bindings};
pub mod origin;
pub use compatibility_inventory::inventory as compatibility;
pub use wire_runtime::{WireNode, wire_node, write_wire_javascript};

pub const STACK_SIZE: u64 = profile::STACK_SIZE as u64;
pub const STATIC_LIMIT: u64 = profile::STATIC_LIMIT as u64;
pub const EOP_NAME: &str = "icp:private enhanced-orthogonal-persistence";
pub const PROFILE_NAME: &str = "icp:public cdk-rsx-memory-profile";
pub const WIRE_NAME: &str = "icp:public cdk-rsx:wire";
/// Compiler-emitted controlled-protocol method names, excluded from public Wire interface.
pub const RAW_METHODS_NAME: &str = "cdk-rsx:raw-methods";
/// Closed typed-root lifecycle hook, consumed by the startup transformer.
pub const ABI_ADMIT_EXPORT: &str = "__cdk_rsx_memory_abi_admit";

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

/// Select artifact geometry from its declared memory, never the native tool's
/// COMPILED_PROFILE. This scan reads section headers, not function operators.
fn memory_profile(raw: &[u8]) -> Result<MemoryProfile> {
    let mut memory = None;
    for payload in Parser::new(0).parse_all(raw) {
        match payload? {
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    ensure!(
                        !matches!(import?.ty, TypeRef::Memory(_)),
                        "imported memory unsupported"
                    );
                }
            }
            Payload::MemorySection(reader) => {
                for item in reader {
                    ensure!(memory.is_none(), "exactly one user memory required");
                    memory = Some(item?);
                }
            }
            _ => {}
        }
    }
    let memory = memory.context("exactly one user memory required")?;
    ensure!(
        !memory.shared && memory.page_size_log2.is_none(),
        "non-shared memory with ordinary pages required"
    );
    Ok(if memory.memory64 {
        MemoryProfile::Wasm64
    } else {
        MemoryProfile::Wasm32
    })
}

fn pointer_type(profile: MemoryProfile) -> ValType {
    match profile {
        MemoryProfile::Wasm32 => ValType::I32,
        MemoryProfile::Wasm64 => ValType::I64,
    }
}

fn constant(expr: wasmparser::ConstExpr<'_>, profile: MemoryProfile) -> Result<u64> {
    let mut ops = expr.get_operators_reader();
    let value = match (profile, ops.read()?) {
        (MemoryProfile::Wasm32, Operator::I32Const { value }) => u64::from(value as u32),
        (MemoryProfile::Wasm64, Operator::I64Const { value }) => value as u64,
        _ => bail!("constant i{} initializer required", profile.pointer_width()),
    };
    ensure!(
        matches!(ops.read()?, Operator::End) && ops.eof(),
        "unsupported constant expression"
    );
    Ok(value)
}

fn address(profile: MemoryProfile, value: u64) -> Result<enc::Instruction<'static>> {
    Ok(match profile {
        MemoryProfile::Wasm32 => enc::Instruction::I32Const(u32::try_from(value)? as i32),
        MemoryProfile::Wasm64 => enc::Instruction::I64Const(i64::try_from(value)?),
    })
}

fn memory_size_u64(body: &mut enc::Function, profile: MemoryProfile) {
    body.instruction(&enc::Instruction::MemorySize(0));
    if profile == MemoryProfile::Wasm32 {
        body.instruction(&enc::Instruction::I64ExtendI32U);
    }
}

/// Only ABI-sized operands follow the module's memory width. Fixed quantities
/// and all stable64 operands retain their specified widths on both profiles.
fn check_import(name: &str, ty: &FuncType, profile: MemoryProfile) -> Result<()> {
    use ValType::{I32, I64};
    let p = pointer_type(profile);
    let (params, results): (&[ValType], &[ValType]) = match name {
        "msg_arg_data_size"
        | "msg_caller_size"
        | "msg_caller_info_data_size"
        | "msg_caller_info_signer_size"
        | "msg_reject_msg_size"
        | "canister_self_size"
        | "subnet_self_size"
        | "msg_method_name_size"
        | "root_key_size"
        | "data_certificate_size"
        | "env_var_count" => (&[], &[p]),
        "msg_deadline" | "canister_version" | "time" | "stable64_size" => (&[], &[I64]),
        "msg_arg_data_copy"
        | "msg_caller_copy"
        | "msg_caller_info_data_copy"
        | "msg_caller_info_signer_copy"
        | "msg_reject_msg_copy"
        | "canister_self_copy"
        | "subnet_self_copy"
        | "msg_method_name_copy"
        | "root_key_copy"
        | "data_certificate_copy"
        | "cost_http_request_v2" => (&[p, p, p], &[]),
        "msg_cycles_accept128" | "cycles_burn128" | "cost_call" | "cost_http_request" => {
            (&[I64, I64, p], &[])
        }
        "stable64_read" | "stable64_write" => (&[I64, I64, I64], &[]),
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
        | "certified_data_set"
        | "debug_print"
        | "trap" => (&[p, p], &[]),
        "call_cycles_add128" => (&[I64, I64], &[]),
        "msg_reply" | "accept_message" => (&[], &[]),
        "msg_cycles_available128"
        | "msg_cycles_refunded128"
        | "canister_cycle_balance128"
        | "canister_liquid_cycle_balance128"
        | "cost_create_canister" => (&[p], &[]),
        "call_new" => (&[p, p, p, p, p, p, p, p], &[]),
        "call_with_best_effort_response" => (&[I32], &[]),
        "global_timer_set" | "stable64_grow" => (&[I64], &[I64]),
        "env_var_name_size" => (&[p], &[p]),
        "performance_counter" => (&[I32], &[I64]),
        "is_controller" | "env_var_name_exists" => (&[p, p], &[I32]),
        "cost_sign_with_ecdsa" | "cost_sign_with_schnorr" | "cost_vetkd_derive_key" => {
            (&[p, p, I32, p], &[I32])
        }
        "env_var_name_copy" => (&[p, p, p, p], &[]),
        "env_var_value_size" => (&[p, p], &[p]),
        "env_var_value_copy" => (&[p, p, p, p, p], &[]),
        _ => bail!("unsupported ic0 import {name}"),
    };
    ensure!(
        ty.params() == params && ty.results() == results,
        "wrong wasm{} IC signature for ic0.{name}",
        profile.pointer_width()
    );
    Ok(())
}

pub mod page_profile;

/// Prepare the closed typed-root lifecycle. Compiled catalog admission runs
/// after fresh static replay and before retained allocator/module pointers.
/// Diagnostic names remain in the raw host artifact, outside the installed image.
pub fn transform(raw: &[u8], wire: Option<&str>) -> Result<(Vec<u8>, Value)> {
    transform_impl(raw, wire, false)
}

/// Prepare while retaining the custom name section for canister backtraces.
pub fn transform_with_names(raw: &[u8], wire: Option<&str>) -> Result<(Vec<u8>, Value)> {
    transform_impl(raw, wire, true)
}

fn transform_impl(raw: &[u8], wire: Option<&str>, keep_names: bool) -> Result<(Vec<u8>, Value)> {
    page_profile::check_final(raw)?;
    Validator::new_with_features(features())
        .validate_all(raw)
        .context("input is not valid for the IC feature profile")?;
    let memory_profile = memory_profile(raw)?;
    let initial_memory = profile::INITIAL_MEMORY;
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
        if let Some(section) = payload.as_section()
            && (keep_names || !matches!(&payload, Payload::CustomSection(s) if s.name() == "name"))
        {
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
                    check_import(import.name, &types[index as usize], memory_profile)?;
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
                    !memory.shared && memory.page_size_log2.is_none(),
                    "non-shared memory with ordinary pages required"
                );
                ensure!(
                    memory.maximum
                        == Some(memory_profile.address_limit() / profile::WASM_PAGE as u64),
                    "link with --max-memory={}",
                    memory_profile.address_limit()
                );
                ensure!(
                    memory.initial == initial_memory as u64 / profile::WASM_PAGE as u64,
                    "link with --initial-memory={}",
                    initial_memory
                );
            }
            Payload::GlobalSection(reader) => {
                for global in reader {
                    let global = global?;
                    ensure!(
                        global.ty.content_type == pointer_type(memory_profile) && !global.ty.shared,
                        "only non-shared i{} globals supported",
                        memory_profile.pointer_width()
                    );
                    globals.push((
                        constant(global.init_expr, memory_profile)?,
                        global.ty.mutable,
                    ));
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
                        let offset = constant(offset_expr, memory_profile)?;
                        ensure!(
                            offset >= profile::STATIC_DATA_BASE as u64
                                && offset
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
                            | "icp:private cdk-rsx-memory-profile"
                    ),
                    "already transformed"
                );
                ensure!(
                    !matches!(
                        section.name(),
                        WIRE_NAME | "icp:private candid:service" | "icp:public candid:service"
                    ),
                    "public interface metadata already present"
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
        exports.iter().find(|e| e.name == name).with_context(|| {
            if name == ABI_ADMIT_EXPORT {
                format!(
                    "missing required export {name}. Use `#[cdk_rsx::root(state = ...)]` \
                     to generate the admission export, as shown in Quickstart."
                )
            } else {
                format!("missing required export {name}")
            }
        })
    };
    ensure!(
        !exports
            .iter()
            .any(|e| e.name == "canister_query __get_candid_interface_tmp_hack"),
        "obsolete Candid discovery export"
    );
    let global = |name: &str, mutable: bool| -> Result<u64> {
        let e = export(name)?;
        ensure!(e.kind == ExternalKind::Global, "{name} must be a global");
        let &(value, actual_mutable) = globals.get(e.index as usize).context("unknown global")?;
        ensure!(actual_mutable == mutable, "wrong mutability for {name}");
        Ok(value)
    };
    let heap_base = global("__heap_base", false)?;
    let data_end = global("__data_end", false)?;
    ensure!(
        (profile::STATIC_DATA_BASE as u64..=STATIC_LIMIT).contains(&heap_base)
            && (profile::STATIC_DATA_BASE as u64..=heap_base).contains(&data_end),
        "stack/statics exceed their reserved zone"
    );
    // The linker includes zero-initialized BSS/TLS in __data_end even when
    // those bytes have no active data segment. Prove every initializer agrees
    // with that bound before using it to restrict startup writes.
    ensure!(
        copies.iter().all(|&(_, offset, len)| offset
            .checked_add(u64::from(len))
            .is_some_and(|end| end <= data_end as u64)),
        "active data exceeds __data_end"
    );
    ensure!(
        global("__stack_pointer", true)? == STACK_SIZE,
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
    // KEEP with skip_pre_upgrade must fail the clean-marker check.
    startup("canister_pre_upgrade")?;
    let e = export(ABI_ADMIT_EXPORT)?;
    ensure!(
        e.kind == ExternalKind::Func && e.index as usize >= imported.len(),
        "{ABI_ADMIT_EXPORT} must be a defined function"
    );
    let ty = &types[functions[e.index as usize - imported.len()] as usize];
    ensure!(
        ty.params() == [ValType::I32] && ty.results() == [ValType::I32],
        "{ABI_ADMIT_EXPORT} must have signature (i32) -> i32"
    );
    let abi_admit = e.index;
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
        if e.name == ABI_ADMIT_EXPORT {
            continue;
        }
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
    // Reset the private SDK-control gap and current statics, including BSS,
    // then replay initialized data. No initializer may occupy the control gap. The
    // new instance supplies fresh globals (including its stack pointer). Rust
    // initializes stack values before reading them, so old stack bytes and the
    // unused static tail do not need clearing. Runtime payloads remain
    // unreachable after allocator ownership recovery.
    let mut reset = enc::Function::new([]);
    let reset_bytes = data_end - STACK_SIZE;
    if reset_bytes != 0 {
        reset
            .instruction(&address(memory_profile, STACK_SIZE)?)
            .instruction(&enc::Instruction::I32Const(0))
            .instruction(&address(memory_profile, reset_bytes)?)
            .instruction(&enc::Instruction::MemoryFill(0));
    }
    for &(index, offset, len) in &copies {
        reset
            .instruction(&address(memory_profile, offset)?)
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
    for (is_upgrade, original) in [(false, original_init), (true, original_upgrade)] {
        let mut wrapper = enc::Function::new([]);
        if is_upgrade {
            guard_bootstrap(&mut wrapper, memory_profile)?;
            guard_clean_shutdown(&mut wrapper, memory_profile)?;
        }
        wrapper.instruction(&enc::Instruction::Call(initializer));
        wrapper
            .instruction(&enc::Instruction::I32Const(i32::from(is_upgrade)))
            .instruction(&enc::Instruction::Call(abi_admit))
            .instruction(&enc::Instruction::I32Const(1))
            .instruction(&enc::Instruction::I32Ne)
            .instruction(&enc::Instruction::If(enc::BlockType::Empty))
            .instruction(&enc::Instruction::Unreachable)
            .instruction(&enc::Instruction::End);
        wrapper
            .instruction(&enc::Instruction::Call(original))
            .instruction(&enc::Instruction::End);
        new_code.function(&wrapper);
    }
    let manifest = json!({"profile":format!("cdk-rsx-shared-pages-wasm{}-v2", memory_profile.pointer_width()),
        "memory64":memory_profile == MemoryProfile::Wasm64, "pointer_width":memory_profile.pointer_width(),
        "stack_bytes":STACK_SIZE,"hot_control_base":profile::HOT_CONTROL_BASE,
        "hot_control_bytes":profile::HOT_CONTROL_BYTES,"static_data_base":profile::STATIC_DATA_BASE,"static_limit":STATIC_LIMIT,"control_base":profile::CONTROL_BASE,
        "page_size":profile::WASM_PAGE,"address_limit":memory_profile.address_limit(),
        "initial_memory_bytes":initial_memory,
        "heap_base":heap_base,"active_data_segments":copies.len(),"startup":"guard-bootstrap-then-passive-reinitialize-statics",
        "data_end":data_end,"startup_reset_offset":STACK_SIZE,"startup_reset_bytes":reset_bytes,
        "platform_format":memory_profile.platform_format(),"bootstrap_address":profile::BOOTSTRAP_BASE,
        "upgrade_option":"wasm_memory_persistence=keep",
        "validator":concat!("cdk-rsx-wasm/", env!("CARGO_PKG_VERSION"), " wasmparser/0.262.0"),
        "raw_methods":raw_methods(raw)?});
    let mut manifest = manifest;
    manifest["startup"] =
        json!("guard-bootstrap-and-clean-then-static-replay-then-catalog-admission");
    manifest["typed_root"] = json!({
        "contract": "cdk-rsx-closed-catalog-v1",
        "handoff_policy": "quiescent-owners-runtime-recovery-v1",
        "clean_marker_address": profile::BOOTSTRAP_BASE + profile::ROOT_CLEAN_MARKER_OFFSET,
        "clean_marker_magic": profile::ROOT_CLEAN_MARKER_MAGIC,
        "saved_catalog_address": profile::BOOTSTRAP_BASE + profile::ROOT_CATALOG_OFFSET,
        "admission_hook": ABI_ADMIT_EXPORT,
        "digest_check": "after-new-static-replay-before-retained-pointers",
        "target_publication": "root-lifecycle-after-successful-conversion"
    });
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
    if let Some(did) = wire {
        ensure!(!did.trim().is_empty(), "empty Wire interface");
        let interface: Value = serde_json::from_str(did)?;
        out.section(&enc::CustomSection {
            name: WIRE_NAME.into(),
            data: serde_json::to_vec(&interface)?.into(),
        });
    }
    let out = out.finish();
    Validator::new_with_features(features())
        .validate_all(&out)
        .context("transformed module failed validation")?;
    if let Some(did) = wire {
        check_wire(&out, did.as_bytes())?;
    }
    Ok((out, manifest))
}

/// Runs without Rust statics, allocator, data segments, or runtime services.
/// The IC rolls back a rejected upgrade; this establishes the physical contract
/// before startup is allowed to interpret the retained image. Typed roots perform
/// their additional compiled catalog check after new static replay, before any
/// retained allocator/module pointer is opened.
fn guard_bootstrap(body: &mut enc::Function, profile: MemoryProfile) -> Result<()> {
    fn reject_if(body: &mut enc::Function) {
        body.instruction(&enc::Instruction::If(enc::BlockType::Empty))
            .instruction(&enc::Instruction::Unreachable)
            .instruction(&enc::Instruction::End);
    }
    fn load(
        body: &mut enc::Function,
        profile: MemoryProfile,
        base: usize,
        offset: usize,
    ) -> Result<()> {
        body.instruction(&address(profile, base as u64)?)
            .instruction(&enc::Instruction::I64Load(enc::MemArg {
                offset: offset as u64,
                align: 3,
                memory_index: 0,
            }));
        Ok(())
    }
    fn expect(
        body: &mut enc::Function,
        profile: MemoryProfile,
        base: usize,
        offset: usize,
        expected: u64,
    ) -> Result<()> {
        load(body, profile, base, offset)?;
        body.instruction(&enc::Instruction::I64Const(expected as i64))
            .instruction(&enc::Instruction::I64Ne);
        reject_if(body);
        Ok(())
    }
    fn complementary(
        body: &mut enc::Function,
        profile: MemoryProfile,
        base: usize,
        offset: usize,
    ) -> Result<()> {
        load(body, profile, base, offset)?;
        load(body, profile, base, offset + 8)?;
        body.instruction(&enc::Instruction::I64Xor)
            .instruction(&enc::Instruction::I64Const(-1))
            .instruction(&enc::Instruction::I64Ne);
        reject_if(body);
        Ok(())
    }
    let bootstrap_pages = 1;
    let minimum = profile::BOOTSTRAP_BASE / profile::WASM_PAGE + bootstrap_pages;
    memory_size_u64(body, profile);
    body.instruction(&enc::Instruction::I64Const(minimum as i64))
        .instruction(&enc::Instruction::I64LtU);
    reject_if(body);
    memory_size_u64(body, profile);
    body.instruction(&enc::Instruction::I64Const(
        (profile.address_limit() / profile::WASM_PAGE as u64) as i64,
    ))
    .instruction(&enc::Instruction::I64GtU);
    reject_if(body);
    // Admit only this geometry. Anchor and provider facts are checked together
    // before any reset or Rust call; a payload resembling an anchor is insufficient.
    for (offset, expected) in profile.anchor_words() {
        expect(body, profile, profile::BOOTSTRAP_BASE, offset, expected)?;
    }
    for (offset, expected) in profile.provider_words() {
        expect(body, profile, profile::PROVIDER_HEADER, offset, expected)?;
    }
    expect(
        body,
        profile,
        profile::CONTROL_BASE,
        512,
        profile::BOOTSTRAP_PAGE as u64,
    )?;
    expect(
        body,
        profile,
        profile::CONTROL_BASE,
        520,
        bootstrap_pages as u64,
    )?;
    expect(body, profile, profile::PROVIDER_HEADER, 16, 1)?;
    expect(body, profile, profile::PROVIDER_HEADER, 24, !1)?;
    complementary(body, profile, profile::PROVIDER_HEADER, 0)?;
    load(body, profile, profile::PROVIDER_HEADER, 0)?;
    memory_size_u64(body, profile);
    body.instruction(&enc::Instruction::I64Const(
        (profile::CONTROL_BASE / profile::WASM_PAGE) as i64,
    ))
    .instruction(&enc::Instruction::I64Sub)
    .instruction(&enc::Instruction::I64Ne);
    reject_if(body);
    complementary(body, profile, profile::BOOTSTRAP_BASE, 16)?;
    load(body, profile, profile::BOOTSTRAP_BASE, 16)?;
    body.instruction(&enc::Instruction::I64Const(
        profile::STORE_ROOT_BYTES as i64,
    ))
    .instruction(&enc::Instruction::I64LtU);
    reject_if(body);
    load(body, profile, profile::BOOTSTRAP_BASE, 16)?;
    memory_size_u64(body, profile);
    body.instruction(&enc::Instruction::I64Const(profile::WASM_PAGE as i64))
        .instruction(&enc::Instruction::I64Mul)
        .instruction(&enc::Instruction::I64Const(profile::CONTROL_BASE as i64))
        .instruction(&enc::Instruction::I64Sub)
        .instruction(&enc::Instruction::I64GtU);
    reject_if(body);
    Ok(())
}

/// Fixed-format check only: no Rust/global/static/allocator access before replay.
fn guard_clean_shutdown(body: &mut enc::Function, profile: MemoryProfile) -> Result<()> {
    let marker = address(
        profile,
        (profile::BOOTSTRAP_BASE + profile::ROOT_CLEAN_MARKER_OFFSET) as u64,
    )?;
    body.instruction(&marker)
        .instruction(&enc::Instruction::I64Load(enc::MemArg {
            offset: 0,
            align: 3,
            memory_index: 0,
        }))
        .instruction(&enc::Instruction::I64Const(
            profile::ROOT_CLEAN_MARKER_MAGIC as i64,
        ))
        .instruction(&enc::Instruction::I64Ne)
        .instruction(&enc::Instruction::If(enc::BlockType::Empty))
        .instruction(&enc::Instruction::Unreachable)
        .instruction(&enc::Instruction::End)
        // A successful KEEP consumes the preparation independently of the original
        // lifecycle's SDK macros. A rejected install restores it with IC rollback.
        .instruction(&marker)
        .instruction(&enc::Instruction::I64Const(0))
        .instruction(&enc::Instruction::I64Store(enc::MemArg {
            offset: 0,
            align: 3,
            memory_index: 0,
        }));
    Ok(())
}

/// Read compiler-emitted raw endpoint metadata. Each declaration must still
/// match an actual callable export and must never also appear in public Wire interface.
pub fn raw_methods(raw: &[u8]) -> Result<std::collections::BTreeMap<String, String>> {
    let mut methods = std::collections::BTreeMap::new();
    for payload in Parser::new(0).parse_all(raw) {
        if let Payload::CustomSection(section) = payload? {
            if section.name() != RAW_METHODS_NAME {
                continue;
            }
            let text =
                std::str::from_utf8(section.data()).context("invalid raw method metadata")?;
            ensure!(text.ends_with('\n'), "unterminated raw method metadata");
            for line in text.lines() {
                let (mode, name) = line
                    .split_once('\t')
                    .context("invalid raw method declaration")?;
                ensure!(
                    matches!(mode, "query" | "update" | "composite_query"),
                    "invalid raw method mode"
                );
                ensure!(
                    !name.is_empty() && !name.contains(['\t', '\r']),
                    "invalid raw method name"
                );
                ensure!(
                    methods.insert(name.to_owned(), mode.to_owned()).is_none(),
                    "duplicate raw method declaration {name}"
                );
            }
        }
    }
    Ok(methods)
}

/// Parse and validate the generated host-only Wire interface.
pub fn wire_interface(bytes: &[u8]) -> Result<Value> {
    let value: Value = serde_json::from_slice(bytes)?;
    ensure!(
        value["format"] == "cdk-rsx-wire-v1" && value["encoding"] == "postcard",
        "unsupported Wire interface format"
    );
    let types: std::collections::BTreeMap<String, Value> =
        serde_json::from_value(value["types"].clone())?;
    let methods = value["methods"]
        .as_array()
        .context("Wire methods must be an array")?;
    for method in methods {
        let name = method["name"].as_str().context("Wire method name")?;
        cdk_rsx_wire::typescript::validate_method_name(name)
            .map_err(|reason| anyhow::anyhow!("invalid Wire schema: {reason}"))?;
        ensure!(
            !types.contains_key(name),
            "invalid Wire schema: method '{name}' conflicts with a registered Wire type name"
        );
    }
    cdk_rsx_wire::typescript::generate_method_registry(
        &types,
        methods,
        "./wire-runtime.mjs",
        &Default::default(),
        |report| eprint!("{report}"),
    )
    .map_err(|e| anyhow::anyhow!("invalid Wire schema: {e:?}"))?;
    let validate_limits = |m: &Value, side: &str| -> Result<()> {
        let bytes = m[format!("{side}Bytes")]
            .as_u64()
            .context("Wire resource limit")?;
        ensure!(
            bytes <= (1u64 << 53) - 1,
            "Wire resource limit exceeds JavaScript integer range"
        );
        ensure!(bytes > 0, "invalid Wire limits");
        Ok(())
    };
    for m in methods {
        for side in ["request", "response"] {
            validate_limits(m, side)?;
        }
    }
    if !value["constructor"].is_null() {
        let constructor = &value["constructor"];
        ensure!(
            constructor.is_object(),
            "Wire constructor must be an object or null"
        );
        validate_limits(constructor, "request")?;
        ensure!(
            constructor["request"]["k"] == "extension-tuple"
                && constructor["request"]["items"]
                    .as_array()
                    .is_some_and(|items| items.len() == 1),
            "Wire constructor requires one logical argument tuple inside a sparse root"
        );
        cdk_rsx_wire::typescript::validate_payload_schema(&types, &constructor["request"])
            .map_err(|e| anyhow::anyhow!("invalid Wire constructor: {e:?}"))?;
    }
    Ok(value)
}

/// Emit the schema-derived TypeScript codec module. Runtime code is shared.
pub fn wire_bindings(bytes: &[u8]) -> Result<String> {
    wire_bindings_with_runtime(bytes, "./wire-runtime.mjs")
}

/// Emit bindings with the selected runtime import, preserving all schema labels.
pub fn wire_bindings_with_runtime(bytes: &[u8], runtime_module: &str) -> Result<String> {
    let value = wire_interface(bytes)?;
    let types = serde_json::from_value(value["types"].clone())?;
    cdk_rsx_wire::typescript::generate_method_registry(
        &types,
        value["methods"].as_array().unwrap(),
        runtime_module,
        &Default::default(),
        |report| eprint!("{report}"),
    )
    .map_err(|e| anyhow::anyhow!("invalid Wire schema: {e:?}"))
}

pub fn check_wire(raw: &[u8], expected: &[u8]) -> Result<()> {
    check_wire_inner(raw, expected, false).map(|_| ())
}

/// Export the typed Wire contracts from the descriptor embedded in this Wasm.
pub fn wire_manifest(wasm: &[u8], descriptor: &[u8]) -> Result<Value> {
    let (interface, raw_methods) = check_wire_inner(wasm, descriptor, false)?;
    let types = serde_json::from_value(interface["types"].clone())?;
    let methods =
        cdk_rsx_wire::typescript::api_manifests(&types, interface["methods"].as_array().unwrap())
            .map_err(|error| anyhow::anyhow!("could not export IC Wire contracts: {error:?}"))?;
    Ok(json!({
        "format": "cdk-rsx-wire-manifest-v1",
        "framing": {"encoding": "postcard", "header_bytes": 0, "routing": "ic-method-name"},
        "methods": methods,
        "constructor": interface["constructor"],
        "sdk_types": types,
        "raw_methods": raw_methods,
    }))
}

fn check_wire_inner(
    raw: &[u8],
    expected: &[u8],
    allow_pending_profile: bool,
) -> Result<(Value, BTreeMap<String, String>)> {
    if !allow_pending_profile {
        page_profile::check_final(raw)?;
    }
    Validator::new_with_features(features()).validate_all(raw)?;
    let interface = wire_interface(expected)?;
    let mut declared = std::collections::BTreeMap::new();
    for method in interface["methods"].as_array().unwrap() {
        let name = method["name"].as_str().context("method name")?;
        let mode = method["mode"].as_str().context("method mode")?;
        ensure!(
            !name.starts_with("<cdk-rsx internal>"),
            "reserved SDK method cannot appear in public Wire interface"
        );
        ensure!(
            declared.insert(name.to_owned(), mode.to_owned()).is_none(),
            "duplicate Wire method {name}"
        );
    }
    let untyped = raw_methods(raw)?;
    for (name, mode) in &untyped {
        ensure!(
            !declared.contains_key(name),
            "raw method {name} must not appear in public Wire interface"
        );
        declared.insert(name.clone(), mode.clone());
    }
    let mut exported = std::collections::BTreeMap::new();
    let mut found = 0;
    for p in Parser::new(0).parse_all(raw) {
        match p? {
            Payload::CustomSection(s) if s.name() == WIRE_NAME => {
                ensure!(
                    serde_json::from_slice::<Value>(s.data())? == interface,
                    "Wire metadata differs from generated interface"
                );
                found += 1;
            }
            Payload::CustomSection(s)
                if matches!(
                    s.name(),
                    "icp:private candid:service" | "icp:public candid:service"
                ) =>
            {
                bail!("Candid metadata is not supported")
            }
            Payload::ExportSection(reader) => {
                for e in reader {
                    let e = e?;
                    ensure!(
                        e.name != "canister_query __get_candid_interface_tmp_hack",
                        "obsolete Candid discovery export"
                    );
                    for mode in ["query", "update", "composite_query"] {
                        if let Some(name) = e.name.strip_prefix(&format!("canister_{mode} ")) {
                            ensure!(
                                exported.insert(name.to_owned(), mode.to_owned()).is_none(),
                                "duplicate method export {name}"
                            );
                        }
                    }
                }
            }
            _ => {}
        }
    }
    ensure!(
        found == 1,
        "expected exactly one public Wire interface section"
    );
    ensure!(
        declared == exported,
        "public Wire interface plus raw methods/modes differ from Wasm exports: declared {declared:?}, exported {exported:?}"
    );
    Ok((interface, untyped))
}

/// Count emitted vector operators, for build comparisons rather than runtime dispatch.
pub fn inspect(raw: &[u8]) -> Result<Value> {
    page_profile::check_final(raw)?;
    Validator::new_with_features(features()).validate_all(raw)?;
    let profile = memory_profile(raw)?;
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
    Ok(
        json!({"bytes":raw.len(),"operators":total,"simd_operators":simd,"raw_methods":raw_methods(raw)?,
            "memory64":profile == MemoryProfile::Wasm64,"pointer_width":profile.pointer_width()}),
    )
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    #[test]
    fn memory32_constants_preserve_unsigned_bits_and_reject_narrowing_overflow() {
        let raw = wat::parse_str("(module (global i32 (i32.const -1)))").unwrap();
        for payload in Parser::new(0).parse_all(&raw) {
            if let Payload::GlobalSection(globals) = payload.unwrap() {
                let global = globals.into_iter().next().unwrap().unwrap();
                assert_eq!(
                    constant(global.init_expr, MemoryProfile::Wasm32).unwrap(),
                    u32::MAX as u64
                );
            }
        }
        assert!(matches!(
            address(MemoryProfile::Wasm32, u32::MAX as u64).unwrap(),
            enc::Instruction::I32Const(-1)
        ));
        assert!(address(MemoryProfile::Wasm32, 1u64 << 32).is_err());
    }
}
