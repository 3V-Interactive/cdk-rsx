use anyhow::{Context, Result, bail};
use std::{fs, path::PathBuf};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("prepare") if args.len() == 3 || (args.len() == 5 && args[3] == "--candid") => {
            let input = fs::read(&args[1]).context("read input Wasm")?;
            let did = if args.len() == 5 {
                Some(fs::read_to_string(&args[4])?)
            } else {
                None
            };
            let (out, manifest) = cdk_rsx_wasm::transform(&input, did.as_deref())?;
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
        Some("check-candid") if args.len() == 3 => {
            cdk_rsx_wasm::check_candid(&fs::read(&args[1])?, &fs::read(&args[2])?)?;
            println!("PASS: typed Candid metadata matches {}", args[1]);
        }
        Some("inspect") if args.len() == 2 => {
            println!("{}", cdk_rsx_wasm::inspect(&fs::read(&args[1])?)?)
        }
        _ => bail!(
            "usage: cdk-rsx-wasm prepare <input> <output> [--candid <did>] | check-candid <wasm> <did> | inspect <wasm>"
        ),
    }
    Ok(())
}
