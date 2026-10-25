#!/usr/bin/env python3
"""Close the selected SDK's existing five qualification phases, without reruns."""
from pathlib import Path
from datetime import datetime, timezone
import hashlib
import json

ROOT = Path(__file__).resolve().parents[3]
OUT = ROOT / 'research/artifacts/2026-10-18-bulk-migration'
QUAL = OUT / 'selected-qualification'
EXPECTED = '08c42ef5b2cfcc73b2a1e2f7de36b8ed0635a3ec58d65d0f48da6c3b3af71215'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def record(path):
    return dict(path=str(path.relative_to(ROOT)), bytes=path.stat().st_size, sha256=digest(path))


def main():
    phases = []
    for name in ('native', 'apps', 'memory', 'collections', 'raw'):
        path = QUAL / f'{name}.json'
        data = json.loads(path.read_text())
        assert data['exit_code'] == 0 and data['source_unchanged']
        assert data['source_inventory_sha256'] == EXPECTED and data['source_files'] == 361
        process_path = QUAL / f'{name}-processes.json'
        process = json.loads(process_path.read_text())
        assert process['returncode'] == 0 and not process['remaining_owned_descendants']
        assert digest(QUAL / f'{name}.log') == data['log_sha256']
        assert digest(QUAL / f'{name}.sh') == data['script_sha256']
        assert digest(QUAL / f'{name}-source-before.sha256') == EXPECTED
        assert (QUAL / f'{name}-source-before.sha256').read_bytes() == (QUAL / f'{name}-source-after.sha256').read_bytes()
        phases.append(dict(phase=name, receipt=record(path), processes=record(process_path)))
    artifacts = sorted(p for pattern in ('canonical/*.wasm', 'standalone/*.wasm',
                        'memory-demo-artifacts/*.wasm', 'new-collections/wasm/*.wasm',
                        'raw-lifetimes/*.wasm') for p in QUAL.glob(pattern))
    assert len(artifacts) == len(set(artifacts)) == 30
    native = json.loads((QUAL / 'native.json').read_text())
    report = dict(status='passed', closed_utc=datetime.now(timezone.utc).isoformat(),
                  selected_sdk_inventory_sha256=EXPECTED, selected_sdk_inputs=361,
                  rust_test_executions=native['rust_test_executions'],
                  rust_suites=native['rust_suites'], ignored_examples=native['ignored'],
                  phases=phases, fresh_correctness_wasms=[record(p) for p in artifacts],
                  scope='Native/static checks and thirty fresh actual PocketIC correctness Wasms; benchmark and migration performance have separate receipts.',
                  historical_attempt='qualification/native.json preserves the failed provisional compile (zero tests); final-qualification/ preserves successful but superseded 53dd correctness, whose Hash grouping failed performance.')
    target = OUT / 'qualification.json'
    assert not target.exists(), 'Preserve the existing closeout before running again'
    target.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: report[k] for k in ('status', 'rust_test_executions', 'rust_suites')}) + '\n30 fresh correctness Wasms')


if __name__ == '__main__':
    main()
