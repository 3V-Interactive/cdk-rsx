use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub(crate) use crate::skills::install_skill;

macro_rules! example_files {
    ($example:literal; $($file:literal),+ $(,)?) => {
        &[
            ("Cargo.toml", include_str!(concat!("../templates/", $example, "/Cargo.toml.in"))),
            ("README.md", include_str!(concat!("../templates/", $example, "/README.md.in"))),
            $(($file, include_str!(concat!("../templates/", $example, "/", $file))),)+
        ]
    };
}

const QUICKSTART: &[(&str, &str)] = example_files!("quickstart";
    "src/lib.rs",
    "src/counter/mod.rs",
    "src/counter/memory/mod.rs",
    "src/counter/memory/v1.rs",
    "src/root/mod.rs",
    "src/root/memory/mod.rs",
    "src/root/memory/v1.rs",
    "test/rehearse.mjs",
);

const TAKT: &[(&str, &str)] = example_files!("takt";
    "build.rs",
    "workflow-guide.json",
    "src/lib.rs",
    "src/root/mod.rs",
    "src/root/memory/mod.rs",
    "src/root/memory/v1.rs",
    "src/workflows/mod.rs",
    "src/workflows/permit/mod.rs",
    "src/workflows/permit/operations.rs",
    "src/workflows/permit/permit.takt.json",
    "src/workflows/permit/memory/mod.rs",
    "src/workflows/permit/memory/v1.rs",
    "test/rehearse.mjs",
);

const SETTLEMENT: &[(&str, &str)] = example_files!("settlement";
    "build.rs",
    "workflow-guide.json",
    "proof/BookRules.tla",
    "proof/Delivery.cfg",
    "proof/Delivery.tla",
    "proof/Escrow.cfg",
    "proof/Escrow.tla",
    "proof/Refund.cfg",
    "proof/TrustMissing.cfg",
    "proof/book.rs",
    "proof/project.py",
    "proof/settlement.smt2",
    "proof/verification.toml",
    "src/book/memory/mod.rs",
    "src/book/memory/v1.rs",
    "src/book/mod.rs",
    "src/lib.rs",
    "src/root/memory/mod.rs",
    "src/root/memory/v1.rs",
    "src/root/mod.rs",
    "src/runtime.rs",
    "src/workflows/mod.rs",
    "src/workflows/payout/memory/mod.rs",
    "src/workflows/payout/memory/v1.rs",
    "src/workflows/payout/mod.rs",
    "src/workflows/payout/operations.rs",
    "src/workflows/payout/payout.takt.json",
    "src/workflows/payout/rules.rs",
    "test/graph.mjs",
    "test/rehearse.mjs",
);

const RECHAIN: &[(&str, &str)] = example_files!("rechain";
    "src/lib.rs",
    "src/history.rs",
    "src/runtime.rs",
    "src/root/mod.rs",
    "src/root/memory/mod.rs",
    "src/root/memory/v1.rs",
    "src/notices/mod.rs",
    "src/notices/memory/mod.rs",
    "src/notices/memory/v1.rs",
    "test/graph.mjs",
    "test/rehearse.mjs",
);

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Example {
    Quickstart,
    Ashroot,
    Takt,
    Settlement,
    Rechain,
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Agent {
    Codex,
    Claude,
}

impl Agent {
    pub(crate) fn project_directory(self) -> &'static str {
        match self {
            Self::Codex => ".agents",
            Self::Claude => ".claude",
        }
    }
}

pub(crate) fn populate_directory(
    path: &Path,
    populate: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let staging = tempfile::Builder::new()
        .prefix(".cdk-rsx-")
        .tempdir_in(parent)
        .with_context(|| format!("stage files in {}", parent.display()))?;
    populate(staging.path())?;
    fs::create_dir(path)
        .with_context(|| format!("create {} (destination must not exist)", path.display()))?;
    // Replace only the empty directory we just reserved. A concurrent writer
    // adding a file there makes rename fail without overwriting its work.
    if let Err(error) = fs::rename(staging.path(), path) {
        let _ = fs::remove_dir(path);
        return Err(error).with_context(|| format!("install files in {}", path.display()));
    }
    Ok(())
}

pub(crate) fn package_name(path: &Path) -> Result<&str> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .context("the project directory must have a Cargo package name")?;
    let mut chars = name.chars();
    ensure!(
        chars
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
            && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_')),
        "choose a project name beginning with an ASCII letter and containing only letters, digits, hyphens, or underscores"
    );
    Ok(name)
}

pub(crate) fn write_support(staging: &Path, toolchain: &str) -> Result<()> {
    fs::create_dir_all(staging.join("test"))?;
    for (relative, text) in [
        (
            ".gitignore",
            include_str!("../templates/quickstart/gitignore"),
        ),
        (
            "test/package.json",
            include_str!("../templates/quickstart/test/package.json"),
        ),
        (
            "test/package-lock.json",
            include_str!("../templates/quickstart/test/package-lock.json"),
        ),
    ] {
        fs::write(staging.join(relative), text).with_context(|| format!("write {relative}"))?;
    }
    fs::write(
        staging.join("rust-toolchain.toml"),
        format!(
            "[toolchain]\nchannel = {toolchain:?}\nprofile = \"minimal\"\ncomponents = [\"rust-src\"]\n"
        ),
    )
    .context("write rust-toolchain.toml")
}

pub(crate) fn new(path: &Path, toolchain: &str, example: Example) -> Result<()> {
    let files = match example {
        Example::Quickstart => QUICKSTART,
        Example::Takt => TAKT,
        Example::Settlement => SETTLEMENT,
        Example::Rechain => RECHAIN,
        Example::Ashroot => return crate::ashroot::new(path, toolchain),
    };
    let name = package_name(path)?;
    populate_directory(path, |staging| {
        write_support(staging, toolchain)?;
        if matches!(example, Example::Rechain) {
            crate::prove::model::notice_example(staging)?;
        }
        for (relative, text) in files {
            let target = staging.join(relative);
            fs::create_dir_all(target.parent().expect("template file has a parent"))?;
            fs::write(
                &target,
                text.replace("@APP_NAME@", name)
                    .replace("@SDK_VERSION@", env!("CARGO_PKG_VERSION")),
            )
            .with_context(|| format!("write {}", target.display()))?;
        }
        Ok(())
    })?;
    println!("Created {}", path.display());
    Ok(())
}

pub(crate) fn resolved_package<'a>(metadata: &'a Value, spec: &str) -> Result<&'a Value> {
    let (name, version) = spec
        .split_once('@')
        .map_or((spec, None), |(name, version)| (name, Some(version)));
    let resolved: BTreeSet<_> = metadata["resolve"]["nodes"]
        .as_array()
        .context("Cargo metadata omitted the resolved app graph")?
        .iter()
        .filter_map(|node| node["id"].as_str())
        .collect();
    let mut matching = metadata["packages"]
        .as_array()
        .context("Cargo metadata omitted packages")?
        .iter()
        .filter(|package| {
            package["name"] == name
                && version.is_none_or(|version| package["version"] == version)
                && package["id"]
                    .as_str()
                    .is_some_and(|id| resolved.contains(id))
        });
    let package = matching
        .next()
        .with_context(|| format!("{spec} is missing from this app's locked Cargo graph"))?;
    ensure!(
        matching.next().is_none(),
        "{spec} is ambiguous in this Cargo graph; select a package with NAME@VERSION"
    );
    Ok(package)
}

pub(crate) fn package_directory(package: &Value) -> Result<PathBuf> {
    let manifest = package["manifest_path"]
        .as_str()
        .context("Cargo package omitted its manifest path")?;
    let root = Path::new(manifest)
        .parent()
        .context("Cargo manifest path has no parent")?;
    root.canonicalize()
        .with_context(|| format!("locate Cargo package directory {}", root.display()))
}

pub(crate) fn docs(metadata: &Value, package: &str, guide: Option<&Path>) -> Result<PathBuf> {
    let root = package_directory(resolved_package(metadata, package)?)?;
    let guide = guide.unwrap_or(Path::new("README.md"));
    ensure!(
        !guide.as_os_str().is_empty()
            && guide
                .components()
                .all(|part| matches!(part, Component::Normal(_))),
        "use a file path relative to the crate, such as docs/guide.md"
    );
    let path = root
        .join(guide)
        .canonicalize()
        .with_context(|| format!("{package} does not ship {}", guide.display()))?;
    ensure!(
        path.starts_with(&root) && path.is_file(),
        "expected a file in {package}"
    );
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn docs_locates_shipped_examples_in_the_resolved_package() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let sdk = directory.path().join("sdk");
        let metadata = json!({
            "packages": [{
                "id": "sdk", "name": "cdk-rsx", "version": "0.1.5",
                "manifest_path": sdk.join("Cargo.toml"),
            }],
            "resolve": {"nodes": [{"id": "sdk"}]},
        });
        let locate = |path: &str| docs(&metadata, "cdk-rsx@0.1.5", Some(Path::new(path)));
        for file in ["examples/leaderboard.rs", "docs/verify-history.mjs"] {
            let path = sdk.join(file);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(&path, "example")?;
            assert_eq!(locate(file)?, path.canonicalize()?);
            assert!(docs(&metadata, "cdk-rsx@0.1.4", Some(Path::new(file))).is_err());
            assert!(locate(path.to_str().unwrap()).is_err());
        }
        fs::write(directory.path().join("outside.rs"), "outside")?;
        for name in ["", "docs", "missing.rs", "../outside.rs"] {
            assert!(locate(name).is_err(), "{name}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("../outside.rs", sdk.join("link.rs"))?;
            assert!(locate("link.rs").is_err());
        }
        Ok(())
    }

    #[test]
    fn existing_files_survive_scaffolding_and_skill_reinstall() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let app = directory.path().join("counter");
        new(&app, "nightly-2026-10-15", Example::Quickstart)?;
        let manifest = app.join("Cargo.toml");
        fs::write(&manifest, "my app")?;
        assert!(new(&app, "nightly-2026-10-15", Example::Quickstart).is_err());
        assert_eq!(fs::read_to_string(manifest)?, "my app");

        let sdk = directory.path().join("sdk");
        let skill = sdk.join("skills/cdk-rsx-app-build");
        fs::create_dir_all(&skill)?;
        fs::write(sdk.join("README.md"), "# SDK")?;
        fs::write(skill.join("SKILL.md"), "# Build")?;
        let metadata = json!({
            "packages": [{
                "id": "sdk", "name": "cdk-rsx", "version": "0.1.0",
                "manifest_path": sdk.join("Cargo.toml"),
            }],
            "resolve": {"nodes": [{"id": "sdk"}]},
        });
        assert_eq!(
            docs(&metadata, "cdk-rsx", None)?,
            sdk.canonicalize()?.join("README.md")
        );
        let target = install_skill(&metadata, &app, "cdk-rsx-app-build", Agent::Codex)?;
        let destination = target.join("SKILL.md");
        assert_eq!(fs::read_to_string(&destination)?, "# Build");
        fs::write(&destination, "# Edited")?;
        assert!(install_skill(&metadata, &app, "cdk-rsx-app-build", Agent::Codex).is_err());
        assert_eq!(fs::read_to_string(&destination)?, "# Edited");
        assert!(install_skill(&metadata, &app, "../cdk-rsx-app-build", Agent::Codex).is_err());
        assert!(docs(&metadata, "cdk-rsx", Some(Path::new("../README.md"))).is_err());
        Ok(())
    }
}
