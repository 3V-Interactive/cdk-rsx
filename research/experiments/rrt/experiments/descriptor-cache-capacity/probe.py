#!/usr/bin/env python3
"""Native-only fixed-capacity screen; use an exclusively owned source checkout."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import statistics
import subprocess
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
OUT = ROOT / 'rrt/tmp/descriptor-capacity-screen'
TARGET = ROOT / 'rrt/tmp/target-descriptor-capacity'
SOURCE = ROOT / 'ver1/crates/cdk-rsx-store/src/storage.rs'
HARNESS = ROOT / 'rrt/research/experiments/write-descriptor-cache'
COMMITS = {16: '8da9a43612c458e074b3180ac4434ca657b57469',
           32: '39824f0725cbd598edeeaab7e00a42beb9f5e226',
           64: '5388e6d2fa06e0b8d96e30b5f869261abbf8d427'}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def source_at(commit):
    return subprocess.check_output(['git', 'show', f'{commit}:ver1/crates/cdk-rsx-store/src/storage.rs'], cwd=ROOT)


def build():
    assert SOURCE.read_bytes() == source_at(COMMITS[64]), 'start with frozen64 source'
    OUT.mkdir(parents=True, exist_ok=False)
    original = SOURCE.read_bytes()
    records = []
    try:
        for capacity in [64, 16, 32]:
            for counters in [False, True]:
                name = f'capacity{capacity}-' + ('counts' if counters else 'timing')
                SOURCE.write_bytes(source_at(COMMITS[capacity]))
                if counters:
                    subprocess.run(['git', 'apply', '--unidiff-zero', str(HERE / 'instrumentation.patch')], cwd=ROOT, check=True)
                flags = '--check-cfg=cfg(descriptor_cache_probe)' + (' --cfg descriptor_cache_probe' if counters else '')
                command = (f'export CARGO_TARGET_DIR={shlex.quote(str(TARGET))}\n'
                           'source ver1/tools/env.sh\n'
                           f'export RUSTFLAGS={shlex.quote(flags)}\n'
                           f'cargo build --manifest-path {shlex.quote(str(HARNESS / "Cargo.toml"))} --release --locked --offline -j4')
                start = time.monotonic()
                with (OUT / f'{name}.log').open('wb') as log:
                    subprocess.run(['bash', '-c', command], cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True)
                binary = OUT / name
                shutil.copy2(TARGET / 'x86_64-unknown-linux-gnu/release/write-descriptor-cache', binary)
                inputs = list((ROOT / 'ver1/crates/cdk-rsx-store/src').rglob('*.rs'))
                inputs += [ROOT / p for p in ['ver1/Cargo.toml', 'ver1/Cargo.lock', 'ver1/rust-toolchain.toml',
                                             'ver1/tools/env.sh', 'ver1/crates/cdk-rsx-store/Cargo.toml']]
                inputs += [HARNESS / p for p in ['Cargo.toml', 'Cargo.lock', 'src/main.rs']]
                inputs += [HERE / 'instrumentation.patch', HERE / 'probe.py']
                record = dict(name=name, capacity=capacity, source=COMMITS[capacity],
                              counters=counters, binary_sha256=sha(binary),
                              build_seconds=time.monotonic() - start, flags=flags,
                              inputs={str(p.relative_to(ROOT)): sha(p) for p in sorted(inputs)})
                if not counters:
                    record['semantics'] = json.loads(subprocess.check_output([str(binary), 'semantics']))
                records.append(record)
                (OUT / 'build-receipt.json').write_text(json.dumps(dict(
                    variants=records, exclusive_source=str(ROOT), exclusive_target=str(TARGET),
                    content_freshness=dict(CARGO_UNSTABLE_CHECKSUM_FRESHNESS='true',
                                           CARGO_BUILD_FINGERPRINT='content')), indent=2) + '\n')
                print(name, f'{record["build_seconds"]:.3f}s', flush=True)
    finally:
        SOURCE.write_bytes(original)
    assert SOURCE.read_bytes() == original


def run():
    records = json.loads((OUT / 'build-receipt.json').read_text())['variants']
    for record in records:
        assert sha(OUT / record['name']) == record['binary_sha256']
    profiles = [(1, 1), (16, 1), (16, 16), (32, 1), (32, 32),
                (64, 1), (64, 64), (128, 1), (1024, 1)]
    rows = []
    for working, touches in profiles:
        for edit in [False, True]:
            for trial in range(4):
                counters = trial == 3
                capacities = [16, 32, 64]
                rotation = (trial + int(edit) + working) % 3
                capacities = capacities[rotation:] + capacities[:rotation]
                for capacity in capacities:
                    name = f'capacity{capacity}-' + ('counts' if counters else 'timing')
                    row = json.loads(subprocess.check_output([
                        str(OUT / name), str(working), str(touches), '100000',
                        'edit' if edit else 'read', str(trial)], timeout=60))
                    row.update(capacity=capacity, binary=name)
                    if counters:
                        expected_misses = working if working <= capacity else 100000 * touches
                        assert row['misses'] == expected_misses, row
                        assert row['decodes'] == expected_misses, row
                    rows.append(row)
            print('profile', working, touches, 'edit' if edit else 'read', flush=True)
    (OUT / 'rows.json').write_text(json.dumps(rows, indent=2) + '\n')
    summary = []
    for working, touches in profiles:
        for edit in [False, True]:
            selected = [r for r in rows if (r['working'], r['touches'], r['edit']) == (working, touches, edit)]
            medians = {c: statistics.median(r['ns'] for r in selected if r['capacity'] == c and not r['capture'])
                       for c in [16, 32, 64]}
            counts = {c: next(r for r in selected if r['capacity'] == c and r['capture']) for c in [16, 32, 64]}
            assert len({(r['writes'], r['write_bytes']) for r in counts.values()}) == 1
            summary.append(dict(working=working, touches=touches, edit=edit, median_ns=medians,
                                ratios_vs64={c: ns / medians[64] for c, ns in medians.items()},
                                counters=counts))
    result = dict(scope='Native raw Store mechanism,216 fresh processes,3 timing trials +1 separate counter trial/profile/capacity. No IC projection. Population/reopen/no-op/verification/reclamation outside timing.',
                  profiles=summary, processes=len(rows), source_restored=SOURCE.read_bytes() == source_at(COMMITS[64]))
    assert result['source_restored']
    (OUT / 'summary.json').write_text(json.dumps(result, indent=2) + '\n')


if __name__ == '__main__':
    build()
    run()
