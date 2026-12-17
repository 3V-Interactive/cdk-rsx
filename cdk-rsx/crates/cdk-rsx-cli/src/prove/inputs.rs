use super::{Options, array, field};
use crate::{cargo, compat, preflight, receipt, takt};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(serde::Serialize)]
pub(super) struct ModelTarget {
    pub id: &'static str,
    pub description: &'static str,
    pub starter: &'static [&'static str],
    pub witness: &'static str,
    pub standards: &'static [&'static str],
    pub installed: bool,
    #[serde(skip)]
    files: &'static [&'static str],
}

include!(concat!(env!("OUT_DIR"), "/proof-inputs.rs"));

pub(super) fn target_names() -> clap::builder::PossibleValuesParser {
    clap::builder::PossibleValuesParser::new(TARGETS.iter().map(|t| t.id))
}

pub(super) fn standard_names() -> clap::builder::PossibleValuesParser {
    clap::builder::PossibleValuesParser::new(STANDARDS.iter().copied())
}

pub(super) struct ModelKit<'a> {
    pub target: &'static ModelTarget,
    pub standards: &'a [String],
    marker: String,
}

impl<'a> ModelKit<'a> {
    pub fn select(id: &str, standards: &'a [String], installed: bool) -> Result<Self> {
        let target = TARGETS
            .iter()
            .find(|t| t.id == id)
            .with_context(|| format!("unknown model target {id}"))?;
        ensure!(
            !installed || target.installed,
            "target {id} does not support installed comparisons"
        );
        for (i, name) in standards.iter().enumerate() {
            ensure!(
                target.standards.contains(&name.as_str()),
                "target {id} does not support model standard {name}"
            );
            ensure!(
                !standards[..i].contains(name),
                "repeated model standard {name}"
            );
        }
        Ok(Self {
            target,
            standards,
            marker: format!("{id}\n"),
        })
    }

    fn files(&self) -> impl Iterator<Item = (&'static str, &[u8])> {
        PROOF_INPUTS
            .iter()
            .copied()
            .filter(|(path, _)| self.target.files.binary_search(path).is_ok())
            .chain(STANDARD_INPUTS.iter().filter_map(|&(id, path, bytes)| {
                self.standards
                    .iter()
                    .any(|name| name == id)
                    .then_some((path, bytes))
            }))
            .chain([("contracts/selected-target.txt", self.marker.as_bytes())])
    }

    pub fn export(&self, out: &Path) -> Result<()> {
        for (relative, bytes) in self.files() {
            let path = out.join("verification").join(relative);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, bytes)?;
        }
        self.verify(out)
    }

    pub fn verify(&self, out: &Path) -> Result<()> {
        let root = out.join("verification");
        let mut files: BTreeMap<_, _> = self
            .files()
            .map(|(name, bytes)| (root.join(name), bytes))
            .collect();
        for entry in walkdir::WalkDir::new(&root).follow_root_links(false) {
            let entry = entry?;
            if entry.file_type().is_dir() {
                continue;
            }
            let path = entry.path();
            let expected = files
                .remove(path)
                .with_context(|| format!("unexpected model input {}", path.display()))?;
            ensure!(
                entry.file_type().is_file() && fs::read(path)? == expected,
                "stale model input {}",
                path.display()
            );
        }
        if let Some(path) = files.keys().next() {
            bail!("missing model input {}", path.display());
        }
        Ok(())
    }
}

pub(super) fn asset(name: &str) -> Result<&'static [u8]> {
    PROOF_INPUTS
        .iter()
        .find_map(|&(path, bytes)| (path == name).then_some(bytes))
        .with_context(|| format!("missing packaged proof input {name}"))
}

pub(super) fn export(out: &Path) -> Result<Value> {
    let mut files = BTreeMap::new();
    for &(relative, bytes) in PROOF_INPUTS {
        let path = out.join("verification").join(relative);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, bytes)?;
        files.insert(relative, receipt::hash_bytes(bytes));
    }
    Ok(json!(files))
}

pub(super) fn hashes(dir: &Path) -> Result<Value> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        ensure!(entry.file_type()?.is_file(), "non-file model input");
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("invalid input name"))?;
        files.insert(name, receipt::record(&entry.path())?.sha256);
    }
    Ok(json!(files))
}

pub(super) struct Build {
    pub(super) completed: preflight::CompletedOutputs,
    sources: Vec<receipt::FileRecord>,
    metadata: Value,
    compiler: cargo::Compiler,
    excluded: Vec<PathBuf>,
}

impl Build {
    pub fn load(options: &Options) -> Result<Self> {
        Self::from_manifest(&options.build_manifest, options.offline)
    }

    pub(super) fn from_manifest(path: &Path, offline: bool) -> Result<Self> {
        let completed = preflight::artifact(path, true)?.completed;
        let build = &completed.manifest["canonicalBuild"];
        let compiler = cargo::Compiler::select(offline)?;
        ensure!(
            build["toolchain"] == crate::TOOLCHAIN
                && build["compiler_path"] == json!(compiler.rustc)
                && build["host"] == compiler.host
                && build["wasm_tool_sha256"] == receipt::record(&std::env::current_exe()?)?.sha256,
            "use the compiler and CLI that built this Wasm"
        );
        let manifest = Path::new(field(build, "manifest_path")?);
        let features: Vec<String> = serde_json::from_value(build["feature_options"].clone())?;
        let metadata = compiler.metadata(manifest, &features, None, true)?;
        let mut excluded: Vec<PathBuf> =
            serde_json::from_value(build["generated_directories"].clone())?;
        excluded.push(PathBuf::from(field(&metadata, "target_directory")?).canonicalize()?);
        excluded.push(compiler.home.clone());
        let provenance = &build["compatibility"];
        let archives = array(provenance, "sdk_packages")?
            .first()
            .and_then(|row| row["archive"]["path"].as_str())
            .and_then(|p| Path::new(p).parent());
        let registry = provenance["local_registry"]["path"].as_str().map(Path::new);
        let flags: Vec<String> = serde_json::from_value(build["rustflags"].clone())?;
        let admission = compat::prepare(
            &metadata,
            field(build, "target")?,
            &flags,
            &compiler,
            archives,
            None,
            registry,
            &excluded,
        )?;
        ensure!(
            admission.context == provenance["context"]
                && admission.context_inputs == provenance["context_inputs"]
                && admission.tooling_inputs == provenance["tooling"]["inputs"]
                && admission.package_records == provenance["sdk_packages"]
                && admission.aliases == provenance["aliases"],
            "stale compiler, CLI, SDK packages, features or target"
        );
        let sources = serde_json::from_value(completed.manifest["sources"].clone())?;
        let this = Self {
            completed,
            sources,
            metadata,
            compiler,
            excluded,
        };
        this.verify()?;
        Ok(this)
    }

    pub fn verify(&self) -> Result<()> {
        // Re-enumerate as well as re-hashing. Added files can affect build scripts.
        let extra: Vec<_> = self.sources.iter().map(|r| r.path.clone()).collect();
        receipt::verify_snapshot(
            &self.sources,
            &receipt::snapshot(&self.metadata, &self.excluded, &extra)?,
        )?;
        let current = preflight::artifact(&self.completed.manifest_record.path, true)?;
        ensure!(
            current.completed.manifest_record == self.completed.manifest_record,
            "build changed during proof"
        );
        Ok(())
    }

    /// The installed comparison can discover siblings only inside this
    /// verified source inventory. Never add files by walking the live tree.
    pub(super) fn model_siblings(&self, model: &Path) -> Vec<PathBuf> {
        self.sources
            .iter()
            .map(|r| &r.path)
            .filter(|p| {
                p.as_path() != model
                    && p.parent() == model.parent()
                    && p.extension().is_some_and(|ext| ext == "tla")
            })
            .cloned()
            .collect()
    }

    pub fn source(&self, path: &Path) -> Result<&receipt::FileRecord> {
        let path = path.canonicalize()?;
        self.sources
            .iter()
            .find(|r| r.path == path)
            .with_context(|| {
                format!(
                    "{} missing from build sources, rebuild with --source-file if needed",
                    path.display()
                )
            })
    }

    pub fn generate(&self, options: &Options, out: &Path) -> Result<(Value, Value)> {
        let build = &self.completed.manifest["canonicalBuild"];
        let manifest = Path::new(field(build, "manifest_path")?);
        let (app, _) =
            cargo::app_library(&self.metadata, manifest, Some(field(build, "package")?))?;
        let directory = Path::new(field(app, "manifest_path")?)
            .parent()
            .context("missing app directory")?;
        let document = self.source(options.workflow.as_deref().context("missing workflow")?)?;
        let relative = document
            .path
            .strip_prefix(directory)
            .context("workflow must be in the built app")?;
        let mut registrations = array(build, "takt_workflows")?
            .iter()
            .filter(|r| r["document"] == json!(document.path));
        let registration = registrations
            .next()
            .context("workflow was not registered by the selected Wasm build")?;
        ensure!(
            registrations.next().is_none(),
            "ambiguous workflow registration"
        );
        let package = takt::generator_package(&self.metadata, app)?;
        // A locked checksum only identifies a registry archive. Check the actual
        // unpacked generator as well before executing it.
        let generator_manifest = Path::new(field(package, "manifest_path")?);
        if !package["source"].is_null() {
            ensure!(
                array(&build["compatibility"], "sdk_packages")?
                    .iter()
                    .any(|entry| entry["name"] == package["name"]
                        && entry["root"] == json!(generator_manifest.parent())),
                "the build did not record the packaged Takt generator. Rebuild with --compatibility-package-archives DIRECTORY containing the original SDK .crate files, then use the new build manifest"
            );
        }
        self.source(generator_manifest)?;
        let generator = takt::generator(
            &self.compiler,
            directory,
            &self.metadata,
            package,
            options.offline,
        )?;
        let tool = receipt::record(&generator)?;
        let bindings = out.join("bindings.json");
        receipt::write_json(&bindings, &json!({"modules":registration["bindings"]}))?;
        let inputs = out.join("model");
        let result = self
            .compiler
            .command(&generator, directory)
            .arg("proof")
            .arg(relative)
            .arg(&inputs)
            .arg("--scope")
            .arg(field(registration, "scope")?)
            .arg("--bindings")
            .arg(bindings)
            .status()?;
        ensure!(
            result.success() && tool == receipt::record(&generator)?,
            "locked Takt proof generation failed or tool changed"
        );
        let workflow = compat::load_document(&inputs.join("workflow.json"))?;
        validate_correspondence(registration, &workflow, relative)?;
        let template = self.source(
            &generator_manifest
                .with_file_name("src")
                .join("emit/retry.tla"),
        )?;
        let expected = preflight::verified_bytes(template)?;
        ensure!(
            !expected.is_empty() && fs::read(inputs.join("WorkflowData.tla"))?.ends_with(&expected),
            "retry transition system differs from the locked generator"
        );
        let compatibility = &build["compatibility"];
        let identity = json!({
            "manifest": self.completed.manifest_record, "package":app["name"],
            "sourceClosureSha256":receipt::hash_bytes(&compat::canonical_bytes(&self.completed.manifest["sources"])),
            "target":build["target"], "compiler":self.compiler.version, "features":build["features"],
            "toolchain":build["toolchain"], "cliSha256":build["wasm_tool_sha256"],
            "lock": self.source(&Path::new(field(&self.metadata,"workspace_root")?).join("Cargo.lock"))?,
            "sdkPackages":compatibility["sdk_packages"], "buildContext":compatibility["context"],
            "tooling":compatibility["tooling"]["sha256"], "rawWasmSha256":build["raw_wasm_sha256"],
            "wasmSha256":self.completed.output("wasm")?.sha256,
            "registration": registration, "workflow": document, "generator":tool,
            "retryTemplate": template
        });
        Ok((identity, workflow))
    }

    /// Require the actual application's direct, normal dependency. A build tool
    /// or another workspace member resolving Takt cannot establish this link.
    pub(super) fn takt_source(&self) -> Result<PathBuf> {
        let build = &self.completed.manifest["canonicalBuild"];
        let manifest = Path::new(field(build, "manifest_path")?);
        let features: Vec<String> = serde_json::from_value(build["feature_options"].clone())?;
        let target_graph =
            self.compiler
                .metadata(manifest, &features, Some(field(build, "target")?), true)?;
        let (app, _) = cargo::app_library(
            &target_graph,
            Path::new(field(build, "manifest_path")?),
            Some(field(build, "package")?),
        )?;
        let node = array(&target_graph["resolve"], "nodes")?
            .iter()
            .find(|n| n["id"] == app["id"])
            .context("missing canister in dependency graph")?;
        let dependencies = array(node, "deps")?;
        let mut crates = array(&target_graph, "packages")?.iter().filter(|p| {
            p["name"] == "cdk-rsx-takt"
                && dependencies.iter().any(|d| {
                    d["pkg"] == p["id"]
                        && d["dep_kinds"]
                            .as_array()
                            .is_some_and(|kinds| kinds.iter().any(|k| k["kind"].is_null()))
                })
        });
        let package = crates
            .next()
            .context("no direct Takt dependency in the selected app")?;
        ensure!(crates.next().is_none(), "ambiguous Takt dependency");
        let path = Path::new(field(package, "manifest_path")?)
            .parent()
            .context("invalid Takt root")?;
        for file in [
            "Cargo.toml",
            "src/engine.rs",
            "src/types.rs",
            "src/memory/v1.rs",
            "src/driver.rs",
        ] {
            self.source(&path.join(file))?;
        }
        Ok(path.to_owned())
    }
}

fn validate_correspondence(registration: &Value, workflow: &Value, relative: &Path) -> Result<()> {
    ensure!(
        workflow["schema"] == "cdk-rsx-takt-proof-v1"
            && workflow["document"] == json!(relative)
            && registration["bindings"].is_object()
            && registration["bindings"] == workflow["bindings"]
            && field(registration, "scope")? == field(workflow, "scope")?,
        "workflow registration mismatch"
    );
    for (registered, generated) in [
        ("source_hash", "sourceBlake3"),
        ("code_hash", "rustBlake3"),
        ("map_hash", "mapBlake3"),
    ] {
        let digest = field(registration, registered)?;
        ensure!(
            digest.len() == 64
                && digest.bytes().all(|b| b.is_ascii_hexdigit())
                && digest == field(workflow, generated)?,
            "workflow {generated} differs from the Wasm build"
        );
    }
    Ok(())
}

pub(super) fn verify_export(out: &Path) -> Result<()> {
    for &(relative, bytes) in PROOF_INPUTS {
        ensure!(
            fs::read(out.join("verification").join(relative))? == bytes,
            "stale proof inputs: {relative} differs from the CLI"
        );
    }
    Ok(())
}

pub(super) fn stage_app_module(model: &Path, source: &Path, bytes: &[u8]) -> Result<()> {
    let name = source
        .file_stem()
        .and_then(|s| s.to_str())
        .context("missing module name")?;
    let file = format!("{name}.tla");
    let standard = [
        "Bags",
        "FiniteSets",
        "Integers",
        "Naturals",
        "Randomization",
        "RealTime",
        "Reals",
        "Sequences",
        "TLC",
        "Toolbox",
        "WorkflowTrace",
        "WorkflowOperations",
    ];
    let existing = fs::read_dir(model)?.try_fold(false, |found, entry| {
        std::io::Result::Ok(
            found
                || entry?
                    .file_name()
                    .eq_ignore_ascii_case(std::ffi::OsStr::new(&file)),
        )
    })?;
    ensure!(
        source.extension().is_some_and(|s| s == "tla")
            && super::identifier(name)
            && !standard.iter().any(|id| name.eq_ignore_ascii_case(id))
            && !existing,
        "invalid or shadowed proof module {name}"
    );
    let header = std::str::from_utf8(bytes)?
        .lines()
        .map(|line| line.split("\\*").next().unwrap().trim())
        .find(|line| {
            line.starts_with("----")
                && line
                    .trim_start_matches('-')
                    .trim_start()
                    .starts_with("MODULE")
        })
        .context("missing TLA+ module header")?;
    ensure!(
        header
            .trim()
            .trim_matches('-')
            .split_whitespace()
            .eq(["MODULE", name]),
        "module declaration must match {file}"
    );
    fs::write(model.join(file), bytes)?;
    Ok(())
}

pub(super) fn shared_models(sdk: &Path, model: &Path, cases: &mut Vec<super::Case>) -> Result<()> {
    // Give build-bound properties the same reusable libraries as model check.
    for index in ["tools/app_kit.toml", "targets/ic/kit.toml"] {
        let pins: toml::Table = toml::from_str(&fs::read_to_string(sdk.join(index))?)?;
        let libraries = pins["libraries"]
            .as_table()
            .context("missing kit libraries")?;
        for (relative, expected) in libraries {
            let path = Path::new(relative);
            let name = path.file_name().context("missing library name")?;
            let body = asset(relative)?;
            ensure!(
                expected.as_str() == Some(&receipt::hash_bytes(body)),
                "unreviewed kit library {relative}"
            );
            fs::write(model.join(name), body)?;
        }
    }
    for (folder, inventory, modules, checks) in [
        (
            "async-delivery",
            "async_delivery",
            &["ICCall", "ReactorFrame", "TaktRemote", "AsyncDelivery"][..],
            &["AsyncDelivery"][..],
        ),
        (
            "ic-protocol",
            "ic_protocol",
            &["ICRules", "CallTurns", "DeliveryCluster"][..],
            &["CallTurns", "DeliveryCluster"][..],
        ),
    ] {
        let pins: toml::Table = toml::from_str(&fs::read_to_string(
            sdk.join(format!("tools/{inventory}.toml")),
        )?)?;
        let project = |name: String| -> Result<()> {
            let path = sdk.join("proofs").join(folder).join(&name);
            let bytes = fs::read(&path).with_context(|| format!("required model file {name}"))?;
            let digest = receipt::hash_bytes(&bytes);
            ensure!(
                pins["files"].get(&name).and_then(toml::Value::as_str) == Some(&digest),
                "unreviewed model input {name}"
            );
            fs::write(model.join(name), bytes)?;
            Ok(())
        };
        for module in modules {
            project(format!("{module}.tla"))?;
        }
        for module in checks {
            project(format!("{module}.cfg"))?;
            cases.push(super::Case::safety(module, module));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn app_modules_cannot_shadow_checked_libraries() -> Result<()> {
        let out = tempfile::tempdir()?;
        let stage = |name: &str, header: &str| {
            let source = format!("---- MODULE {header} ---- \\* helper\n====");
            stage_app_module(out.path(), Path::new(name), source.as_bytes())
        };
        stage("Rules.tla", "Rules")?;
        assert!(stage("Rules.tla", "Rules").is_err());
        assert!(stage("rules.tla", "rules").is_err());
        assert!(stage("Tlc.tla", "Tlc").is_err());
        assert!(stage("Other.tla", "Rules").is_err());
        assert!(stage("WorkflowOperations.tla", "WorkflowOperations").is_err());
        Ok(())
    }
    #[test]
    fn sdk_configs_cannot_be_dropped_or_edited() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        export(root).unwrap();
        let sdk = root.join("verification");
        let mut cases = Vec::new();
        shared_models(&sdk, root, &mut cases).unwrap();
        assert_eq!(
            cases.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            ["AsyncDelivery", "CallTurns", "DeliveryCluster"]
        );
        let file = sdk.join("proofs/ic-protocol/CallTurns.cfg");
        fs::write(&file, b"SPECIFICATION Spec").unwrap();
        assert!(verify_export(root).is_err());
        assert!(shared_models(&sdk, root, &mut cases).is_err());
        fs::remove_file(file).unwrap();
        assert!(shared_models(&sdk, root, &mut cases).is_err());
    }
}
