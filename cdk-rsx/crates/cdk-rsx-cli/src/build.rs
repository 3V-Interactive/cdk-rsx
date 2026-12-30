use crate::{TOOLCHAIN, cargo, compat, preflight, receipt};
use anyhow::{Context, Result, ensure};
use cdk_rsx_platform::profile::{INITIAL_MEMORY, MemoryProfile, STACK_SIZE, STATIC_DATA_BASE};
use clap::Args;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::Instant,
};

pub(crate) const WASM64: &str = "wasm64-unknown-unknown";
pub(crate) const WASM32: &str = "wasm32-unknown-unknown";

#[derive(Args)]
pub struct Options {
    #[arg(long, default_value = "Cargo.toml")]
    manifest_path: PathBuf,
    #[arg(short, long)]
    package: Option<String>,
    #[arg(long, default_value = WASM64, value_parser = [WASM64, WASM32])]
    wasm_target: String,
    #[command(flatten)]
    features: cargo::Features,
    #[arg(long)]
    out_dir: Option<PathBuf>,
    /// Artifact filename stem without URL delimiters (#, ?, %) or path separators.
    #[arg(long)]
    name: Option<String>,
    #[arg(long)]
    source_file: Vec<PathBuf>,
    #[arg(long)]
    generated_dir: Vec<PathBuf>,
    #[arg(long)]
    debug_artifacts: bool,
    #[arg(long)]
    archive_sources: bool,
    #[arg(long)]
    keep_names: bool,
    #[arg(long)]
    compatibility_candidate: Option<PathBuf>,
    /// Use a detached, reviewed compatibility registry in this ordinary build.
    #[arg(long)]
    compatibility_registry: Option<PathBuf>,
    /// Require the predecessor's target, app package, library and resolved Cargo features
    /// before compilation. Check memory geometry and effective SDK policies before publishing.
    #[arg(long, conflicts_with = "compatibility_candidate")]
    upgrade_from: Option<PathBuf>,
    #[arg(long)]
    compatibility_package_archives: Option<PathBuf>,
    /// Use the already cached toolchain and dependency closure.
    #[arg(long)]
    offline: bool,
    /// Require an existing unchanged application lockfile.
    #[arg(long)]
    locked: bool,
}

fn remappings(
    metadata: &Value,
    home: &Path,
    target: &Path,
    sources: &Path,
) -> Result<Vec<(PathBuf, String)>> {
    let mut mappings = vec![
        (home.into(), "/cargo".into()),
        (target.into(), "/build".into()),
        (sources.into(), "/rust-src".into()),
    ];
    let workspace = Path::new(
        metadata["workspace_root"]
            .as_str()
            .context("missing Cargo workspace root")?,
    )
    .canonicalize()?;
    if !mappings.iter().any(|(path, _)| workspace.starts_with(path)) {
        mappings.push((workspace, "/workspace".into()));
    }
    let mut packages = BTreeMap::new();
    for package in metadata["packages"]
        .as_array()
        .context("missing Cargo packages")?
    {
        if !package["source"].is_null() {
            continue;
        }
        let path = Path::new(
            package["manifest_path"]
                .as_str()
                .context("missing package manifest")?,
        )
        .canonicalize()?;
        let directory = path.parent().context("missing package directory")?;
        if mappings.iter().any(|(path, _)| directory.starts_with(path)) {
            continue;
        }
        let name = package["name"].as_str().context("missing package name")?;
        let version = package["version"]
            .as_str()
            .context("missing package version")?;
        let scope = format!("/packages/{name}-{version}");
        if let Some(previous) = packages.insert(scope.clone(), directory.to_path_buf()) {
            ensure!(
                previous == directory,
                "ambiguous local package mapping for {scope}"
            );
        }
    }
    mappings.extend(packages.into_iter().map(|(scope, path)| (path, scope)));
    mappings.sort_by(|(left, a), (right, b)| {
        (left.as_os_str().len(), a, left).cmp(&(right.as_os_str().len(), b, right))
    });
    Ok(mappings)
}

fn rustflags(profile: MemoryProfile, debug: bool, remaps: &[(PathBuf, String)]) -> Vec<String> {
    let mut flags = vec![
        "-Zcrate-attr=feature(used_with_arg)".into(),
        "-Zcrate-attr=feature(must_not_suspend)".into(),
        "-Dmust-not-suspend".into(),
        "-Cpanic=abort".into(),
        "-Ctarget-feature=+simd128".into(),
        "-Clink-arg=--stack-first".into(),
        format!("-Clink-arg=-zstack-size={STACK_SIZE}"),
        format!("-Clink-arg=--global-base={STATIC_DATA_BASE}"),
        format!("-Clink-arg=--initial-memory={INITIAL_MEMORY}"),
        format!("-Clink-arg=--max-memory={}", profile.address_limit()),
        "-Clink-arg=--export=__stack_pointer".into(),
        "-Clink-arg=--export=__heap_base".into(),
        "-Clink-arg=--export=__data_end".into(),
    ];
    if debug {
        flags.extend(["-Cdebuginfo=2".into(), "-Cstrip=none".into()]);
    }
    flags.extend(
        remaps
            .iter()
            .map(|(path, scope)| format!("--remap-path-prefix={}={scope}", path.display())),
    );
    flags
}

fn release_profile(command: &mut Command, panic: &str, debug: &str, strip: &str) {
    command.envs([
        ("CARGO_PROFILE_RELEASE_LTO", "thin"),
        ("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1"),
        ("CARGO_PROFILE_RELEASE_OPT_LEVEL", "3"),
        ("CARGO_PROFILE_RELEASE_DEBUG", debug),
        ("CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS", "false"),
        ("CARGO_PROFILE_RELEASE_PANIC", panic),
        ("CARGO_PROFILE_RELEASE_STRIP", strip),
    ]);
}

fn absolute(path: &Path) -> Result<PathBuf> {
    if path.exists() {
        return Ok(path.canonicalize()?);
    }
    Ok(std::path::absolute(path)?)
}

fn objcopy(compiler: &cargo::Compiler, offline: bool) -> Result<PathBuf> {
    let tool = compiler
        .rustc
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("lib/rustlib")
        .join(&compiler.host)
        .join("bin/rust-objcopy");
    if !tool.is_file() {
        ensure!(
            !offline,
            "install llvm-tools-preview for {TOOLCHAIN} before building debug artifacts offline"
        );
        cargo::checked(
            Command::new("rustup").args([
                "component",
                "add",
                "--toolchain",
                TOOLCHAIN,
                "llvm-tools-preview",
            ]),
            &[],
        )?;
    }
    Ok(tool.canonicalize()?)
}

pub fn build(options: Options) -> Result<()> {
    let started = Instant::now();
    let manifest = options
        .manifest_path
        .canonicalize()
        .with_context(|| format!("open {}", options.manifest_path.display()))?;
    let directory = manifest.parent().unwrap();
    let output = options
        .out_dir
        .clone()
        .unwrap_or_else(|| directory.join("artifacts"));
    let compiler = cargo::Compiler::select(options.offline)?;
    compiler.prepare_lock(&manifest, options.locked, options.offline)?;
    let node = cdk_rsx_wasm::wire_node()?;
    if !options.offline {
        compiler.fetch(&manifest, None)?;
        compiler.fetch(&manifest, Some(&options.wasm_target))?;
    }
    let features = options.features.flags();
    let metadata = compiler.metadata(&manifest, &features, None, true)?;
    let (package, library) = cargo::app_library(&metadata, &manifest, options.package.as_deref())?;
    let package_name = package["name"].as_str().context("missing package name")?;
    let name = options.name.as_deref().unwrap_or(package_name);
    ensure!(
        receipt::safe_name(name),
        "--name must be a filename stem without path separators"
    );
    ensure!(
        !name.ends_with(".raw") && !name.ends_with(".stripped"),
        "--name cannot end in .raw or .stripped (reserved for intermediate Wasm)"
    );
    cdk_rsx_wasm::validate_wire_stem(name).context("invalid --name for generated Wire clients")?;
    fs::create_dir_all(&output)?;
    let output = output.canonicalize()?;
    let predecessor = options
        .upgrade_from
        .as_deref()
        .map(|path| preflight::artifact(path, false).context("invalid KEEP predecessor"))
        .transpose()?;
    if let Some(predecessor) = &predecessor {
        predecessor.check_destination(&output, name)?;
    }
    let mut generated = options
        .generated_dir
        .iter()
        .map(|path| absolute(path))
        .collect::<Result<Vec<_>>>()?;
    generated.push(output.clone());
    receipt::validate_generated_dirs(&metadata, &generated)?;
    let target = PathBuf::from(
        metadata["target_directory"]
            .as_str()
            .context("missing Cargo target directory")?,
    );
    fs::create_dir_all(&target)?;
    let target = target.canonicalize()?;
    let executable = env::current_exe()?.canonicalize()?;
    let tool = receipt::record(&executable)?;
    let profile = if options.wasm_target == WASM64 {
        MemoryProfile::Wasm64
    } else {
        MemoryProfile::Wasm32
    };
    let remaps = remappings(&metadata, &compiler.home, &target, &compiler.sources)?;
    let flags = rustflags(profile, options.debug_artifacts, &remaps);
    let arc = options
        .compatibility_package_archives
        .as_deref()
        .map(Path::canonicalize)
        .transpose()?;
    let cand = options
        .compatibility_candidate
        .as_deref()
        .map(Path::canonicalize)
        .transpose()?;
    let registry = options
        .compatibility_registry
        .as_deref()
        .map(Path::canonicalize)
        .transpose()?;
    let strip = if options.debug_artifacts {
        "none"
    } else {
        "debuginfo"
    };
    let build_command = |triple: &str, target_dir: &Path| {
        let mut cmd = compiler.for_manifest(&manifest, "build");
        cmd.args([
            "--package",
            package_name,
            "--lib",
            "--release",
            "--offline",
            "--locked",
            "--target",
            triple,
        ])
        .args(&features)
        .env("CARGO_TARGET_DIR", target_dir);
        cmd
    };
    let wasm_command = || {
        let mut wasm = build_command(&options.wasm_target, &target);
        release_profile(
            &mut wasm,
            "abort",
            if options.debug_artifacts { "2" } else { "0" },
            strip,
        );
        wasm.arg(cargo::BUILD_STD)
            .env("CARGO_BUILD_TARGET", &options.wasm_target)
            .env("CARGO_ENCODED_RUSTFLAGS", flags.join("\x1f"));
        wasm
    };
    if let Some(predecessor) = &predecessor {
        // Workspace metadata can unify features from unrelated workspace members.
        // Resolve just this --lib build, then recheck the actual artifact below.
        let graph = cargo::unit_graph(&mut wasm_command())?;
        predecessor.check_keep_selection(
            &options.wasm_target,
            package_name,
            library["name"].as_str().context("missing library name")?,
            cargo::library_features(&graph, package, library)?,
        )?;
    }
    let objcopy = options
        .debug_artifacts
        .then(|| objcopy(&compiler, options.offline))
        .transpose()?;
    let mut build_outputs = generated.clone();
    build_outputs.push(target.clone());
    let mut excluded = build_outputs.clone();
    excluded.push(compiler.home.clone());
    let admit = || {
        compat::prepare(
            &metadata,
            &options.wasm_target,
            &flags,
            &compiler,
            arc.as_deref(),
            cand.as_deref(),
            registry.as_deref(),
            &excluded,
        )
    };
    let admission = admit()?;
    let lock_id = format!("[\"destination\", {}]", json!(name));
    let gate = cargo::lock(
        &output,
        &format!("{}.lock", receipt::hash_bytes(lock_id.as_bytes())),
    )?;
    receipt::remove_completion(&output, name)?;
    let stage = tempfile::Builder::new()
        .prefix(".cdk-rsx-build-")
        .tempdir_in(&output)?;
    let stage = stage.path();
    let file = |suffix: &str| stage.join(format!("{name}.{suffix}"));
    let mut extra = options
        .source_file
        .iter()
        .map(|path| path.canonicalize())
        .collect::<std::io::Result<Vec<_>>>()?;
    extra.extend(admission.inputs.iter().cloned());
    if let Some(predecessor) = &predecessor {
        extra.extend(predecessor.input_paths());
    }
    extra.push(node.path.clone());
    extra.extend(objcopy.iter().cloned());
    let snapshot = || {
        let mut inputs = extra.clone();
        inputs.extend(
            ["config.toml", "config"]
                .into_iter()
                .map(|name| compiler.home.join(name))
                .filter(|path| path.is_file()),
        );
        if options.debug_artifacts {
            // Debug archives include resolved registry sources under Cargo home.
            receipt::snapshot_debug(&metadata, &build_outputs, &inputs, &compiler.sources)
        } else {
            receipt::snapshot(&metadata, &excluded, &inputs)
        }
    };
    let before = snapshot()?;
    receipt::write_json(&file("source-before.json"), &before)?;
    // Existing frozen-artifact readers consume the app and producer roots in
    // this order. The installed CLI has no second Cargo workspace.
    let tooling_metadata =
        json!({"workspace_root": executable.parent(), "packages": [], "executable": executable});
    receipt::write_gzip_json(&file("metadata.json.gz"), &[&metadata, &tooling_metadata])?;
    let alias_bytes = compat::canonical_bytes(&admission.aliases);
    let aliases = compat::materialize_aliases(&target, &alias_bytes)?;
    let config = stage.join("package-ownership.toml");
    let ownership = serde_json::to_string(&admission.package_roots)?;
    fs::write(
        &config,
        format!(
            "[env]\nCDK_RSX_COMPAT_PACKAGE_ROOTS = {{value = {}, force = true}}\n",
            json!(ownership)
        ),
    )?;
    let native_target = target.join("cdk-rsx-wire-descriptor");
    let lib_id = format!("[\"release\", \"library\", {}]", library["name"]);
    let lib_gate = cargo::lock(
        &target,
        &format!("{}.lock", receipt::hash_bytes(lib_id.as_bytes())),
    )?;
    let locks = [&gate, &lib_gate];
    let mut native = build_command(&compiler.host, &native_target);
    native.env("CDK_RSX_COMPAT_TOOLING", &admission.tooling);
    release_profile(&mut native, "unwind", "0", strip);
    let format_takt = |messages: &[Value]| {
        crate::takt::render_build_diagnostics(
            &compiler, directory, &metadata, package, messages, &remaps,
        )
    };
    let native = cargo::compile_with(native, &locks, format_takt)?;
    cargo::native_interface(
        &compiler,
        directory,
        &native,
        &package["id"],
        &library["name"],
        &file("wire.json"),
        &locks,
    )?;
    let (_, native_app) = cargo::artifact(&native, &package["id"], &library["name"], ".rmeta")?;
    let mut wasm = wasm_command();
    wasm.arg("--config")
        .arg(&config)
        .env("CDK_RSX_COMPAT_TOOLING", &admission.tooling)
        .env("CDK_RSX_COMPAT_CONTEXT", &admission.context)
        .env("CDK_RSX_COMPAT_ALIASES", &aliases);
    let wasm = cargo::compile_with(wasm, &locks, format_takt)?;
    let (raw_path, wasm_app) = cargo::artifact(&wasm, &package["id"], &library["name"], ".wasm")?;
    ensure!(
        native_app["features"] == wasm_app["features"],
        "native descriptor and Wasm features differ"
    );
    let workflows = crate::prove::registrations(&wasm, &package["id"])?;
    let raw = fs::read(&raw_path)?;
    fs::write(file("raw.wasm"), &raw)?;
    let raw_inventory = admission.inventory(&raw)?;
    fs::write(
        file("raw.policies.json"),
        compat::canonical_bytes(&raw_inventory),
    )?;
    let stripped = if let Some(objcopy) = &objcopy {
        cargo::checked(
            Command::new(objcopy)
                .arg("--strip-debug")
                .arg(file("raw.wasm"))
                .arg(file("stripped.raw.wasm")),
            &[&gate],
        )?;
        let bytes = fs::read(file("stripped.raw.wasm"))?;
        cdk_rsx_wasm::origin::verify_debug_strip(&raw, &bytes)?;
        ensure!(
            admission.inventory(&bytes)? == raw_inventory,
            "debug stripping changed compatibility inventory"
        );
        Some(bytes)
    } else {
        None
    };
    let wire = fs::read_to_string(file("wire.json"))?;
    let prepare = if options.keep_names {
        cdk_rsx_wasm::transform_with_names
    } else {
        cdk_rsx_wasm::transform
    };
    let (installed, memory) = prepare(stripped.as_deref().unwrap_or(&raw), Some(&wire))?;
    ensure!(
        memory["pointer_width"] == profile.pointer_width()
            && memory["address_limit"] == profile.address_limit(),
        "prepared memory profile differs from requested Wasm target"
    );
    ensure!(
        admission.inventory(&installed)? == raw_inventory,
        "preparation changed compatibility inventory"
    );
    if let Some(predecessor) = &predecessor {
        predecessor.check_keep_build(
            &options.wasm_target,
            package_name,
            library["name"].as_str().context("missing library name")?,
            &wasm_app["features"],
            &memory,
            &raw_inventory,
        )?;
    }
    cdk_rsx_wasm::check_wire(&installed, wire.as_bytes())?;
    fs::write(file("wasm"), &installed)?;
    fs::write(
        file("policies.json"),
        compat::canonical_bytes(&raw_inventory),
    )?;
    receipt::write_json(&file("memory.json"), &memory)?;
    receipt::write_json(&file("inspect.json"), &cdk_rsx_wasm::inspect(&installed)?)?;
    receipt::write_json(
        &file("origin.json"),
        &cdk_rsx_wasm::origin::sdk_origin_map(&raw, &installed)?,
    )?;
    let sources = cdk_rsx_wasm::write_wire_bindings(wire.as_bytes(), &file("wire.ts"))?;
    cdk_rsx_wasm::write_wire_javascript(&sources, &node)?;
    fs::write(file("toolchain.txt"), &compiler.version)?;
    fs::copy(&executable, file("wasm-tool"))?;
    let archived_tool = receipt::record(&file("wasm-tool"))?;
    ensure!(
        archived_tool.sha256 == tool.sha256 && archived_tool.bytes == tool.bytes,
        "the CLI executable changed during the build"
    );
    receipt::verify_snapshot(&before, &snapshot()?)?;
    let verified = admit()?;
    ensure!(
        verified.tooling == admission.tooling
            && verified.context == admission.context
            && verified.aliases == admission.aliases
            && verified.package_records == admission.package_records
            && verified.inputs == admission.inputs,
        "compatibility inputs changed during build"
    );
    let commit = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(directory)
        .output()
        .ok()
        .filter(|result| result.status.success())
        .and_then(|result| String::from_utf8(result.stdout).ok())
        .map(|value| value.trim().to_owned());
    let mut artifacts = vec![
        "wasm",
        "raw.wasm",
        "wire.json",
        "wire.ts",
        "memory.json",
        "inspect.json",
        "toolchain.txt",
        "build.json",
        "metadata.json.gz",
        "source-before.json",
        "wasm-tool",
        "raw.policies.json",
        "policies.json",
        "origin.json",
        "wire.runtime.mts",
        "wire.codec.mts",
        "wire.runtime.mjs",
        "wire.codec.mjs",
    ];
    if objcopy.is_some() {
        artifacts.push("stripped.raw.wasm");
    }
    let installed_hash = receipt::hash_bytes(&installed);
    let mut build = json!({
        "takt_workflows": workflows,
        "manifest_path": manifest, "package": package_name, "library": library["name"],
        "features": wasm_app["features"], "feature_options": features, "target": options.wasm_target,
        "toolchain": TOOLCHAIN, "rustflags": flags, "compiler_path": compiler.rustc, "host": compiler.host,
        "profile": {"lto":"thin", "codegen_units":1, "opt_level":3, "panic":"abort", "strip":strip},
        "raw_wasm": raw_path, "raw_wasm_sha256": receipt::hash_bytes(&raw), "wasm_tool_sha256": tool.sha256,
        "cargo_profile": wasm_app["profile"], "wire_source": "generated __cdk_rsx_wire_interface symbol from the application's native rlib",
        "wire_runtime_transform": {"implementation":"node:module.stripTypeScriptTypes", "path":node.path, "version":node.version, "bytes":node.bytes, "sha256":node.sha256},
        "cargo_fingerprint":"content", "runtime":"typed-root", "source_unchanged_during_build":true,
        "source_files": before.len(), "build_seconds": started.elapsed().as_secs_f64(),
        "debug_artifacts": options.debug_artifacts, "source_archive": options.archive_sources,
        "names": {"installed": if options.keep_names { "retained" } else { "external" }, "raw_artifact":format!("{name}.raw.wasm"), "origin_map":format!("{name}.origin.json")},
        "generated_directories": generated,
        "compatibility": {"status":if cand.is_some(){"candidate"}else{"approved"}, "context":admission.context,
            "context_inputs":admission.context_inputs, "tooling":{"sha256":admission.tooling,"inputs":admission.tooling_inputs},
            "sdk_packages":admission.package_records, "aliases_sha256":receipt::hash_bytes(&alias_bytes), "aliases":admission.aliases,
            "registry": {"source":"cdk-rsx-cli embedded approved alias registry", "tool_version": env!("CARGO_PKG_VERSION")}},
    });
    if let Some(path) = registry {
        build["compatibility"]["local_registry"] = json!(receipt::record(&path)?);
    }
    if let Some(predecessor) = predecessor {
        build["compatibility"]["upgrade_from"] = json!(predecessor.completed.manifest_record);
    }
    if let Some(path) = cand {
        build["compatibility"]["candidate"] = json!(receipt::record(&path)?);
    }
    if let Some(objcopy) = objcopy {
        let version = cargo::checked(Command::new(&objcopy).arg("--version"), &[])?;
        build["debug"] = json!({"debuginfo":2,"strip":"none","deployed_debug":false,"objcopy":receipt::record(&objcopy)?,
            "objcopy_version":String::from_utf8(version)?,"path_remappings":remaps,"installed_sha256":installed_hash});
    }
    if options.archive_sources {
        receipt::archive_sources(&before, commit.as_deref(), &file("source-archive.json.gz"))?;
        artifacts.push("source-archive.json.gz");
        if options.debug_artifacts {
            let generated: BTreeSet<_> = wasm
                .iter()
                .filter(|row| row["reason"] == "build-script-executed")
                .filter_map(|row| row["out_dir"].as_str().map(PathBuf::from))
                .collect();
            receipt::archive_debug_sources(
                &before,
                &generated.into_iter().collect::<Vec<_>>(),
                &remaps,
                &installed_hash,
                &file("debug-sources.json.gz"),
            )?;
            artifacts.push("debug-sources.json.gz");
        }
    }
    receipt::write_json(&file("build.json"), &build)?;
    drop(lib_gate);
    receipt::publish(
        stage,
        &output,
        name,
        &build,
        &before,
        &artifacts,
        commit.as_deref(),
    )?;
    println!(
        "Prepared {}\nWire     {}",
        output.join(format!("{name}.wasm")).display(),
        output.join(format!("{name}.wire.json")).display()
    );
    Ok(())
}
