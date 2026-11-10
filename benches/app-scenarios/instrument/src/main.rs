use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().collect();
    ensure!(
        args.len() == 4,
        "INPUT.wasm OUTPUT.wasm [wire|reference-candid]"
    );
    let input = std::path::Path::new(&args[1]);
    let output = std::path::Path::new(&args[2]);
    ensure!(input != output, "distinct artifact paths required");
    let (bytes, receipt) = four_way_instrument::instrument_methods(
        &std::fs::read(input)?,
        &[
            "canister_update transfer",
            "canister_update checkout",
            "canister_update preview",
        ],
        "canister_update benchmark_warmup",
        four_way_instrument::ResponseFormat::parse(args[3].to_str().unwrap())?,
    )?;
    std::fs::write(output, bytes)?;
    if receipt["response_protocol"] == "wire" {
        std::fs::write(
            output.with_extension("observer.wire.json"),
            serde_json::to_vec_pretty(&receipt["observer_wire_interface"])?,
        )?;
    }
    std::fs::write(
        output.with_extension("instructions.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    Ok(())
}
