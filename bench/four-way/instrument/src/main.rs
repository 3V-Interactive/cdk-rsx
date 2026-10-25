use anyhow::{Context, Result, ensure};
use std::{env, fs, path::PathBuf};

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().collect();
    ensure!(
        args.len() == 4,
        "usage: four-way-instrument INPUT.wasm OUTPUT.wasm [wire|reference-candid]"
    );
    let input = PathBuf::from(&args[1]);
    let output = PathBuf::from(&args[2]);
    ensure!(input != output, "input and output paths must differ");
    let raw = fs::read(&input).with_context(|| format!("read {}", input.display()))?;
    let (bytes, mut receipt) = four_way_instrument::instrument(
        &raw,
        four_way_instrument::ResponseFormat::parse(args[3].to_str().context("protocol is UTF-8")?)?,
    )?;
    receipt["input"] = input.to_string_lossy().as_ref().into();
    receipt["output"] = output.to_string_lossy().as_ref().into();
    fs::write(&output, bytes)?;
    if receipt["response_protocol"] == "wire" {
        fs::write(
            output.with_extension("observer.wire.json"),
            serde_json::to_vec_pretty(&receipt["observer_wire_interface"])?,
        )?;
    }
    let json = serde_json::to_string_pretty(&receipt)?;
    fs::write(
        output.with_extension("instructions.json"),
        format!("{json}\n"),
    )?;
    println!("{json}");
    Ok(())
}
