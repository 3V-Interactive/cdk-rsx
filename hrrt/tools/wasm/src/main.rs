//! Plain heap artifact packaging, with an explicit optional page diagnostic.
use anyhow::{Context, Result, ensure};
use std::{borrow::Cow, env, fs};
use wasm_encoder::{CustomSection, Encode, Section};
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    ensure!(
        args.len() == 3 || (args.len() == 4 && args[3] == "--page-profile"),
        "usage: hrrt-wasm INPUT.wasm INPUT.wire.json OUTPUT.wasm [--page-profile]"
    );
    let mut wasm = fs::read(&args[0]).context("read raw Wasm")?;
    let interface = fs::read(&args[1]).context("read generated Wire interface")?;
    let section = CustomSection {
        name: Cow::Borrowed(cdk_rsx_wasm::WIRE_NAME),
        data: Cow::Borrowed(&interface),
    };
    wasm.push(section.id());
    section.encode(&mut wasm);
    let pages = if args.len() == 4 {
        let (profiled, receipt) = cdk_rsx_wasm::page_profile::instrument(&wasm)?;
        wasm = profiled;
        Some(receipt)
    } else {
        None
    };
    cdk_rsx_wasm::check_wire(&wasm, &interface)?;
    validate_entrypoints(&wasm)?;
    validate_heap_layout(&wasm)?;
    fs::write(&args[2], wasm).context("write checked heap Wasm")?;
    if let Some(pages) = pages {
        let path = std::path::Path::new(&args[2]).with_extension("pages.json");
        fs::write(path, serde_json::to_vec_pretty(&pages)?)?;
    }
    Ok(())
}

/// Ordinary heap code still shares the SDK's fixed executor control interval.
/// Inspect actual linker output before publishing; no startup clearing or
/// persistence transformation may repair overlapping application statics.
fn validate_heap_layout(wasm: &[u8]) -> Result<()> {
    use cdk_rsx_platform::profile;
    use wasmparser::{DataKind, ExternalKind, Parser, Payload, TypeRef};
    let hot_start = profile::HOT_CONTROL_BASE as u64;
    let hot_end = hot_start + profile::HOT_CONTROL_BYTES as u64;
    let data_base = profile::STATIC_DATA_BASE as u64;
    let mut globals = Vec::new();
    let mut exports = Vec::new();
    let mut data_ranges = Vec::new();
    let mut memories = Vec::new();
    for payload in Parser::new(0).parse_all(wasm) {
        match payload? {
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    match import?.ty {
                        TypeRef::Global(_) => globals.push(None),
                        TypeRef::Memory(_) => anyhow::bail!("ordinary heap must not import memory"),
                        _ => {}
                    }
                }
            }
            Payload::GlobalSection(reader) => {
                for global in reader {
                    let global = global?;
                    let value = match global.ty.content_type {
                        wasmparser::ValType::I32 | wasmparser::ValType::I64 => {
                            Some(const_address(&global.init_expr)?)
                        }
                        _ => None,
                    };
                    globals.push(value);
                }
            }
            Payload::MemorySection(reader) => {
                for memory in reader {
                    memories.push(memory?);
                }
            }
            Payload::ExportSection(reader) => {
                for export in reader {
                    let export = export?;
                    if export.kind == ExternalKind::Global {
                        exports.push((export.name, export.index));
                    }
                }
            }
            Payload::DataSection(reader) => {
                for data in reader {
                    let data = data?;
                    if let DataKind::Active {
                        memory_index,
                        offset_expr,
                    } = data.kind
                    {
                        ensure!(memory_index == 0, "heap data must use the primary memory");
                        let start = const_address(&offset_expr)?;
                        let end = start
                            .checked_add(data.data.len() as u64)
                            .context("heap data range overflow")?;
                        data_ranges.push((start, end));
                    }
                }
            }
            _ => {}
        }
    }
    let address = |name| -> Result<u64> {
        let index = exports
            .iter()
            .find(|(export, _)| *export == name)
            .with_context(|| format!("heap Wasm must export {name}"))?
            .1;
        globals
            .get(index as usize)
            .copied()
            .flatten()
            .with_context(|| format!("heap global {name} must have a constant address"))
    };
    ensure!(
        address("__stack_pointer")? == profile::STACK_SIZE as u64,
        "heap stack must end at the SDK hot-control boundary"
    );
    let data_end = address("__data_end")?;
    let heap_base = address("__heap_base")?;
    ensure!(
        data_end >= data_base,
        "heap static data ends inside SDK control storage"
    );
    ensure!(
        heap_base >= data_end && heap_base >= hot_end,
        "ordinary heap must start after application data and SDK control storage"
    );
    ensure!(
        memories.len() == 1 && memories[0].memory64,
        "ordinary heap requires one defined wasm64 memory"
    );
    ensure!(
        heap_base <= memories[0].initial * profile::WASM_PAGE as u64,
        "ordinary heap must start within the initial memory"
    );
    for (start, end) in data_ranges {
        ensure!(
            end <= hot_start || start >= hot_end,
            "active heap data overlaps SDK hot-control storage"
        );
        ensure!(
            start >= data_base,
            "active heap data overlaps stack storage"
        );
        ensure!(end <= data_end, "active heap data exceeds __data_end");
    }
    Ok(())
}

fn const_address(expression: &wasmparser::ConstExpr<'_>) -> Result<u64> {
    use wasmparser::Operator;
    let mut reader = expression.get_operators_reader();
    let value = match reader.read()? {
        Operator::I64Const { value } => u64::try_from(value)?,
        Operator::I32Const { value } => u64::try_from(value)?,
        _ => anyhow::bail!("heap linker address must be an integer constant"),
    };
    ensure!(
        matches!(reader.read()?, Operator::End) && reader.eof(),
        "invalid heap linker address expression"
    );
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::validate_heap_layout;
    use cdk_rsx_platform::profile;
    use wasm_encoder::{
        ConstExpr, DataSection, EntityType, ExportKind, ExportSection, GlobalSection, GlobalType,
        ImportSection, MemorySection, MemoryType, Module, ValType,
    };

    fn fixture(stack: usize, data_start: usize, heap: usize, data_end: usize) -> Vec<u8> {
        fixture_with_import(stack, data_start, heap, data_end, false)
    }

    fn fixture_with_import(
        stack: usize,
        data_start: usize,
        heap: usize,
        data_end: usize,
        imported_memory: bool,
    ) -> Vec<u8> {
        let mut module = Module::new();
        if imported_memory {
            let mut imports = ImportSection::new();
            imports.import(
                "env",
                "memory",
                EntityType::Memory(MemoryType {
                    minimum: 32,
                    maximum: None,
                    memory64: true,
                    shared: false,
                    page_size_log2: None,
                }),
            );
            module.section(&imports);
        }
        let mut memory = MemorySection::new();
        memory.memory(MemoryType {
            minimum: 32,
            maximum: None,
            memory64: true,
            shared: false,
            page_size_log2: None,
        });
        module.section(&memory);
        let mut globals = GlobalSection::new();
        for (value, mutable) in [(stack, true), (heap, false), (data_end, false)] {
            globals.global(
                GlobalType {
                    val_type: ValType::I64,
                    mutable,
                    shared: false,
                },
                &ConstExpr::i64_const(value as i64),
            );
        }
        module.section(&globals);
        let mut exports = ExportSection::new();
        for (index, name) in ["__stack_pointer", "__heap_base", "__data_end"]
            .iter()
            .enumerate()
        {
            exports.export(name, ExportKind::Global, index as u32);
        }
        module.section(&exports);
        let mut data = DataSection::new();
        data.active(0, &ConstExpr::i64_const(data_start as i64), [0x24; 32]);
        module.section(&data);
        module.finish()
    }

    #[test]
    fn imported_memory_cannot_shadow_the_defined_heap_memory() {
        let base = profile::STATIC_DATA_BASE;
        let error = validate_heap_layout(&fixture_with_import(
            profile::STACK_SIZE,
            base,
            base + 32,
            base + 32,
            true,
        ))
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("ordinary heap must not import memory")
        );
    }

    #[test]
    fn ordinary_heap_reserves_the_sdk_control_gap() {
        let base = profile::STATIC_DATA_BASE;
        validate_heap_layout(&fixture(profile::STACK_SIZE, base, base + 32, base + 32)).unwrap();
    }

    #[test]
    fn static_data_cannot_initialize_executor_control_bytes() {
        let base = profile::STATIC_DATA_BASE;
        let error = validate_heap_layout(&fixture(
            profile::STACK_SIZE,
            profile::HOT_EXECUTOR_BASE,
            base + 32,
            base + 32,
        ))
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("active heap data overlaps SDK hot-control")
        );
    }

    #[test]
    fn stale_stack_placement_and_heap_overlap_are_rejected() {
        let base = profile::STATIC_DATA_BASE;
        assert!(validate_heap_layout(&fixture(1024 * 1024, base, base + 32, base + 32)).is_err());
        assert!(
            validate_heap_layout(&fixture(
                profile::STACK_SIZE,
                base,
                profile::HOT_CONTROL_BASE,
                base + 32
            ))
            .is_err()
        );
    }
}

/// The ordinary IC ABI requires every exported canister entrypoint, including
/// the private timer executor omitted from public metadata, to have no Wasm arguments/results.
fn validate_entrypoints(wasm: &[u8]) -> Result<()> {
    use wasmparser::{ExternalKind, Parser, Payload, TypeRef};
    let mut types = Vec::new();
    let mut functions = Vec::new();
    let mut exports = Vec::new();
    for payload in Parser::new(0).parse_all(wasm) {
        match payload? {
            Payload::TypeSection(reader) => types.extend(
                reader
                    .into_iter_err_on_gc_types()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    if let TypeRef::Func(index) = import?.ty {
                        functions.push(index);
                    }
                }
            }
            Payload::FunctionSection(reader) => functions.extend(
                reader
                    .into_iter()
                    .collect::<std::result::Result<Vec<_>, _>>()?,
            ),
            Payload::ExportSection(reader) => {
                for export in reader {
                    let export = export?;
                    if export.kind == ExternalKind::Func && export.name.starts_with("canister_") {
                        exports.push((export.name, export.index));
                    }
                }
            }
            _ => {}
        }
    }
    for (name, index) in exports {
        let signature = &types[functions[index as usize] as usize];
        ensure!(
            signature.params().is_empty() && signature.results().is_empty(),
            "IC entrypoint {name} must have signature () -> ()"
        );
    }
    Ok(())
}
