use cdk_rsx_takt_generator::{RustBindings, check, generate, generated_name};
use std::{env, fs, path::Path, process::ExitCode};
fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [command,document] if command=="check" => {
            generated_name(Path::new(document)).map_err(|e|e.to_string())?;
            check(&fs::read_to_string(document).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            println!("{document}: valid Takt format-1 graph");
        },
        [command,document,bindings,output] if command=="generate" => {
            generated_name(Path::new(document)).map_err(|e|e.to_string())?;
            let source=fs::read_to_string(document).map_err(|e|e.to_string())?;
            let bindings:RustBindings=serde_json::from_str(&fs::read_to_string(bindings).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            let generated=generate(&source,&bindings).map_err(|e|e.to_string())?;
            cdk_rsx_takt_generator::write_generated(Path::new(output),&generated).map_err(|e|e.to_string())?;
            println!("{document}: generated {output}; compile it with its application to verify payload types");
        },
        _=>return Err("usage: takt-gen check DOCUMENT.takt.json | takt-gen generate DOCUMENT.takt.json RUST-BINDINGS.json OUTPUT.rs".into())
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
