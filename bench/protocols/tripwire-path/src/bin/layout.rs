use std::{
    env, fs,
    io::{self, Write},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = serde_json::to_vec_pretty(&tripwire_path::tripwire::layout_manifest())?;
    bytes.push(b'\n');
    if let Some(path) = env::args_os().nth(1) {
        fs::write(path, bytes)?;
    } else {
        io::stdout().lock().write_all(&bytes)?;
    }
    Ok(())
}
