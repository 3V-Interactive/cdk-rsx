#!/usr/bin/env python3
"""Materialize the published Wire runtime and the SDK's domain-type adapter.

The Rust tool exports TypeScript from its resolved crate. Node's TypeScript
transform handles syntax such as constructor parameter properties; the SDK
neither vendors the codec nor maintains a second JavaScript implementation.
"""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess


TRANSFORM = """import { stripTypeScriptTypes } from 'node:module';
import { readFileSync } from 'node:fs';
process.stdout.write(stripTypeScriptTypes(readFileSync(0, 'utf8'), {
  mode: 'transform', sourceMap: false,
}));
"""


def node_identity(executable="node"):
    located = shutil.which(str(executable))
    if located is None:
        raise ValueError("Wire client generation requires Node.js 24 or newer")
    path = Path(located).resolve(strict=True)
    version = subprocess.check_output([path, "--version"], text=True).strip()
    if int(version.removeprefix("v").split(".")[0]) < 24:
        raise ValueError("Wire client generation requires Node.js 24 or newer")
    binary = path.read_bytes()
    return {"path": str(path), "version": version, "bytes": len(binary),
            "sha256": hashlib.sha256(binary).hexdigest()}


def transform(sources, node):
    """Transform exported .mts files; preserve their relative .mjs imports."""
    outputs = []
    for source in sources:
        source = Path(source)
        if source.suffix != ".mts":
            raise ValueError(f"expected a Wire .mts source: {source}")
        javascript = subprocess.check_output(
            [node["path"], "--disable-warning=ExperimentalWarning", "--input-type=module", "-e", TRANSFORM],
            input=source.read_bytes(),
        )
        output = source.with_suffix(".mjs")
        temporary = output.with_suffix(".mjs.tmp")
        temporary.write_bytes(javascript)
        temporary.replace(output)
        outputs.append(output)
    return outputs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wasm-tool", required=True, type=Path,
                        help="already built cdk-rsx-wasm executable (no implicit Cargo build)")
    parser.add_argument("--out-dir", required=True, type=Path)
    parser.add_argument("--node", default="node")
    args = parser.parse_args()
    node = node_identity(args.node)
    directory = args.out_dir.resolve()
    directory.mkdir(parents=True, exist_ok=True)
    subprocess.run([args.wasm_tool.resolve(strict=True), "wire-runtime", directory], check=True)
    outputs = transform([directory / "wire-runtime.mts", directory / "wire-codec.mts"], node)
    if node_identity(node["path"]) != node:
        raise ValueError("Node executable changed during Wire client generation")
    print(json.dumps({"node": node, "outputs": [str(path) for path in outputs]}, indent=2))


if __name__ == "__main__":
    main()
