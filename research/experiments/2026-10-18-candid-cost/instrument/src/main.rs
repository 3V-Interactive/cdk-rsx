use anyhow::{Context, Result, ensure};
use std::{env, fs, path::PathBuf};
fn main() -> Result<()> {
    let args = env::args_os().collect::<Vec<_>>();
    ensure!(
        args.len() == 4,
        "usage: candid-cost-instrument INPUT.wasm PLAN.json OUTPUT.wasm"
    );
    let input = PathBuf::from(&args[1]);
    let plan = PathBuf::from(&args[2]);
    let output = PathBuf::from(&args[3]);
    ensure!(
        input != output && !output.exists(),
        "refuse artifact overwrite"
    );
    let raw = fs::read(&input)?;
    let plan_bytes = fs::read(&plan)?;
    let plan: serde_json::Value = serde_json::from_slice(&plan_bytes)?;
    let selected = if let Some(artifacts) = plan["artifacts"].as_array() {
        artifacts
            .iter()
            .find(|a| {
                a["original"]
                    .as_str()
                    .is_some_and(|p| PathBuf::from(p) == input)
            })
            .context("input absent from plan")?
    } else {
        &plan
    };
    let (bytes, mut receipt) = candid_cost_instrument::instrument(&raw, selected)?;
    receipt["input"] = input.to_string_lossy().as_ref().into();
    receipt["output"] = output.to_string_lossy().as_ref().into();
    fs::write(&output, bytes)?;
    fs::write(
        output.with_extension("instructions.json"),
        format!("{}\n", serde_json::to_string_pretty(&receipt)?),
    )?;
    println!(
        "{} -> {}: {} bytes",
        input.display(),
        output.display(),
        receipt["output_bytes"]
    );
    Ok(())
}
