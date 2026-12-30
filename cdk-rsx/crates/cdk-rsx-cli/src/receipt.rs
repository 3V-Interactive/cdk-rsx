use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use flate2::{Compression, GzBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(crate) use crate::compat::digest as hash_bytes;

pub const FORMAT: &str = "cdk-rsx-typed-root-artifacts-v1";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FileRecord {
    pub path: PathBuf,
    pub bytes: u64,
    pub sha256: String,
}

pub fn record(path: &Path) -> Result<FileRecord> {
    let path = path
        .canonicalize()
        .with_context(|| format!("resolve build input {}", path.display()))?;
    ensure!(path.is_file(), "not a regular file: {}", path.display());
    let mut hash = Sha256::new();
    let mut file = File::open(&path).with_context(|| format!("read {}", path.display()))?;
    let bytes =
        io::copy(&mut file, &mut hash).with_context(|| format!("hash {}", path.display()))?;
    Ok(FileRecord {
        path,
        bytes,
        sha256: format!("{:x}", hash.finalize()),
    })
}

pub fn verify_bytes(file: &FileRecord, contents: &[u8]) -> Result<()> {
    ensure!(
        file.bytes == contents.len() as u64 && file.sha256 == hash_bytes(contents),
        "pinned input changed: {}",
        file.path.display()
    );
    Ok(())
}

pub fn write_json(path: &Path, contents: &impl Serialize) -> Result<()> {
    let mut output = File::create(path).with_context(|| format!("write {}", path.display()))?;
    serde_json::to_writer_pretty(&mut output, contents)?;
    output.write_all(b"\n")?;
    Ok(())
}

pub fn write_gzip_json(path: &Path, contents: &impl Serialize) -> Result<()> {
    gzip_json(
        File::create(path).with_context(|| format!("write {}", path.display()))?,
        contents,
    )
}

fn gzip_json(output: File, contents: &impl Serialize) -> Result<()> {
    let mut gzip = GzBuilder::new()
        .mtime(0)
        .write(output, Compression::default());
    serde_json::to_writer(&mut gzip, contents)?;
    gzip.finish()?;
    Ok(())
}

fn metadata_packages(metadata: &Value) -> Result<&[Value]> {
    metadata["packages"]
        .as_array()
        .map(Vec::as_slice)
        .context("Cargo metadata is missing packages")
}

fn metadata_path<'a>(value: &'a Value, field: &str) -> Result<&'a Path> {
    value[field]
        .as_str()
        .map(Path::new)
        .with_context(|| format!("Cargo metadata is missing {field}"))
}

fn package_directory(manifest: &Path) -> Result<&Path> {
    manifest
        .parent()
        .context("Cargo manifest requires a parent directory")
}

fn cargo_inputs(directory: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    directory.ancestors().flat_map(|parent| {
        [
            parent.join(".cargo/config"),
            parent.join(".cargo/config.toml"),
        ]
    })
}

// Cargo metadata expands inherited fields but only identifies the invoking
// workspace. A local dependency can inherit from a different workspace.
fn inherited_manifests(manifest: &Path) -> Result<Vec<PathBuf>> {
    fn inherits(table: &toml::Table) -> bool {
        table.get("workspace").and_then(toml::Value::as_bool) == Some(true)
            || table
                .values()
                .filter_map(toml::Value::as_table)
                .any(inherits)
    }

    let mut inputs = Vec::new();
    for directory in package_directory(manifest)?.ancestors() {
        let candidate = directory.join("Cargo.toml");
        if candidate != manifest && !candidate.is_file() {
            continue;
        }
        let mut document: toml::Table = toml::from_str(&fs::read_to_string(&candidate)?)
            .with_context(|| format!("read Cargo manifest {}", candidate.display()))?;
        if document.contains_key("workspace") {
            if candidate != manifest {
                inputs.push(candidate.canonicalize()?);
            }
            return Ok(inputs);
        }
        let key = if document.contains_key("package") {
            "package"
        } else {
            "project"
        };
        if let Some(package) = document.get_mut(key).and_then(toml::Value::as_table_mut) {
            if let Some(owner) = package.get("workspace").and_then(toml::Value::as_str) {
                // A member outside the root can also direct its nested packages.
                if candidate != manifest {
                    inputs.push(candidate.canonicalize()?);
                }
                inputs.push(directory.join(owner).join("Cargo.toml").canonicalize()?);
                return Ok(inputs);
            }
            package.remove("metadata");
        }
        if candidate == manifest && !inherits(&document) {
            return Ok(inputs);
        }
    }
    bail!(
        "cannot locate workspace inherited by {}",
        manifest.display()
    )
}

/// Reject explicit exclusions that would hide the package's Cargo or Rust inputs.
pub fn validate_generated_dirs(metadata: &Value, directories: &[PathBuf]) -> Result<()> {
    if directories.is_empty() {
        return Ok(());
    }
    let workspace = metadata_path(metadata, "workspace_root")?.canonicalize()?;
    let mut protected_files = BTreeSet::from([
        workspace.join("Cargo.toml"),
        workspace.join("Cargo.lock"),
        workspace.join("rust-toolchain.toml"),
    ]);
    let mut protected_directories = BTreeSet::new();
    protected_files.extend(cargo_inputs(&workspace));
    for package in metadata_packages(metadata)? {
        let manifest = metadata_path(package, "manifest_path")?.canonicalize()?;
        let root = package_directory(&manifest)?;
        protected_directories.insert(root.join("src"));
        protected_files.extend(cargo_inputs(root));
        if package["source"].is_null() {
            protected_files.extend(inherited_manifests(&manifest)?);
        }
        for target in package["targets"]
            .as_array()
            .context("missing Cargo targets")?
        {
            let source = metadata_path(target, "src_path")?.canonicalize()?;
            let directory = package_directory(&source)?;
            // A crate-root build.rs can share a directory with generated outputs.
            if directory != root {
                protected_directories.insert(directory.to_owned());
            }
            protected_files.insert(source);
        }
        protected_files.insert(manifest);
    }
    for directory in directories {
        ensure!(
            !directory.exists() || directory.is_dir(),
            "--generated-dir must name a directory: {}",
            directory.display()
        );
        let hidden = protected_files
            .iter()
            .find(|path| path.starts_with(directory))
            .or_else(|| {
                protected_directories
                    .iter()
                    .find(|path| path.starts_with(directory) || directory.starts_with(path))
            });
        if let Some(hidden) = hidden {
            bail!(
                "--generated-dir {} overlaps a build input: {}",
                directory.display(),
                hidden.display()
            );
        }
    }
    Ok(())
}

fn collect_files(
    directory: &Path,
    excluded: &[PathBuf],
    source_dirs: &[PathBuf],
    rust_only: bool,
    files: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    if excluded.iter().any(|root| directory.starts_with(root)) {
        return Ok(());
    }
    for entry in fs::read_dir(directory).with_context(|| format!("list {}", directory.display()))? {
        let entry = entry?;
        if matches!(
            entry.file_name().to_str(),
            Some(".git" | ".rustup" | ".cargo-home" | "node_modules" | "__pycache__")
        ) {
            continue;
        }
        let path = entry.path();
        let kind = entry.file_type()?;
        // A canonical file list loses which module a symlink selected.
        if kind.is_symlink()
            && source_dirs
                .iter()
                .any(|dir| path.starts_with(dir) || dir.starts_with(&path))
        {
            bail!("cannot track a symlink in Rust sources: {}", path.display());
        }
        if kind.is_dir() {
            collect_files(&path, excluded, source_dirs, rust_only, files)?;
        } else if (kind.is_file() || kind.is_symlink() && path.is_file())
            && (!rust_only || path.extension().is_some_and(|ext| ext == "rs"))
            && !matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("pyc" | "pyo")
            )
        {
            files.insert(path);
        }
    }
    Ok(())
}

fn snapshot_inner(
    metadata: &Value,
    excluded: &[PathBuf],
    extra: &[PathBuf],
    rust_sources: Option<&Path>,
) -> Result<Vec<FileRecord>> {
    let workspace = metadata_path(metadata, "workspace_root")?.canonicalize()?;
    let mut files: BTreeSet<_> = extra.iter().cloned().collect();
    let workspace_inputs =
        ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"].map(|name| workspace.join(name));
    files.extend(
        workspace_inputs
            .into_iter()
            .chain(cargo_inputs(&workspace))
            .filter(|p| p.is_file()),
    );
    for package in metadata_packages(metadata)? {
        if !package["source"].is_null() && rust_sources.is_none() {
            continue;
        }
        let manifest = metadata_path(package, "manifest_path")?.canonicalize()?;
        let root = package_directory(&manifest)?;
        let mut source_dirs = Vec::new();
        if package["source"].is_null() {
            source_dirs.push(root.join("src"));
            // Never omit the manifest, entry files, or effective Cargo configuration.
            files.extend(inherited_manifests(&manifest)?);
            files.extend(cargo_inputs(root).filter(|path| path.is_file()));
            for target in package["targets"]
                .as_array()
                .context("missing Cargo targets")?
            {
                let source = metadata_path(target, "src_path")?;
                let directory = package_directory(source)?;
                // A root build script can sit beside unrelated outputs.
                let build_script = target["kind"][0] == "custom-build";
                let path = if build_script && directory == root {
                    source
                } else {
                    directory
                };
                source_dirs.push(path.to_owned());
                files.insert(source.to_owned());
            }
            files.insert(manifest.clone());
        }
        collect_files(root, excluded, &source_dirs, false, &mut files)?;
    }
    if let Some(rust_sources) = rust_sources {
        collect_files(
            &rust_sources.join("library"),
            excluded,
            &[],
            true,
            &mut files,
        )?;
    }
    let canonical: BTreeSet<_> = files
        .iter()
        .map(|path| {
            path.canonicalize()
                .with_context(|| format!("resolve snapshot input {}", path.display()))
        })
        .collect::<Result<_, _>>()?;
    canonical.iter().map(|path| record(path)).collect()
}

pub fn snapshot(
    metadata: &Value,
    excluded: &[PathBuf],
    extra: &[PathBuf],
) -> Result<Vec<FileRecord>> {
    snapshot_inner(metadata, excluded, extra, None)
}

pub fn snapshot_debug(
    metadata: &Value,
    excluded: &[PathBuf],
    extra: &[PathBuf],
    rust_sources: &Path,
) -> Result<Vec<FileRecord>> {
    snapshot_inner(metadata, excluded, extra, Some(rust_sources))
}

pub fn verify_snapshot(before: &[FileRecord], after: &[FileRecord]) -> Result<()> {
    if before == after {
        return Ok(());
    }
    let original: BTreeMap<_, _> = before.iter().map(|row| (&row.path, row)).collect();
    let current: BTreeMap<_, _> = after.iter().map(|row| (&row.path, row)).collect();
    for path in original
        .keys()
        .chain(current.keys())
        .copied()
        .collect::<BTreeSet<_>>()
    {
        let action = match (original.get(path), current.get(path)) {
            (None, Some(_)) => "added",
            (Some(_), None) => "removed",
            (Some(old), Some(new)) if old != new => "changed",
            _ => continue,
        };
        bail!(
            "source inputs changed during build ({action} {}). Freeze inputs and rebuild. Keep logs and generated files beside the app or declare their directory with --generated-dir.",
            path.display()
        );
    }
    bail!("snapshot input order changed during build")
}

fn private_gzip_json(path: &Path, contents: &impl Serialize) -> Result<()> {
    use std::os::unix::fs::OpenOptionsExt as _;
    let output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .with_context(|| format!("write private source archive {}", path.display()))?;
    gzip_json(output, contents)
}

fn archived_file(file: &FileRecord, path: &Path) -> Result<Value> {
    let contents = fs::read(&file.path).with_context(|| format!("read {}", file.path.display()))?;
    verify_bytes(file, &contents)?;
    Ok(json!({
        "path": path,
        "bytes": file.bytes,
        "sha256": file.sha256,
        "contents_base64": STANDARD.encode(&contents),
    }))
}

pub fn archive_sources(
    sources: &[FileRecord],
    commit: Option<&str>,
    destination: &Path,
) -> Result<()> {
    let first = &sources.first().context("empty source snapshot")?.path;
    let root = package_directory(first)?
        .ancestors()
        .find(|root| sources.iter().all(|row| row.path.starts_with(root)))
        .context("source files have no common parent")?;
    let files = sources
        .iter()
        .map(|file| archived_file(file, file.path.strip_prefix(root)?))
        .collect::<Result<Vec<_>>>()?;
    private_gzip_json(
        destination,
        &json!({
            "format": "cdk-rsx-exact-source-v1",
            "recorded_build_root": format!("{}/", root.display()),
            "files": files,
            "commit": commit,
        }),
    )
}

pub fn archive_debug_sources(
    sources: &[FileRecord],
    generated: &[PathBuf],
    remappings: &[(PathBuf, String)],
    installed_sha256: &str,
    destination: &Path,
) -> Result<()> {
    let mut generated_files = BTreeSet::new();
    for directory in generated {
        if directory.is_dir() {
            collect_files(directory, &[], &[], false, &mut generated_files)?;
        }
    }
    let mut rows: BTreeMap<_, _> = sources
        .iter()
        .cloned()
        .map(|row| (row.path.clone(), row))
        .collect();
    for path in generated_files {
        if path.extension().is_some_and(|ext| ext == "rs")
            || path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(".rs.map.json"))
        {
            let row = record(&path)?;
            rows.insert(row.path.clone(), row);
        }
    }
    let mut precedence: Vec<_> = remappings.iter().collect();
    precedence.sort_by_key(|(physical, _)| std::cmp::Reverse(physical.as_os_str().len()));
    let files = rows
        .values()
        .map(|row| {
            let logical = precedence
                .iter()
                .find_map(|(physical, logical)| {
                    row.path
                        .strip_prefix(physical)
                        .ok()
                        .map(|suffix| Path::new(logical).join(suffix))
                })
                .unwrap_or_else(|| row.path.clone());
            let mut file = archived_file(row, &logical)?;
            file["physical_path"] = serde_json::to_value(&row.path)?;
            Ok(file)
        })
        .collect::<Result<Vec<_>>>()?;
    let mappings: Vec<_> = remappings
        .iter()
        .map(|(physical, logical)| json!({"physical": physical, "logical": logical}))
        .collect();
    private_gzip_json(
        destination,
        &json!({
            "format": "cdk-rsx-debug-sources-v1",
            "installed_sha256": installed_sha256,
            "path_remappings": mappings,
            "files": files,
        }),
    )
}

pub fn remove_completion(output: &Path, stem: &str) -> Result<()> {
    ensure!(safe_name(stem), "invalid artifact filename stem: {stem:?}");
    remove_file(&output.join(format!("{stem}.SHA256SUMS")))
}

fn remove_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("remove {}", path.display())),
    }
}

pub fn safe_name(name: &str) -> bool {
    !name.is_empty() && !matches!(name, "." | "..") && !name.contains(['/', '\\', '\n', '\r', '\0'])
}

/// Move private staged outputs into their public names. The caller owns the
/// output lock and stages on the same filesystem as the output.
pub fn publish(
    stage: &Path,
    output: &Path,
    stem: &str,
    build: &Value,
    sources: &[FileRecord],
    artifacts: &[&str],
    commit: Option<&str>,
) -> Result<PathBuf> {
    ensure!(safe_name(stem), "invalid artifact filename stem: {stem:?}");
    let output = output.canonicalize()?;
    let stage = stage.canonicalize()?;
    ensure!(output != stage, "artifact staging must be private");
    let mut suffixes = BTreeSet::new();
    let mut records = Vec::with_capacity(artifacts.len());
    let mut marker = String::new();
    for suffix in artifacts {
        ensure!(
            safe_name(suffix)
                && !matches!(*suffix, "manifest.json" | "SHA256SUMS")
                && suffixes.insert(*suffix),
            "invalid or duplicate artifact output suffix: {suffix}"
        );
        let name = format!("{stem}.{suffix}");
        let staged = stage.join(&name);
        let mut file = record(&staged)?;
        ensure!(file.path == staged, "staged artifact is a symlink: {name}");
        file.path = output.join(&name);
        marker.push_str(&format!("{}  {name}\n", file.sha256));
        records.push(file);
    }
    let wasm_path = output.join(format!("{stem}.wasm"));
    let wasm = records
        .iter()
        .find(|row| row.path == wasm_path)
        .context("missing staged Wasm")?;
    let manifest_name = format!("{stem}.manifest.json");
    let manifest = stage.join(&manifest_name);
    write_json(
        &manifest,
        &json!({
            "format": FORMAT,
            "implementation": "cdk-rsx",
            "package": build["package"],
            "commit": commit,
            "compiler": fs::read_to_string(stage.join(format!("{stem}.toolchain.txt")))?,
            "wasmSha256": wasm.sha256,
            "features": build["features"],
            "sourceUnchangedDuringBuild": true,
            "buildSeconds": build["build_seconds"],
            "canonicalBuild": build,
            "sources": sources,
            "outputs": records,
        }),
    )?;
    marker.push_str(&format!("{}  {manifest_name}\n", record(&manifest)?.sha256));
    let marker_name = format!("{stem}.SHA256SUMS");
    fs::write(stage.join(&marker_name), marker)?;

    remove_completion(&output, stem)?;
    for suffix in artifacts {
        let name = format!("{stem}.{suffix}");
        fs::rename(stage.join(&name), output.join(&name))
            .with_context(|| format!("publish {}", output.join(&name).display()))?;
    }
    for suffix in [
        "source-archive.json.gz",
        "debug-sources.json.gz",
        "stripped.raw.wasm",
    ] {
        if !suffixes.contains(suffix) {
            remove_file(&output.join(format!("{stem}.{suffix}")))?;
        }
    }
    let published = output.join(manifest_name);
    fs::rename(manifest, &published)?;
    fs::rename(stage.join(&marker_name), output.join(&marker_name))?;
    Ok(published)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_in_rust_sources_cannot_hide_build_inputs() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path();
        let package = root.join("app");
        fs::create_dir_all(package.join("src"))?;
        let manifest = package.join("Cargo.toml");
        fs::write(&manifest, "[workspace]")?;
        let shared = root.join("shared");
        fs::create_dir(&shared)?;
        fs::write(shared.join("lib.rs"), "pub const VALUE: u8 = 1;")?;
        fs::write(package.join("build.rs"), "fn main() {}")?;
        let mut metadata = json!({"workspace_root": package, "packages": [
            {"manifest_path": manifest, "source": null, "targets": [
                {"src_path": package.join("build.rs"), "kind": ["custom-build"]}
            ]}
        ]});
        std::os::unix::fs::symlink(&shared, package.join("manual"))?;
        snapshot(&metadata, &[], &[])?;
        std::os::unix::fs::symlink(&shared, package.join("src/selected"))?;
        let error = snapshot(&metadata, &[], &[]).unwrap_err();
        assert!(error.to_string().contains("src/selected"));
        fs::remove_file(package.join("src/selected"))?;
        fs::write(package.join("lib.rs"), "mod manual;")?;
        metadata["packages"][0]["targets"] =
            json!([{"src_path": package.join("lib.rs"), "kind": ["lib"]}]);
        let error = snapshot(&metadata, &[], &[]).unwrap_err();
        assert!(error.to_string().contains("manual"));
        Ok(())
    }

    #[test]
    fn snapshot_pins_the_owning_manifest_of_local_dependencies() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().canonicalize()?;
        let app = root.join("app");
        let owner = root.join("external/Cargo.toml");
        fs::create_dir(&app)?;
        fs::create_dir(owner.parent().unwrap())?;
        fs::write(app.join("Cargo.toml"), "[workspace]")?;
        fs::write(owner.with_file_name("Cargo.lock"), "unused lock")?;
        let initial = "[workspace.package]\ndescription = 'initial'\n";
        for (dir, declaration) in [
            ("external/crates/dep", ""),
            ("dep", "workspace = '../external'"),
        ] {
            let member = root.join(dir);
            fs::create_dir_all(&member)?;
            let manifest = member.join("Cargo.toml");
            fs::write(
                &manifest,
                format!("[package]\nname = 'dep'\n{declaration}\ndescription.workspace = true"),
            )?;
            fs::write(&owner, initial)?;
            let metadata = json!({
                "workspace_root": app,
                "packages": [{"manifest_path": manifest, "source": null, "targets": []}],
            });
            let before = snapshot(&metadata, &[], &[])?;
            assert!(before.iter().any(|file| file.path == owner));
            assert!(
                !before
                    .iter()
                    .any(|file| file.path == owner.with_file_name("Cargo.lock"))
            );
            let generated = [owner.parent().unwrap().to_owned()];
            assert!(validate_generated_dirs(&metadata, &generated).is_err());
            fs::write(&owner, initial.replace("initial", "changed"))?;
            let error = verify_snapshot(&before, &snapshot(&metadata, &[], &[])?).unwrap_err();
            assert!(error.to_string().contains(&owner.display().to_string()));
        }
        Ok(())
    }
}
