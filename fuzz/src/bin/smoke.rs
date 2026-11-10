//! Fast deterministic replay and mutation of the same targets used by libFuzzer.
use std::{fs, path::PathBuf, time::Instant};

fn number(value: &str) -> Result<u64, String> {
    value.strip_prefix("0x").map_or_else(
        || value.parse::<u64>().map_err(|e| e.to_string()),
        |hex| u64::from_str_radix(hex, 16).map_err(|e| e.to_string()),
    )
}
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
fn hex(text: &str) -> Result<Vec<u8>, String> {
    let digits: String = text
        .lines()
        .flat_map(|line| line.split('#').next().unwrap().chars())
        .filter(|c| !c.is_whitespace())
        .collect();
    if digits.len() % 2 != 0 || !digits.is_ascii() {
        return Err("invalid hex seed".into());
    }
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}
fn main() {
    if let Err(error) = execute() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}

fn run(target: &str, bytes: &[u8]) {
    if let Err(failure) = std::panic::catch_unwind(|| newstack_fuzz::run(target, bytes)) {
        let directory = std::env::var_os("NEWSTACK_FUZZ_ARTIFACTS")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tmp/artifacts"))
            .join(target);
        let path = directory.join("smoke-failure");
        match fs::create_dir_all(&directory).and_then(|()| fs::write(&path, bytes)) {
            Ok(()) => eprintln!("failing {target} input saved to {}", path.display()),
            Err(error) => eprintln!("could not save failing {target} input: {error}"),
        }
        // The failed input has unwound and is discarded. Never continue its state.
        std::panic::resume_unwind(failure);
    }
}
fn execute() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let target = args.next().unwrap_or_else(|| "all".into());
    if target == "--list" {
        for name in newstack_fuzz::TARGETS {
            println!("{name}");
        }
        return Ok(());
    }
    let mut cases = 64usize;
    let mut seed = 0x6e6577737461636bu64;
    let mut replay = None;
    while let Some(arg) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("missing value after {arg}"))?;
        match arg.as_str() {
            "--cases" => cases = usize::try_from(number(&value)?).map_err(|e| e.to_string())?,
            "--seed" => seed = number(&value)?,
            "--replay" => replay = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown option {arg}")),
        }
    }
    if target != "all" && !newstack_fuzz::TARGETS.contains(&target.as_str()) {
        return Err(format!(
            "unknown target {target}; choose all or {:?}",
            newstack_fuzz::TARGETS
        ));
    }
    if let Some(path) = replay {
        if target == "all" {
            return Err("replay requires one target".into());
        }
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let bytes = if path.extension().is_some_and(|ext| ext == "hex") {
            hex(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)?
        } else {
            bytes
        };
        run(&target, &bytes);
        println!("{target}: replay passed ({} bytes)", bytes.len());
        return Ok(());
    }
    for (index, &name) in newstack_fuzz::TARGETS.iter().enumerate() {
        if target != "all" && target != name {
            continue;
        }
        let started = Instant::now();
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("seeds")
            .join(name);
        let mut paths: Vec<_> = fs::read_dir(&directory)
            .map_err(|e| format!("{}: {e}", directory.display()))?
            .map(|e| e.map(|v| v.path()))
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        paths.sort();
        let mut seeds = vec![Vec::new()];
        for path in paths {
            if path.extension().is_some_and(|ext| ext == "hex") {
                seeds.push(hex(&fs::read_to_string(&path).map_err(|e| e.to_string())?)?);
            }
        }
        for bytes in &seeds {
            run(name, bytes);
        }
        let mut state = (seed ^ ((index as u64 + 1) * 0x9e3779b9)).max(1);
        for case in 0..cases {
            let mut bytes = if case % 2 == 0 {
                seeds[(next(&mut state) as usize) % seeds.len()].clone()
            } else {
                let len = 1 + next(&mut state) as usize % 1024;
                (0..len).map(|_| next(&mut state) as u8).collect()
            };
            for _ in 0..1 + next(&mut state) % 8 {
                let at = next(&mut state) as usize % (bytes.len() + 1);
                if at == bytes.len() {
                    bytes.push(next(&mut state) as u8);
                } else {
                    bytes[at] = next(&mut state) as u8;
                }
            }
            run(name, &bytes);
        }
        println!(
            "{name}: {} seeds + {cases} mutations/random cases passed ({:.3}s)",
            seeds.len(),
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}
