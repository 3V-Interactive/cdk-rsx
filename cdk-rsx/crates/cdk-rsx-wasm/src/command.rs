use crate::wire_runtime;
use anyhow::{Context, Result, bail};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const COMMAND_HELP: &str = "\
Wasm commands:
  prepare <input> <output> [--wire-interface <wire.json>] [--keep-names]
  profile-pages <input> <output>
  check-wire <wasm> <wire.json>
  wire-bindings <wire.json> <wire.ts> [--javascript]
  wire-runtime <output-directory>
  wire-runtime-js <output-directory> [--node <executable>]
  inspect <wasm>
  compatibility <wasm>
  origin-map <raw.wasm> <installed.wasm> <output.json>
  check-debug-strip <raw-debug.wasm> <stripped.wasm>";

pub fn run(args: &[String]) -> Result<()> {
    if args
        .iter()
        .any(|arg| matches!(arg.as_str(), "-h" | "--help"))
    {
        println!("{COMMAND_HELP}");
        return Ok(());
    }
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
                crate::transform_with_names(&input, did.as_deref())?
            } else {
                crate::transform(&input, did.as_deref())?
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
            let (out, receipt) = crate::page_profile::instrument(&fs::read(&args[1])?)?;
            crate::page_profile::check_final(&out)?;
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
            crate::check_wire(&fs::read(&args[1])?, &fs::read(&args[2])?)?;
            println!("PASS: typed Wire metadata matches {}", args[1]);
        }
        Some("wire-bindings")
            if args.len() == 3 || (args.len() == 4 && args[3] == "--javascript") =>
        {
            let node = (args.len() == 4)
                .then(wire_runtime::wire_node)
                .transpose()?;
            let sources = write_wire_bindings(&fs::read(&args[1])?, Path::new(&args[2]))?;
            if let Some(node) = node {
                emit_javascript(&sources, &node)?;
            }
        }
        Some("wire-runtime") if args.len() == 2 => {
            wire_runtime::write_typescript(Path::new(&args[1]))?;
        }
        Some("wire-runtime-js") if args.len() == 2 || (args.len() == 4 && args[2] == "--node") => {
            let executable = args.get(3).map_or("node", String::as_str);
            let node = wire_runtime::node_identity(Path::new(executable))?;
            let sources = wire_runtime::write_typescript(Path::new(&args[1]))?;
            emit_javascript(&sources, &node)?;
        }
        Some("inspect") if args.len() == 2 => {
            println!("{}", crate::inspect(&fs::read(&args[1])?)?)
        }
        Some("compatibility") if args.len() == 2 => {
            println!("{}", crate::compatibility(&fs::read(&args[1])?)?)
        }
        Some("origin-map") if args.len() == 4 => {
            let map = crate::origin::sdk_origin_map(&fs::read(&args[1])?, &fs::read(&args[2])?)?;
            fs::write(&args[3], serde_json::to_string_pretty(&map)? + "\n")?;
        }
        Some("check-debug-strip") if args.len() == 3 => {
            crate::origin::verify_debug_strip(&fs::read(&args[1])?, &fs::read(&args[2])?)?;
        }
        _ => bail!("usage: cdk-rsx-wasm <command>\n\n{COMMAND_HELP}"),
    }
    Ok(())
}

/// Write the typed client and return the paths of both TypeScript runtime modules.
fn emit_javascript(sources: &[PathBuf], node: &wire_runtime::WireNode) -> Result<()> {
    let outputs = wire_runtime::write_wire_javascript(sources, node)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({"node": node, "outputs": outputs}))?
    );
    Ok(())
}

/// Node resolves module specifiers as URLs, while TypeScript resolves literal
/// filenames. Escaping URL syntax would leave the TypeScript imports unresolved.
pub fn validate_wire_stem(name: &str) -> Result<()> {
    anyhow::ensure!(
        !name.contains(['#', '?', '%', '\\', '/', '\t', '\r', '\n']),
        "Wire filename stem {name:?} cannot contain #, ?, %, path separators, tabs or line breaks"
    );
    Ok(())
}

pub fn write_wire_bindings(interface: &[u8], output: &Path) -> Result<[PathBuf; 2]> {
    let name = output
        .file_stem()
        .context("bindings file name")?
        .to_str()
        .context("bindings UTF-8 name")?;
    validate_wire_stem(name)?;
    let source = crate::wire_bindings_with_runtime(interface, &format!("./{name}.runtime.mjs"))?;
    fs::write(output, source)?;
    let parent = output.parent().context("bindings parent directory")?;
    let runtime = parent.join(format!("{name}.runtime.mts"));
    let codec = parent.join(format!("{name}.codec.mts"));
    fs::write(
        &runtime,
        cdk_rsx_wire::typescript::RUNTIME.replace(
            "import {createPayloadCodec as upstreamPayloadCodec, WireError} from './wire-codec.mjs';",
            &format!(
                "import {{createPayloadCodec as upstreamPayloadCodec, WireError}} from {};",
                serde_json::to_string(&format!("./{name}.codec.mjs"))?
            ),
        ),
    )?;
    fs::write(&codec, cdk_rsx_wire::typescript::codec_runtime())?;
    Ok([runtime, codec])
}
