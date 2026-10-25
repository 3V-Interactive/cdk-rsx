#!/usr/bin/env python3
import hashlib
import json
from pathlib import Path
import sys

experiment=Path(__file__).resolve().parents[1]
repo=experiment.parents[2]
files=[p for p in experiment.rglob("*") if p.is_file() and p.suffix in (".rs",".toml",".lock",".py",".sh")]
files.extend(repo/p for p in ("ver1/tools/env.sh","ver1/tools/wasm-retain/env.sh","ver1/rust-toolchain.toml","ver1/.cargo/config.toml","bench/tools/run-api-shards.py"))
manifest={str(p.relative_to(repo)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}
Path(sys.argv[1]).write_text(json.dumps(manifest,indent=2)+"\n")
