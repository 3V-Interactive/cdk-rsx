use anyhow::{Context, Result, bail};
use std::{fs, path::PathBuf};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("prepare") if args.len() >= 3 => {
            let input = fs::read(&args[1]).context("read input Wasm")?;
            let mut did = None;
            let mut keep_names = false;
            let mut index = 3;
            while index < args.len() {
                match args[index].as_str() {
                    "--keep-names" if !keep_names => {
                        keep_names = true;
                        index += 1;
                    }
                    "--wire-interface" if did.is_none() && index + 1 < args.len() => {
                        did = Some(fs::read_to_string(&args[index + 1])?);
                        index += 2;
                    }
                    _ => bail!(
                        "unknown, duplicate or incomplete prepare option: {}",
                        args[index]
                    ),
                }
            }
            let (out, manifest) = if keep_names {
                cdk_rsx_wasm::transform_with_names(&input, did.as_deref())?
            } else {
                cdk_rsx_wasm::transform(&input, did.as_deref())?
            };
            let path = PathBuf::from(&args[2]);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, &out)?;
            fs::write(
                path.with_extension("memory.json"),
                serde_json::to_string_pretty(&manifest)? + "\n",
            )?;
            println!(
                "validated and prepared {} ({} bytes)",
                path.display(),
                out.len()
            );
        }
        Some("profile-pages") if args.len() == 3 => {
            // Generic artifact diagnostic, also used by raw calibration fixtures.
            // Production canisters use server-side tracing without rewriting.
            let (out, receipt) = cdk_rsx_wasm::page_profile::instrument(&fs::read(&args[1])?)?;
            cdk_rsx_wasm::page_profile::check_final(&out)?;
            let path = PathBuf::from(&args[2]);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, out)?;
            fs::write(
                path.with_extension("pages.json"),
                serde_json::to_vec_pretty(&receipt)?,
            )?;
            println!("prepared page diagnostic {}", path.display());
        }
        Some("check-wire") if args.len() == 3 => {
            cdk_rsx_wasm::check_wire(&fs::read(&args[1])?, &fs::read(&args[2])?)?;
            println!("PASS: typed Wire metadata matches {}", args[1]);
        }
        Some("wire-bindings") if args.len() == 3 => {
            let output = PathBuf::from(&args[2]);
            let name = output
                .file_stem()
                .context("bindings file name")?
                .to_str()
                .context("bindings UTF-8 name")?;
            let source = cdk_rsx_wasm::wire_bindings_with_runtime(
                &fs::read(&args[1])?,
                &format!("./{name}.runtime.mjs"),
            )?;
            fs::write(&args[2], source)?;
            let parent = PathBuf::from(&args[2]).parent().unwrap().to_owned();
            fs::write(
                parent.join(format!("{name}.runtime.mts")),
                cdk_rsx_wire::typescript::RUNTIME.replace(
                    "import {createPayloadCodec as upstreamPayloadCodec, WireError} from './wire-codec.mjs';",
                    &format!(
                        "import {{createPayloadCodec as upstreamPayloadCodec, WireError}} from {};",
                        serde_json::to_string(&format!("./{name}.codec.mjs"))?
                    ),
                ),
            )?;
            fs::write(
                parent.join(format!("{name}.codec.mts")),
                cdk_rsx_wire::typescript::UPSTREAM_RUNTIME,
            )?;
        }
        Some("wire-runtime") if args.len() == 2 => {
            let directory = PathBuf::from(&args[1]);
            fs::create_dir_all(&directory)?;
            fs::write(
                directory.join("wire-runtime.mts"),
                cdk_rsx_wire::typescript::RUNTIME,
            )?;
            fs::write(
                directory.join("wire-codec.mts"),
                cdk_rsx_wire::typescript::UPSTREAM_RUNTIME,
            )?;
        }
        Some("inspect") if args.len() == 2 => {
            println!("{}", cdk_rsx_wasm::inspect(&fs::read(&args[1])?)?)
        }
        Some("compatibility") if args.len() == 2 => {
            println!("{}", cdk_rsx_wasm::compatibility(&fs::read(&args[1])?)?)
        }
        Some("origin-map") if args.len() == 4 => {
            let map =
                cdk_rsx_wasm::origin::sdk_origin_map(&fs::read(&args[1])?, &fs::read(&args[2])?)?;
            fs::write(&args[3], serde_json::to_string_pretty(&map)? + "\n")?;
        }
        Some("check-debug-strip") if args.len() == 3 => {
            cdk_rsx_wasm::origin::verify_debug_strip(&fs::read(&args[1])?, &fs::read(&args[2])?)?;
        }
        _ => bail!(
            "usage: cdk-rsx-wasm prepare <input> <output> [--wire-interface <wire.json>] [--keep-names] | profile-pages <input> <output> | check-wire <wasm> <wire.json> | wire-bindings <wire.json> <wire.ts> | wire-runtime <output-directory> | inspect <wasm> | compatibility <wasm> | origin-map <raw.wasm> <installed.wasm> <output.json> | check-debug-strip <raw-debug.wasm> <stripped.wasm>"
        ),
    }
    Ok(())
}
