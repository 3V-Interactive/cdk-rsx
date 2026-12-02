use crate::preflight::{completed_outputs, verified_bytes};
use anyhow::{Result, ensure};
use serde_json::Value;
use std::path::Path;

pub(crate) fn manifest(build_manifest: &Path) -> Result<Value> {
    let completed = completed_outputs(build_manifest, true)?;
    let wasm = completed.output("wasm")?;
    ensure!(
        completed.manifest["wasmSha256"] == wasm.sha256,
        "Wasm role/hash mismatch"
    );
    let descriptor = completed.output("wire.json")?;
    cdk_rsx_wasm::wire_manifest(&verified_bytes(wasm)?, &verified_bytes(descriptor)?)
}
