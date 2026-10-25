#!/usr/bin/env python3
import hashlib,json,pathlib,sys
root=pathlib.Path(__file__).resolve().parents[3]
paths=set()
for base in [root/'ver1/crates',root/'research/experiments/2026-10-18-wasm32-option/canister',root/'research/experiments/2026-10-18-wasm32-option/runner']:
 for p in base.rglob('*'):
  if p.is_file() and (p.suffix=='.rs' or p.name in ['Cargo.toml','Cargo.lock']):paths.add(p)
for name in ['ver1/.cargo/config.toml','ver1/rust-toolchain.toml','ver1/tools/env.sh','ver1/tools/wasm-retain/env.sh','research/experiments/2026-10-18-wasm32-option/fingerprint.py','research/experiments/2026-10-18-wasm32-option/build.sh']:
 paths.add(root/name)
json.dump({str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)},sys.stdout,indent=2);print()
