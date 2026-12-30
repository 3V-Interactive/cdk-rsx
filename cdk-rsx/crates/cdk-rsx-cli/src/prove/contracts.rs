//! Re-run reviewed public probes against the app's locked SDK. Nothing here
//! imports an app theorem, treats a source match as a proof or reads old results.
use super::{array, field, inputs};
use crate::{cargo, receipt};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Scenario {
    package: String,
    #[serde(default)]
    requires: Vec<String>,
    scope: String,
    asset: Option<String>,
    #[serde(default)]
    files: Vec<(String, String)>,
    producer_target: Option<String>,
    #[serde(default)]
    tests: Vec<String>,
}

impl Scenario {
    fn packages(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.package).chain(&self.requires)
    }
}

struct Catalog {
    sdk: Value,
    scenarios: BTreeMap<String, Scenario>,
}

impl Catalog {
    fn load() -> Result<Self> {
        let mut sdk: Value = serde_json::from_slice(inputs::asset("contracts/sdk.json")?)?;
        let local: Value = serde_json::from_slice(inputs::asset("contracts/downstream.json")?)?;
        ensure!(
            sdk["schemaVersion"] == 1 && local["schemaVersion"] == 1,
            "unsupported SDK contract version"
        );
        for (name, pin) in local["additionalPackages"]
            .as_object()
            .context("missing SDK pins")?
        {
            ensure!(sdk["packages"][name].is_null(), "duplicate pin for {name}");
            sdk["packages"][name] = pin.clone();
        }
        let mut scenarios: BTreeMap<String, Scenario> =
            serde_json::from_value(local["scenarios"].clone())?;
        for (id, case) in &mut scenarios {
            let producers = &sdk["contracts"][id]["producers"];
            if let Some(target) = &case.producer_target {
                let producer = producers
                    .as_array()
                    .and_then(|rows| {
                        rows.iter()
                            .find(|row| row["package"] == case.package && row["target"] == *target)
                    })
                    .context("missing reviewed scenario producer")?;
                ensure!(case.tests.is_empty(), "ambiguous test list for {id}");
                case.tests = serde_json::from_value(producer["tests"].clone())?;
            }
            ensure!(
                case.packages()
                    .all(|name| sdk["packages"][name].is_object())
                    && case.asset.is_some() == case.files.is_empty()
                    && !case.tests.is_empty()
                    && case.tests.iter().collect::<BTreeSet<_>>().len() == case.tests.len(),
                "invalid scenario {id}"
            );
        }
        Ok(Self { sdk, scenarios })
    }

    fn select<'a>(&'a self, packages: &Packages, required: &[String]) -> Result<BTreeSet<&'a str>> {
        let mut selected = BTreeSet::new();
        for requested in required {
            let (id, case) = self
                .scenarios
                .get_key_value(requested)
                .with_context(|| format!("no runnable SDK contract for {requested}"))?;
            for name in case.packages() {
                ensure!(
                    packages.contains_key(name),
                    "{id} requires {name} in the selected canister"
                );
            }
            ensure!(selected.insert(id.as_str()), "duplicate contract {id}");
        }
        ensure!(!selected.is_empty(), "no applicable runnable SDK contracts");
        Ok(selected)
    }

    fn families(&self, packages: &Packages) -> Result<Value> {
        let mut families = json!({});
        for (id, contract) in self.sdk["contracts"]
            .as_object()
            .context("missing contract list")?
        {
            let names: BTreeSet<_> = array(contract, "producers")?
                .iter()
                .map(|p| field(p, "package"))
                .collect::<Result<_>>()?;
            let found: Vec<_> = names
                .iter()
                .copied()
                .filter(|n| packages.contains_key(*n))
                .collect();
            let status = if found.is_empty() {
                "not-applicable"
            } else if found.len() == names.len() {
                "matched-source-only"
            } else {
                "partial-source-match"
            };
            families[id] = json!({"status":status,"matched":found,"version":contract["version"]});
        }
        for (id, case) in &self.scenarios {
            if families[id].is_null() {
                let found: Vec<_> = case
                    .packages()
                    .filter(|n| packages.contains_key(*n))
                    .collect();
                let status = if found.is_empty() {
                    "not-applicable"
                } else if found.len() == case.packages().count() {
                    "matched-source-only"
                } else {
                    "partial-source-match"
                };
                families[id] = json!({"version":1,"matched":found,"status":status});
            }
            families[id]["scope"] = json!(case.scope);
        }
        Ok(families)
    }
}

// Same implementation inventory as verification/tools/sdk_contracts.py.
// Cargo rewrites the manifest and can omit c/.gitignore when publishing.
fn source_digest(root: &Path) -> Result<String> {
    let mut files = BTreeMap::new();
    for tree in ["src", "build.rs", "c"] {
        let start = root.join(tree);
        if !start.try_exists()? && !start.is_symlink() {
            continue;
        }
        for entry in walkdir::WalkDir::new(start).follow_root_links(false) {
            let entry = entry?;
            ensure!(!entry.path_is_symlink(), "symlink in SDK source");
            if entry.file_type().is_file() && entry.path().extension().is_none_or(|x| x != "md") {
                let name = entry
                    .path()
                    .strip_prefix(root)?
                    .to_str()
                    .context("invalid SDK source name")?;
                if name != "c/.gitignore" {
                    files.insert(name.to_owned(), receipt::record(entry.path())?.sha256);
                }
            }
        }
    }
    ensure!(
        files.contains_key("src/lib.rs"),
        "missing SDK implementation"
    );
    Ok(receipt::hash_bytes(&serde_json::to_vec(&files)?))
}

struct Package {
    root: PathBuf,
    id: String,
    features: Value,
    version: String,
}

type Packages = BTreeMap<String, Package>;

// Cargo metadata can include build tools, dev dependencies and other
// canisters in a workspace. Count only the selected Wasm library units.
fn packages(catalog: &Catalog, graph: &Value, metadata: &Value, target: &str) -> Result<Packages> {
    let mut packages = Packages::new();
    for unit in array(graph, "units")? {
        if unit["platform"] != target
            || unit["mode"] != "build"
            || !array(&unit["target"], "crate_types")?
                .iter()
                .any(|k| k == "rlib" || k == "lib")
        {
            continue;
        }
        let id = field(unit, "pkg_id")?;
        let Some(pkg) = array(metadata, "packages")?.iter().find(|p| p["id"] == id) else {
            // Cargo -Zbuild-std adds compiler-owned units to the graph.
            continue;
        };
        let name = field(pkg, "name")?;
        if !name.starts_with("cdk-rsx") || !catalog.sdk["packages"][name].is_object() {
            continue;
        }
        let root = Path::new(field(pkg, "manifest_path")?)
            .parent()
            .context("missing package root")?;
        let package = Package {
            root: root.to_owned(),
            id: id.into(),
            version: field(pkg, "version")?.into(),
            features: unit["features"].clone(),
        };
        ensure!(
            packages.insert(name.into(), package).is_none(),
            "multiple SDK units for {name}"
        );
    }
    Ok(packages)
}

fn verify_sources(catalog: &Catalog, packages: &Packages) -> Result<Value> {
    let mut pins = json!({});
    for (name, package) in packages {
        let pin = &catalog.sdk["packages"][name];
        ensure!(
            pin["version"] == package.version
                && pin["sourceSha256"] == source_digest(&package.root)?,
            "unreviewed SDK implementation {name} {}",
            package.version
        );
        pins[name] = json!({"id":package.id, "version":package.version,
            "sourceSha256":pin["sourceSha256"], "wasmFeatures":package.features});
    }
    Ok(pins)
}

// Compile a closed, reviewed set of files. Rust mod discovery must never
// pick up extra test code from the package or the app's working directory.
fn stage(scenario: &Scenario, package: &Package, dir: &Path) -> Result<(PathBuf, Value)> {
    fs::create_dir(dir)?;
    if let Some(asset) = &scenario.asset {
        let bytes = inputs::asset(asset)?;
        let main = dir.join("consumer.rs");
        fs::write(&main, bytes)?;
        return Ok((main, json!({(asset):receipt::hash_bytes(bytes)})));
    }
    let mut files = json!({});
    for (name, expected) in &scenario.files {
        let path = package.root.join("tests").join(name);
        let bytes = fs::read(&path)
            .with_context(|| format!("missing packaged probe {}", path.display()))?;
        ensure!(
            receipt::hash_bytes(&bytes) == *expected,
            "unreviewed SDK probe {}",
            path.display()
        );
        let dest = dir.join(name);
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::write(&dest, bytes)?;
        files[name] = json!(expected);
    }
    Ok((dir.join(&scenario.files[0].0), files))
}

// rustc on this toolchain needs both the .rmeta and the .rlib. Use only
// Cargo's fresh artifact messages, never a glob over a reused target.
#[derive(Default)]
struct Libraries {
    search: BTreeSet<String>,
    externs: BTreeMap<String, Vec<PathBuf>>,
}

impl Libraries {
    fn collect(messages: &[Value], packages: &Packages, host_dir: &Path) -> Result<Self> {
        let mut libs = Self::default();
        for msg in messages {
            if msg["reason"] == "build-script-executed" {
                for path in array(msg, "linked_paths")? {
                    libs.search
                        .insert(path.as_str().context("invalid link path")?.to_owned());
                }
            }
            if msg["reason"] != "compiler-artifact" {
                continue;
            }
            let mut paths = Vec::new();
            for file in array(msg, "filenames")? {
                let path = Path::new(file.as_str().context("invalid library path")?);
                let parent = path.parent().context("missing library directory")?;
                libs.search
                    .insert(format!("dependency={}", parent.display()));
                if path.starts_with(host_dir)
                    && path
                        .extension()
                        .is_some_and(|x| x == "rlib" || x == "rmeta")
                {
                    paths.push(path.to_owned());
                }
            }
            if !paths
                .iter()
                .any(|p| p.extension().is_some_and(|x| x == "rlib"))
            {
                continue;
            }
            let name = field(&msg["target"], "name")?;
            if name != "serde" {
                let Some(pkg) = packages.get(&name.replace('_', "-")) else {
                    continue;
                };
                ensure!(
                    pkg.id == msg["package_id"] && pkg.features == msg["features"],
                    "native and Wasm package or features differ for {name}"
                );
            }
            ensure!(
                libs.externs.insert(name.to_owned(), paths).is_none(),
                "ambiguous native artifact {name}"
            );
        }
        Ok(libs)
    }

    fn run(
        &self,
        compiler: &cargo::Compiler,
        scenario: &Scenario,
        package: &Package,
        dir: &Path,
    ) -> Result<Value> {
        for name in scenario.packages() {
            ensure!(
                self.externs.contains_key(&name.replace('-', "_")),
                "missing matching native artifact for {name}"
            );
        }
        let (source, files) = stage(scenario, package, dir)?;
        let binary = dir.join("probe");
        let mut link = compiler.command(&compiler.rustc, dir);
        link.args(["--edition=2024", "--test", "--target", &compiler.host])
            .arg(source);
        for path in &self.search {
            link.arg("-L").arg(path);
        }
        for (name, paths) in &self.externs {
            for path in paths {
                link.arg("--extern")
                    .arg(format!("{name}={}", path.display()));
            }
        }
        cargo::checked(link.arg("-o").arg(&binary), &[]).context("link SDK probe")?;
        let events = cargo::checked(
            compiler
                .command(&binary, dir)
                .args([
                    "--exact",
                    "--test-threads=1",
                    "--format=json",
                    "-Z",
                    "unstable-options",
                ])
                .args(&scenario.tests),
            &[],
        )
        .context("SDK probe failed")?;
        verify_events(&scenario.tests, &events)?;
        Ok(json!({"files":files,"tests":scenario.tests,"package":scenario.package}))
    }
}

fn verify_events(tests: &[String], bytes: &[u8]) -> Result<()> {
    let events: Vec<Value> = std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<serde_json::Result<_>>()?;
    let n = tests.len();
    ensure!(
        n > 0
            && events.len() == 2 * n + 2
            && events[0]["type"] == "suite"
            && events[0]["event"] == "started"
            && events[0]["test_count"] == n,
        "empty or incomplete native scenario run"
    );
    let end = &events[2 * n + 1];
    ensure!(
        end["type"] == "suite"
            && end["event"] == "ok"
            && end["passed"] == n
            && end["failed"] == 0
            && end["ignored"] == 0
            && end["measured"] == 0,
        "native scenarios failed or skipped"
    );
    let mut pending: BTreeSet<_> = tests.iter().map(String::as_str).collect();
    for pair in events[1..=2 * n].chunks_exact(2) {
        ensure!(
            pair[0]["type"] == "test"
                && pair[0]["event"] == "started"
                && pair[1]["type"] == "test"
                && pair[1]["event"] == "ok"
                && pair[0]["name"] == pair[1]["name"]
                && pending.remove(field(&pair[1], "name")?),
            "unexpected or repeated native scenario"
        );
    }
    Ok(())
}

// The probe writes into its fresh, private test directory. Recheck all
// observations against the exported model with the bundled adapter. Never
// accept an app-supplied result or cache a successful solver run.
fn owner_index(dir: &Path) -> Result<Value> {
    let rows = dir.join("observations.txt");
    ensure!(
        rows.symlink_metadata()?.is_file(),
        "expected regular Store observations"
    );
    let digest = receipt::hash_bytes(&fs::read(&rows)?);
    let kit = inputs::ModelKit::select("portable", &[], false)?;
    kit.export(dir)?;
    let adapter = inputs::asset("tools/owner_index.py")?;
    let path = dir.join("owner_index.py");
    fs::write(&path, adapter)?;
    let bytes = cargo::checked(
        std::process::Command::new("python3")
            .current_dir(dir)
            .args(["-B", "-I", "owner_index.py"]),
        &[],
    )
    .context(
        "compare Store observations with the inductive owner-index model (requires Z3 4.15.4)",
    )?;
    kit.verify(dir)?;
    let mut law: Value = serde_json::from_slice(&bytes)?;
    ensure!(
        fs::read(&path)? == adapter
            && receipt::hash_bytes(&fs::read(&rows)?) == digest
            && law["name"] == "NestedOwnerIndex"
            && law["importable"] == false
            && law["induction"]["status"] == "inductive"
            && law["native"]["observationsSha256"] == digest
            && law["native"]["checked"] == 1536
            && law["native"]["rejectedControls"] == json!(["stale-index", "leaked-plan"]),
        "incomplete or stale owner-index comparison"
    );
    law["adapterSha256"] = json!(receipt::hash_bytes(adapter));
    Ok(law)
}

pub(crate) fn check(build_manifest: &Path, required: &[String], out: &Path) -> Result<Value> {
    ensure!(
        !out.try_exists()? && !out.is_symlink(),
        "use a fresh SDK contract output directory"
    );
    let catalog = Catalog::load()?;
    let build = inputs::Build::from_manifest(build_manifest, true)?;
    let info = &build.completed.manifest["canonicalBuild"];
    let compiler = cargo::Compiler::select(true)?;
    let manifest = Path::new(field(info, "manifest_path")?);
    let name = field(info, "package")?;
    let target = field(info, "target")?;
    let flags: Vec<String> = serde_json::from_value(info["feature_options"].clone())?;
    let metadata = compiler.metadata(manifest, &flags, None, true)?;
    let (app, library) = cargo::app_library(&metadata, manifest, Some(name))?;
    let command = |triple: &str| {
        let mut cmd = compiler.for_manifest(manifest, "build");
        cmd.args([
            "--offline",
            "--locked",
            "--lib",
            "--package",
            name,
            "--target",
            triple,
        ])
        .args(&flags);
        cmd
    };
    let rustflags: Vec<String> = serde_json::from_value(info["rustflags"].clone())?;
    let graph = cargo::unit_graph(
        command(target)
            .arg("--release")
            .arg(cargo::BUILD_STD)
            .env("CARGO_BUILD_TARGET", target)
            .env("CARGO_ENCODED_RUSTFLAGS", rustflags.join("\x1f")),
    )?;
    ensure!(
        *cargo::library_features(&graph, app, library)? == info["features"],
        "canister feature selection changed"
    );
    let packages = packages(&catalog, &graph, &metadata, target)?;
    let selected = catalog.select(&packages, required)?;
    let pins = verify_sources(&catalog, &packages)?;
    let mut families = catalog.families(&packages)?;
    let cache = Path::new(field(&metadata, "target_directory")?)
        .canonicalize()?
        .join("cdk-rsx-contracts");
    let gate = cargo::lock(&cache, "scenarios.lock")?;
    let mut native = command(&compiler.host);
    native
        .env("CARGO_TARGET_DIR", &cache)
        .env("CARGO_PROFILE_DEV_DEBUG", "0");
    let messages = cargo::compile(native, &[&gate])?;
    let libs = Libraries::collect(&messages, &packages, &cache.join(&compiler.host))?;
    let scratch = tempfile::tempdir_in(&cache)?;
    for &id in &selected {
        let case = &catalog.scenarios[id];
        let dir = scratch.path().join(id);
        families[id]["probe"] = libs
            .run(&compiler, case, &packages[&case.package], &dir)
            .with_context(|| format!("checking {id}"))?;
        if id == "owner-index" {
            families[id]["law"] = owner_index(&dir)?;
        }
        families[id]["status"] = json!("scenarios-checked");
    }
    build.verify()?;
    ensure!(
        pins == verify_sources(&catalog, &packages)?,
        "SDK changed during probe run"
    );
    let report = json!({
        "schemaVersion":1,"status":"scenarios-checked","evidence":"native-scenarios",
        "importable":false,"checked":selected,"families":families,"packages":pins,
        "manifestSha256":build.completed.manifest_record.sha256,
        "wasmSha256":build.completed.output("wasm")?.sha256,
        "catalogSha256":receipt::hash_bytes(inputs::asset("contracts/sdk.json")?),
        "scenarioCatalogSha256":receipt::hash_bytes(inputs::asset("contracts/downstream.json")?),
        "package":name,"host":compiler.host,"compiler":compiler.version,
        "trust":catalog.sdk["trust"],"exclusions":catalog.sdk["exclusions"],
        "remaining":["Caller preconditions, invariants and reachability",
            "Unreviewed dependencies, configuration and compiler behavior",
            "Native to installed Wasm correspondence and actual peer effects"]
    });
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(out)?;
    receipt::write_json(&out.join("report.json"), &report)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

    fn package(root: &Path) -> Package {
        Package {
            root: root.into(),
            id: "p".into(),
            features: json!([]),
            version: SDK_VERSION.into(),
        }
    }

    #[test]
    fn only_selected_wasm_units_can_satisfy_a_requirement() -> Result<()> {
        let catalog = Catalog::load()?;
        let unit = json!({"platform":"wasm", "mode":"build", "target":{"crate_types":["lib"]},
            "pkg_id":"p", "features":["f"]});
        let mut host = unit.clone();
        host["platform"] = json!(null);
        host["pkg_id"] = json!("build-tool");
        let graph = json!({"units":[unit,host]});
        let metadata = json!({"packages":[
            {"id":"p","name":"cdk-rsx-takt","version":SDK_VERSION,"manifest_path":"/p/Cargo.toml"},
            {"id":"build-tool","name":"cdk-rsx-store","version":SDK_VERSION,"manifest_path":"/host/Cargo.toml"},
            {"id":"other","name":"cdk-rsx-rechain","version":SDK_VERSION,"manifest_path":"/other/Cargo.toml"}
        ]});
        let found = packages(&catalog, &graph, &metadata, "wasm")?;
        assert_eq!(found.len(), 1);
        assert_eq!(found["cdk-rsx-takt"].features, json!(["f"]));
        assert!(catalog.select(&found, &[]).is_err());
        assert_eq!(
            catalog.select(&found, &["takt".into()])?,
            BTreeSet::from(["takt"])
        );
        assert_eq!(
            catalog.families(&found)?["takt"]["status"],
            "matched-source-only"
        );
        for name in ["store", "rechain", "missing", "wire"] {
            assert!(catalog.select(&found, &[name.into()]).is_err());
        }
        assert!(
            catalog
                .select(&found, &["takt".into(), "takt".into()])
                .is_err()
        );
        assert!(packages(&catalog, &json!({"units":[unit,unit]}), &metadata, "wasm").is_err());
        Ok(())
    }

    #[test]
    fn index_requires_both_selected_packages_and_fresh_observations() -> Result<()> {
        let catalog = Catalog::load()?;
        let dir = tempfile::tempdir()?;
        let required = ["owner-index".to_owned()];
        for name in ["cdk-rsx-store", "cdk-rsx-collections"] {
            let found = Packages::from([(name.to_owned(), package(dir.path()))]);
            assert!(catalog.select(&found, &required).is_err());
            assert_eq!(
                catalog.families(&found)?["owner-index"]["status"],
                "partial-source-match"
            );
        }
        let found = Packages::from([
            ("cdk-rsx-store".into(), package(dir.path())),
            ("cdk-rsx-collections".into(), package(dir.path())),
        ]);
        assert_eq!(
            catalog.select(&found, &required)?,
            BTreeSet::from(["owner-index"])
        );
        fs::write(dir.path().join("report.json"), r#"{"status":"inductive"}"#)?;
        assert!(owner_index(dir.path()).is_err());
        Ok(())
    }

    #[test]
    fn staged_code_and_sdk_sources_are_separately_pinned() -> Result<()> {
        let mut catalog = Catalog::load()?;
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir(root.join("src"))?;
        fs::create_dir(root.join("tests"))?;
        fs::write(root.join("src/lib.rs"), "pub fn run() {}")?;
        let packages = Packages::from([("cdk-rsx-takt".to_string(), package(root))]);
        let name = "cdk-rsx-takt";
        catalog.sdk["packages"][name]["sourceSha256"] = json!(source_digest(root)?);
        verify_sources(&catalog, &packages)?;
        fs::write(root.join("tests/engine.rs"), "#[test] fn empty() {}")?;
        verify_sources(&catalog, &packages)?;
        assert!(
            stage(
                &catalog.scenarios["takt"],
                &packages[name],
                &root.join("bad")
            )
            .is_err()
        );
        fs::write(root.join("src/unexpected.rs"), "")?;
        assert!(verify_sources(&catalog, &packages).is_err());
        for case in catalog.scenarios.values().filter(|c| c.asset.is_some()) {
            let (src, _) = stage(case, &packages[name], &root.join(&case.package))?;
            assert!(fs::read_to_string(src)?.contains(&case.tests[0]));
        }
        Ok(())
    }

    #[test]
    fn native_artifacts_must_match_the_selected_instance_and_features() -> Result<()> {
        let packages = Packages::from([("cdk-rsx-takt".to_string(), package(Path::new("/sdk")))]);
        let host = Path::new("/cache/host");
        let mut msg = json!({"reason":"compiler-artifact","package_id":"p","features":[],
            "target":{"name":"cdk_rsx_takt"},"filenames":["/cache/host/deps/lib.rlib"]});
        let collect = |msg: &Value| Libraries::collect(std::slice::from_ref(msg), &packages, host);
        assert!(collect(&msg)?.externs.contains_key("cdk_rsx_takt"));
        msg["package_id"] = json!("other");
        assert!(collect(&msg).is_err());
        msg["package_id"] = json!("p");
        msg["features"] = json!(["different"]);
        assert!(collect(&msg).is_err());
        msg["filenames"] = json!(["/cache/build-tools/deps/lib.rlib"]);
        assert!(collect(&msg)?.externs.is_empty());
        Ok(())
    }

    #[test]
    fn missing_ignored_or_substituted_tests_cannot_pass() -> Result<()> {
        let tests = ["expected".to_string()];
        let ok = r#"{"type":"suite","event":"started","test_count":1}
{"type":"test","event":"started","name":"expected"}
{"type":"test","event":"ok","name":"expected"}
{"type":"suite","event":"ok","passed":1,"failed":0,"ignored":0,"measured":0}"#;
        verify_events(&tests, ok.as_bytes())?;
        for bad in [
            String::new(),
            ok.replace("expected", "other"),
            ok.replace("ok", "ignored"),
            ok.replace("passed\":1", "passed\":0"),
            ok.replace("ignored\":0", "ignored\":1"),
        ] {
            assert!(verify_events(&tests, bad.as_bytes()).is_err());
        }
        assert!(verify_events(&[], ok.as_bytes()).is_err());
        Ok(())
    }
}
