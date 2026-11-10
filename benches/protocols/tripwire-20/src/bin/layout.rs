//! Export native generated Tripwire layouts without adding a public endpoint.
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let output = args.next().map(PathBuf::from);
    if args.next().is_some() {
        return Err("usage: layout [output.json]".into());
    }
    let mut bytes = serde_json::to_vec_pretty(&tripwire_20::tripwire_types::layout_manifest())?;
    bytes.push(b'\n');
    if let Some(output) = output {
        fs::write(output, bytes)?;
    } else {
        io::stdout().lock().write_all(&bytes)?;
    }
    Ok(())
}
