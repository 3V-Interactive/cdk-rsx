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
    fs::write(&args[2], wasm).context("write checked heap Wasm")?;
    if let Some(pages) = pages {
        let path = std::path::Path::new(&args[2]).with_extension("pages.json");
        fs::write(path, serde_json::to_vec_pretty(&pages)?)?;
    }
    Ok(())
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
