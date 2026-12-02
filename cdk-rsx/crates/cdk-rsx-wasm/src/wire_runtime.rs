use anyhow::{Context, Result, ensure};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const TRANSFORM: &str = "import { stripTypeScriptTypes } from 'node:module';
import { readFileSync } from 'node:fs';
process.stdout.write(stripTypeScriptTypes(readFileSync(0, 'utf8'), {
  mode: 'transform', sourceMap: false,
}));";

/// Identity of the Node executable used to generate Wire clients.
#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct WireNode {
    pub path: PathBuf,
    pub version: String,
    pub bytes: u64,
    pub sha256: String,
}

/// Resolve Node on PATH and record its identity for a build receipt.
pub fn wire_node() -> Result<WireNode> {
    node_identity(Path::new("node"))
}

pub(crate) fn node_identity(executable: &Path) -> Result<WireNode> {
    let output = Command::new(executable)
        .args(["-p", "JSON.stringify([process.execPath,process.version])"])
        .output()
        .context("Wire client generation requires Node.js 24 or newer")?;
    ensure!(
        output.status.success(),
        "could not identify Node.js {}: {}",
        executable.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let (binary, version): (PathBuf, String) =
        serde_json::from_slice(&output.stdout).context("read Node.js executable and version")?;
    let major = version
        .trim_start_matches('v')
        .split('.')
        .next()
        .unwrap_or_default()
        .parse::<u32>()?;
    ensure!(
        major >= 24,
        "Wire client generation requires Node.js 24 or newer; found {version}"
    );
    let path = binary.canonicalize()?;
    ensure!(path.is_file(), "not a regular file: {}", path.display());
    let mut hash = Sha256::new();
    let bytes = io::copy(&mut File::open(&path)?, &mut hash)?;
    Ok(WireNode {
        path,
        version,
        bytes,
        sha256: format!("{:x}", hash.finalize()),
    })
}

fn transform_wire_runtime(node: &Path, source: &Path) -> Result<Vec<u8>> {
    ensure!(
        source
            .extension()
            .is_some_and(|extension| extension == "mts"),
        "expected a Wire .mts source: {}",
        source.display()
    );
    let file = File::open(source).with_context(|| format!("read {}", source.display()))?;
    let output = Command::new(node)
        .args([
            "--disable-warning=ExperimentalWarning",
            "--input-type=module",
            "-e",
            TRANSFORM,
        ])
        .stdin(Stdio::from(file))
        .output()
        .with_context(|| format!("run Node.js at {}", node.display()))?;
    ensure!(
        output.status.success(),
        "transform {}: Node.js exited with {}: {}",
        source.display(),
        output.status,
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output.stdout)
}

pub(crate) fn write_typescript(directory: &Path) -> Result<[PathBuf; 2]> {
    fs::create_dir_all(directory)?;
    let runtime = directory.join("wire-runtime.mts");
    let codec = directory.join("wire-codec.mts");
    fs::write(&runtime, cdk_rsx_wire::typescript::RUNTIME)?;
    fs::write(&codec, cdk_rsx_wire::typescript::UPSTREAM_RUNTIME)?;
    Ok([runtime, codec])
}

/// Transform Wire modules using the recorded Node executable.
pub fn write_wire_javascript(sources: &[PathBuf], node: &WireNode) -> Result<Vec<PathBuf>> {
    let javascript = sources
        .iter()
        .map(|source| transform_wire_runtime(&node.path, source))
        .collect::<Result<Vec<_>>>()?;
    ensure!(
        node_identity(&node.path)? == *node,
        "Node executable changed during Wire client generation"
    );
    let mut outputs = Vec::new();
    for (source, module) in sources.iter().zip(javascript) {
        let output = source.with_extension("mjs");
        let temporary = output.with_extension("mjs.tmp");
        fs::write(&temporary, module)?;
        fs::rename(temporary, &output)?;
        outputs.push(output.canonicalize()?);
    }
    Ok(outputs)
}
