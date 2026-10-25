#!/usr/bin/env python3
"""Select disjoint current-API evidence; never republish either canonical run."""
from pathlib import Path
from datetime import datetime, timezone
import csv
import hashlib
import json

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'research/artifacts/2026-10-18-bulk-migration'
BASE = ROOT / 'bench/results/2026-10-18-005542/merged'
HASH = ROOT / 'bench/results/2026-10-18-011218/merged'
HASH_KINDS = {'hash-map', 'hash-set'}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def receipt(path):
    return dict(path=str(path.relative_to(ROOT)), sha256=sha(path))


def read_rows(path):
    with path.open(newline='') as stream:
        return list(csv.DictReader(stream))


def main():
    old, new = [json.loads((directory / 'provenance.json').read_text()) for directory in (BASE, HASH)]
    assert old['coverage']['status'] == new['coverage']['status'] == 'pass'
    assert old['full_default_matrix'] and not new['full_default_matrix']
    for field in ('runner_sha256', 'pocketic_sha256', 'pocketic_version', 'toolchain'):
        assert old['provenance'][field] == new['provenance'][field], field
    inherited = [r for r in read_rows(BASE / 'summary.csv') if r['kind'] not in HASH_KINDS]
    fresh = read_rows(HASH / 'summary.csv')
    assert {r['kind'] for r in fresh} == HASH_KINDS
    assert len(inherited) == 2418 and len(fresh) == 654
    rows = sorted(inherited + fresh, key=lambda r: (r['kind'], r['placement'], int(r['size']), r['operation']))
    keys = [(r['kind'], r['placement'], int(r['size']), r['operation']) for r in rows]
    assert len(keys) == len(set(keys)) == 3072
    assert len({k[:3] for k in keys}) == 78
    assert all(r['trials'] == '3' and r['body_min'] == r['body_max'] and r['loop_min'] == r['loop_max'] for r in rows)
    lineage = json.loads((OUT / 'selected-expanded-build/lineage.json').read_text())
    passed = {r['name'] for r in lineage['wasms'] if r['equal']}
    assert len(passed) == 22
    for name, artifact in old['artifacts'].items():
        if not name.startswith(('hash-map-', 'hash-set-')):
            selected = OUT / 'selected-expanded-build/artifacts' / f'{name}.wasm'
            assert name in passed and sha(selected) == artifact['sha256']
    manifest = json.loads((HASH.parent / 'source-before-build.json').read_text())
    selected_manifest = json.loads((OUT / 'selected-expanded-build/source-before.json').read_text())
    assert manifest == selected_manifest
    with (OUT / 'selected-api-summary.csv').open('w', newline='') as stream:
        writer = csv.DictWriter(stream, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    report = dict(status='passed disjoint selected-source API coverage', canonical_republication=False,
                  selected_sdk_inventory_sha256='08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215',
                  closed_utc=datetime.now(timezone.utc).isoformat(), cases=3072, samples=9216, cohorts=78,
                  inherited=dict(families=11, cases=2418, samples=7254, source=receipt(BASE / 'provenance.json'),
                                 exact_selected_wasm_lineage=receipt(OUT / 'selected-expanded-build/lineage.json')),
                  fresh=dict(families=2, cases=654, samples=1962, source=receipt(HASH / 'provenance.json')),
                  summary=receipt(OUT / 'selected-api-summary.csv'),
                  matched_preservation=receipt(OUT / 'selected-old-eleven-lineage.json'),
                  hash_matched_gate=receipt(ROOT / 'research/experiments/2026-10-17-bulk-migration/hash/evidence/qualification.json'),
                  limits='Current complete API coverage is a disjoint evidence selection, not a new single-run canonical publication. Old matched preservation covers eleven families; Hash has separate actual matched gates. Boundary memory is not a peak.')
    target = OUT / 'performance.json'
    assert not target.exists(), 'Preserve existing closeout'
    target.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: report[k] for k in ('status', 'cases', 'samples', 'cohorts')}))


if __name__ == '__main__':
    main()
