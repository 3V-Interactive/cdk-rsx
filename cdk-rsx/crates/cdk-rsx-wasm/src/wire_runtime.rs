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

// ic-wire 0.37.1 uses parameter properties, which TypeScript's
// erasableSyntaxOnly rejects. Expand only these constructors into explicit
// fields and assignments. Keep the codec logic and public WireError API.
const CODEC_CONSTRUCTORS: &[(&str, &str)] = &[
    (
        r#"export class WireError extends Error {
  override name = 'WireError';
  constructor(
    readonly code: 'limit' | 'malformed' | 'identity' | 'value' | 'incompatible',
    readonly reason?: 'short_header' | 'trailing_bytes',
    message = `wire ${code}`,
  ) { super(message); }
}"#,
        r#"export class WireError extends Error {
  readonly code: 'limit' | 'malformed' | 'identity' | 'value' | 'incompatible';
  readonly reason?: 'short_header' | 'trailing_bytes' | undefined;
  override name = 'WireError';
  constructor(
    code: WireError['code'],
    reason?: WireError['reason'],
    message = `wire ${code}`,
  ) {
    super(message);
    this.code = code;
    this.reason = reason;
  }
}"#,
    ),
    (
        r#"class Lookup {
  private readonly aliases = new WeakMap<Ref, Resolution>();
  private readonly variantIds = new WeakMap<readonly Variant[], Map<number, Variant>>();
  constructor(private readonly types: Types) {}"#,
        r#"class Lookup {
  private readonly types: Types;
  private readonly aliases = new WeakMap<Ref, Resolution>();
  private readonly variantIds = new WeakMap<readonly Variant[], Map<number, Variant>>();
  constructor(types: Types) { this.types = types; }"#,
    ),
    (
        r#"class Writer {
  bytes: Uint8Array;
  constructor(readonly limit: number, public offset = 0) { this.bytes = new Uint8Array(Math.min(limit, 64)); }"#,
        r#"class Writer {
  readonly limit: number;
  offset: number;
  bytes: Uint8Array;
  constructor(limit: number, offset = 0) {
    this.limit = limit;
    this.offset = offset;
    this.bytes = new Uint8Array(Math.min(limit, 64));
  }"#,
    ),
    (
        r#"class Reader {
  readonly view: DataView;
  constructor(readonly bytes: Uint8Array, public offset = 0) { this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength); }"#,
        r#"class Reader {
  readonly bytes: Uint8Array;
  offset: number;
  readonly view: DataView;
  constructor(bytes: Uint8Array, offset = 0) {
    this.bytes = bytes;
    this.offset = offset;
    this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  }"#,
    ),
];

pub(crate) fn erasable_codec_typescript() -> Result<String> {
    let mut codec = cdk_rsx_wire::typescript::UPSTREAM_RUNTIME.to_owned();
    for (upstream, erasable) in CODEC_CONSTRUCTORS {
        ensure!(
            codec.matches(upstream).count() == 1,
            "unexpected upstream IC Wire TypeScript source at {}; review the erasable syntax adaptation",
            upstream.lines().next().unwrap_or_default()
        );
        codec = codec.replace(upstream, erasable);
    }
    Ok(codec)
}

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
    let codec_source = erasable_codec_typescript()?;
    fs::create_dir_all(directory)?;
    let runtime = directory.join("wire-runtime.mts");
    let codec = directory.join("wire-codec.mts");
    fs::write(&runtime, cdk_rsx_wire::typescript::RUNTIME)?;
    fs::write(&codec, codec_source)?;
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
