#!/usr/bin/env python3
"""Read-only review of the selected executable and catalog-pinned IC sources."""
import datetime
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path('/srv/shared/code/icrustmem')
OUT = ROOT / 'playground/minima-collections-20261021/results/review'
IC = Path('/srv/shared/ic')
BINARY = Path('/home/devbox/.local/bin/pocket-ic')
sha = lambda data: hashlib.sha256(data).hexdigest()

catalog_raw = subprocess.check_output([str(BINARY), 'explain', '--compact'])
catalog = json.loads(catalog_raw)
sources = {}

def visit(value):
    if isinstance(value, dict):
        if isinstance(value.get('file'), str) and isinstance(value.get('sha256'), str):
            name = value['file']
            previous = sources.setdefault(name, value['sha256'])
            assert previous == value['sha256'], name
        for child in value.values():
            visit(child)
    elif isinstance(value, list):
        for child in value:
            visit(child)

visit(catalog)
checks = []
for name, expected in sorted(sources.items()):
    path = IC / name
    assert path.resolve().is_relative_to(IC)
    data = path.read_bytes()
    actual = sha(data)
    checks.append({'file': name, 'bytes': len(data), 'expectedSha256': expected,
                   'actualSha256': actual, 'match': actual == expected})
assert checks and all(row['match'] for row in checks)
prior = ROOT / 'playground/rust-page-control-20261021/results/ic-review/compiled-catalog.json'
receipt = {
    'recordedUtc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
    'projectHead': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip(),
    'reviewBase': 'c2e3b59ef24e4b793353635820b1d734eace31bf',
    'binary': {'path': str(BINARY), 'sha256': sha(BINARY.read_bytes()),
               'version': subprocess.check_output([str(BINARY), '--version'], text=True).strip()},
    'catalog': {'sha256': sha(catalog_raw), 'embeddedIdentity': catalog['catalog_sha256'],
                'sameBytesAsPreviousReviewedCatalog': catalog_raw == prior.read_bytes()},
    'icHead': subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=IC, text=True).strip(),
    'sourceChecks': checks,
    'qualification': 'Catalog-listed source hashes match the selected executable. This is not full source-to-binary provenance, an IC rebuild, a guest build, or a canister measurement.'
}
OUT.mkdir(parents=True, exist_ok=True)
(OUT / 'computation-catalog.json').write_bytes(catalog_raw)
(OUT / 'source-audit.json').write_text(json.dumps(receipt, indent=2) + '\n')
print(json.dumps({'status': 'PASS', 'sourceFiles': len(checks),
                  'binarySha256': receipt['binary']['sha256'],
                  'samePriorCatalog': receipt['catalog']['sameBytesAsPreviousReviewedCatalog']}))
