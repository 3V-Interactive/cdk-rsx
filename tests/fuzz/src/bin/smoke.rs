//! Fast deterministic replay and mutation of the same targets used by libFuzzer.
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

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

// Named regressions must still reach the transition that motivated the seed.
// Run these extra assertions only on the unmodified, checked-in programs.
fn regressions(name: &str, seeds: &BTreeMap<PathBuf, Vec<u8>>) {
    use newstack_fuzz::targets::{graph_nyxus, hylix_transform, wire};
    let required = |file: &str| {
        seeds
            .get(Path::new(file))
            .unwrap_or_else(|| panic!("missing regression seed {name}/{file}"))
    };
    match name {
        "wire" => wire::check_budget_seeds(
            required("accepted_raw_separate_budget.hex"),
            required("truncated_raw_separate_budget.hex"),
        ),
        "wire_types" => {
            newstack_fuzz::targets::wire_types::check_shape_seed(required("shape_request.hex"))
        }
        "rechain_dispatch" => {
            newstack_fuzz::targets::rechain_dispatch::check_seed(required("rejections.hex"))
        }
        "rechain_reader" => {
            for file in ["local_gap.hex", "reordered_resume.hex"] {
                newstack_fuzz::targets::rechain_reader::check_seed(file, required(file));
            }
        }
        "graph_nyxus" => {
            for file in ["batch_and_pages.hex", "hub_split_merge.hex"] {
                graph_nyxus::check_seed(file, required(file));
            }
        }
        "minima_collections" => newstack_fuzz::targets::minima_collections::check_bitmap_seed(
            required("bitmap_bounds.hex"),
        ),
        "minima_graph" => newstack_fuzz::targets::minima_graph::check_interruption_seed(required(
            "interrupted.hex",
        )),
        "hylix_map" => {
            newstack_fuzz::targets::hylix_map::check_deletion_seed(required("miss_deplete.hex"))
        }
        "ashroot_relations" => newstack_fuzz::targets::ashroot_relations::check_boundary_seed(
            required("tight_delete.hex"),
        ),
        "hylix_transform" => hylix_transform::assert_reuse_witness(required("mapper_reuse.hex")),
        "takt_calls" => {
            for file in [
                "timeout_retry.hex",
                "reconcile.hex",
                "mixed_recovery.hex",
                "queued_replies.hex",
                "queued_deadline.hex",
                "duplicate_address.hex",
            ] {
                newstack_fuzz::targets::takt_calls::check_seed(file, required(file));
            }
        }
        _ => {}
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
        let mut authored = BTreeMap::new();
        for entry in
            fs::read_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?
        {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "hex") {
                authored.insert(
                    entry.file_name().into(),
                    hex(&fs::read_to_string(&path).map_err(|e| e.to_string())?)?,
                );
            }
        }
        // Save the failing input even if it is also a named regression.
        let seeds: Vec<&[u8]> = std::iter::once(&[][..])
            .chain(authored.values().map(Vec::as_slice))
            .collect();
        for bytes in &seeds {
            run(name, bytes);
        }
        regressions(name, &authored);
        let mut state = (seed ^ ((index as u64 + 1) * 0x9e3779b9)).max(1);
        for case in 0..cases {
            let mut bytes = if case % 2 == 0 {
                seeds[(next(&mut state) as usize) % seeds.len()].to_vec()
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
