#!/usr/bin/env python3
"""Hash every compiled local input; artifacts and target caches are excluded."""
import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parent
paths = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "build.sh", "fingerprint.py"]
paths += [str(path.relative_to(root)) for folder in ("src", "protocol") for path in (root / folder).rglob("*") if path.is_file()]
print(json.dumps({path: hashlib.sha256((root / path).read_bytes()).hexdigest() for path in sorted(paths)}, indent=2))
