#!/usr/bin/env python3
"""Hash the current local Cargo source/config closure using the canonical guard."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys

SDK = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('canonical_builder', SDK / 'tools/build-app.py')
builder = importlib.util.module_from_spec(spec)
spec.loader.exec_module(builder)
output = Path(sys.argv[1]).resolve()
documents = [json.loads(subprocess.check_output([
    'cargo', 'metadata', '--manifest-path', str(SDK / 'Cargo.toml'), '--locked', '--offline', '--format-version=1'], cwd=SDK))]
rows = builder.source_snapshot(documents, output=output.parent,
    target=Path(os.environ.get('CARGO_TARGET_DIR', SDK / 'target')),
    cargo_home=Path(os.environ.get('CARGO_HOME', SDK / '.cargo-home')),
    extra_files=[path for path in (SDK / 'tools').rglob('*') if path.suffix in ('.py', '.sh', '.mjs')])
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(''.join(f"{row['sha256']}  {Path(row['path']).relative_to(SDK.parent)}\n" for row in rows))
