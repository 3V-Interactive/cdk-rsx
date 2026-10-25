#!/usr/bin/env python3
from pathlib import Path
import hashlib,json,shutil
out=Path(__file__).resolve().parent
repo=next(p for p in out.parents if (p/'ver1/Cargo.toml').exists())
old=repo/'research/artifacts/2026-10-16-store-sessions-pools/map-search'
dest=out/'map-search'
assert not dest.exists(), 'immutable output exists'
shutil.copytree(old/'inputs',dest/'inputs')
for placement in ['retained','stable']:
    for suffix in ['wasm','did','memory.json','inspect.json']:
        shutil.copy2(out/'inputs'/f'rsx-{placement}.{suffix}',dest/'inputs'/f'rsx-{placement}.{suffix}')
shutil.copy2(out/'inputs/toolchain.txt',dest/'inputs/toolchain.txt')
shutil.copy2(out/'map-search-runner.bin',dest/'runner.bin')
shutil.copy2(repo/'bench/artifacts/source-manifest.json',repo/'bench/artifacts/source-before-map-search-build.json')
shutil.copy2(out/'source.json',dest/'source-before.json')
(dest/'input-manifest.json').write_text(json.dumps({str(p.relative_to(dest)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(dest.rglob('*')) if p.is_file()},indent=2)+'\n')
print(dest)
