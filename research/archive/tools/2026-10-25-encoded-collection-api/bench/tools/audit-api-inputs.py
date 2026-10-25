#!/usr/bin/env python3
"""Compare actual compiler-emitted local inputs with the frozen source closure."""
from pathlib import Path
import hashlib,json,os,shlex
root=Path(__file__).resolve().parents[1]
repo=root.parent
manifest=json.loads((root/'artifacts/source-manifest.json').read_text())
kinds=os.getenv('BENCH_KINDS','map,set,deque,history-ring,append-log,node-store,rtree,cell,blob,radix-map,hash-map,hash-set,bloom-filter').split(',')
placements=os.getenv('BENCH_PLACEMENTS','retained,stable').split(',')
dependencies={}
for kind in kinds:
    for placement in placements:
        path=root/f'artifacts/api/dep-info/{kind}-{placement}.d'
        logical=path.read_text().replace('\\\n','')
        words=shlex.split(logical.splitlines()[0].split(': ',1)[1])
        local=[]
        for word in words:
            source=Path(word).resolve()
            if not source.is_relative_to(repo) or 'target' in source.relative_to(repo).parts:continue
            relative=os.path.relpath(source,root)
            assert relative in manifest,f'compiler input missing from source manifest: {relative}'
            assert hashlib.sha256(source.read_bytes()).hexdigest()==manifest[relative],f'compiler input changed: {relative}'
            local.append(relative)
        assert local,f'no local compiler dependencies: {path}'
        dependencies[f'{kind}-{placement}']={'dep_info_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'inputs':sorted(set(local))}
record={'method':'Cargo compiler-emitted transitive dep-info captured immediately after every final selected-target Wasm build; all repository non-target dependencies must be frozen and hash-equal. Manifests, lockfiles, scripts and compiler configuration are additionally frozen.','dependencies':dependencies,'missing':[]}
(root/'artifacts/api/compiler-input-audit.json').write_text(json.dumps(record,indent=2)+'\n')
print('PASS compiler input closure:',len(set(p for v in dependencies.values() for p in v['inputs'])),'local inputs')
