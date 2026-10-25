use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    ensure!(args.len() == 3, "INPUT.wasm OUTPUT.wasm");
    let input = std::path::Path::new(&args[1]);
    let output = std::path::Path::new(&args[2]);
    ensure!(input != output, "distinct artifact paths required");
    let (bytes, receipt) = four_way_instrument::instrument_methods(
        &std::fs::read(input)?,
        &["canister_update run", "canister_update reclaim", "canister_update clear"],
        "canister_update noop",
    )?;
    std::fs::write(output, bytes)?;
    std::fs::write(output.with_extension("instructions.json"), serde_json::to_vec_pretty(&receipt)?)?;
    Ok(())
}
