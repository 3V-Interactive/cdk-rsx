#!/usr/bin/env python3
"""Print local build-input fingerprints without writing caches outside V1."""
import hashlib
from pathlib import Path

root = Path(__file__).resolve().parent.parent
paths = {root / name for name in (
    "Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml",
    ".cargo/config", ".cargo/config.toml", "benchmarks/run-native.sh",
    "benchmarks/fingerprint.py", "benchmarks/render-report.py",
)}
# Include non-Rust files too: a future include_bytes!/build.rs input must not
# silently disappear from provenance simply because it has another extension.
paths.update(path for path in (root / "crates").rglob("*") if path.is_file())
for path in sorted(paths):
    if path.is_file():
        print(hashlib.sha256(path.read_bytes()).hexdigest(), path.relative_to(root))
