from pathlib import Path
import datetime
import gzip
import hashlib
import io
import json
import re
import shutil
import tarfile

repo = Path('/srv/shared/code/icrustmem')
source = repo / 'rrt/tmp/perf-round1/worktrees/phase4-qual'
raw = source / 'rrt/tmp/phase4-takt'
packet = repo / 'rrt/research/qualification/perf-round1-phase4-takt'
packet.mkdir(parents=True, exist_ok=True)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')

build = json.loads((raw / 'build-receipt.json').read_text())
actual = json.loads((raw / 'ic-report.json').read_text())
outer = json.loads((raw / 'outer-source.json').read_text())
launch = json.loads((raw / 'ic-launch.json').read_text())
parallel = json.loads((raw / 'parallel-build-launch.json').read_text())
timing = json.loads((raw / 'parallel-process-timing.json').read_text())
initial = json.loads((raw / 'outer-build-launch.json').read_text())
checks = {k: v for k, v in actual.items() if isinstance(v, bool)}
assert len(checks) == 16 and all(checks.values())
assert launch['returncode'] == 0
assert actual['build_receipt_sha256'] == sha(raw / 'build-receipt.json')
assert build['source_unchanged_during_build']
assert parallel['source_unchanged_during_build']
assert initial['source_unchanged_during_build']
assert len(outer['files']) == 497
for item in outer['files']:
    assert sha(source / item['path']) == item['sha256'], item['path']
assert sha(raw / outer['snapshot']) == outer['snapshot_sha256']
artifacts = []
members = []
for item in build['artifacts']:
    directory = raw / item['fixture']
    wasm = directory / 'rrt-takt-probe.wasm'
    assert sha(wasm) == item['sha256']
    marker = directory / 'rrt-takt-probe.SHA256SUMS'
    marked = []
    for line in marker.read_text().splitlines():
        digest, filename = line.split(maxsplit=1)
        filename = filename.lstrip('*')
        path = directory / filename
        assert sha(path) == digest
        marked.append(filename)
    assert len(marked) == 6
    for path in sorted(directory.iterdir()):
        if path.is_file():
            members.append((path, str(path.relative_to(raw))))
    artifacts.append({**item, 'path': str(wasm.relative_to(repo)), 'archiveMember': f"{item['fixture']}/rrt-takt-probe.wasm", 'canonicalSixOutputHashesVerified': True})

# One deterministic archive preserves the exact canonical outputs, including Wasm.
tarbytes = io.BytesIO()
with tarfile.open(fileobj=tarbytes, mode='w') as tar:
    for path, name in members:
        data = path.read_bytes()
        entry = tarfile.TarInfo(name)
        entry.size = len(data)
        entry.mode = 0o644
        entry.mtime = 0
        tar.addfile(entry, io.BytesIO(data))
(packet / 'artifacts.tar.gz').write_bytes(gzip.compress(tarbytes.getvalue(), mtime=0))
for name in ['build-receipt.json', 'ic-report.json', 'ic-launch.json', 'outer-build-launch.json', 'outer-source.json', 'outer-source.json.gz', 'parallel-build-launch.json', 'parallel-process-timing.json', 'parallel-handoff.json', 'source-before.json']:
    shutil.copyfile(raw / name, packet / name)
for name in ['build-v1.log', 'build-v2.log', 'build-bad.log', 'build-changed.log', 'outer-build.log', 'ic-run.log']:
    (packet / (name + '.gz')).write_bytes(gzip.compress((raw / name).read_bytes(), mtime=0))
shutil.copyfile(repo / 'rrt/tmp/phase4-takt-pocketic.log', packet / 'pocketic.log')
for name in ['guard-takt-lifecycle.py', 'parallel-takt-lifecycle.py', 'phase4-takt-run.py', 'phase4-takt-runner-reuse.json']:
    shutil.copyfile(repo / 'rrt/tmp/perf-round1' / name, packet / name)
(packet / 'runner').mkdir(exist_ok=True)
for name in ['src/main.rs', 'Cargo.toml', 'run.py', 'build.py']:
    target = packet / 'runner' / Path(name).name
    shutil.copyfile(source / 'rrt/tests/takt-ic' / name, target)

runner = json.loads((packet / 'phase4-takt-runner-reuse.json').read_text())
assert sha(Path(runner['runner'])) == actual['runner_sha256'] == runner['runnerSha256']
assert sha(repo / 'ver1/tmp/pocketic16/pocket-ic') == actual['server_sha256']
stage_times = {}
for fixture in ['v1', 'v2', 'bad', 'changed']:
    lines = (raw / f'build-{fixture}.log').read_text().splitlines()
    stage_times[fixture] = {
        'cargoStageTimes': [re.search(r'in (.+)$', line).group(1) for line in lines if line.lstrip().startswith('Finished ')],
        'packageCacheWaitMessages': sum('Blocking waiting for file lock on package cache' in line for line in lines),
        'targetCacheWaitMessages': sum('Blocking waiting for file lock on build directory' in line for line in lines),
        'mtimeToContentDirtyUnits': sum(line.lstrip().startswith('Dirty ') and 'prior compilation fingerprinted build inputs using `mtime`' in line for line in lines),
    }
wall = (datetime.datetime.fromisoformat(parallel['finishedAt']) - datetime.datetime.fromisoformat(initial['startedAt'])).total_seconds()
receipt = {
    'status': 'PASS: all 16 unchanged Takt actual IC lifecycle checks',
    'scope': 'Combined runtime lifecycle qualification, separate from throughput and complete-instruction measurements. No production or fixture behavior edits.',
    'sourceHead': initial['sourceHead'],
    'sourceTree': str(source.relative_to(repo)),
    'sourceGuard': {'completeOuterFiles': len(outer['files']), 'historicalInnerFiles': build['source_file_count'], 'innerSourceSha256': build['source_sha256'], 'outerSnapshotSha256': outer['snapshot_sha256'], 'unchangedAcrossAllBuilds': True, 'recheckedAtArchive': True, 'metadata': 'outer-source.json', 'snapshot': 'outer-source.json.gz'},
    'build': {'canonicalBuilder': 'ver1/tools/build-app.py from exact frozen 3a source', 'contentFreshness': initial['environment'], 'artifacts': artifacts, 'archive': {'path': 'artifacts.tar.gz', 'sha256': sha(packet / 'artifacts.tar.gz'), 'members': len(members)}, 'stageTimes': stage_times, 'allBuildsOrchestrationWallSeconds': wall, 'timingScope': 'Orchestration wall includes v1/v2 serial builds and parallel bad/changed handoff. Cargo stage times include package-cache lock waits of unknown length. Final two process observations have <=250ms poll delay; sequential parent wait time overcounts changed completion.', 'parallelProcessTimings': timing, 'handoff': 'Only the waiting serial parent was paused, then deliberately terminated after its live v2 child finished. No active build restarted or cache cloned. Original returncode -15 is intentional orchestration, not a compiler failure. Full before/after guards and all four canonical markers passed.'},
    'actualIC': {'checks': checks, 'count': len(checks), 'hostExecutionSeconds': launch['hostExecutionSeconds'], 'returncode': launch['returncode'], 'report': 'ic-report.json', 'reportSha256': sha(packet / 'ic-report.json'), 'buildReceiptSha256': sha(packet / 'build-receipt.json'), 'runnerSha256': actual['runner_sha256'], 'serverSha256': actual['server_sha256'], 'launch': 'ic-launch.json', 'expectedRejections': 'SchemaMismatch and unresolved external address pins; rejection preserves the old program/state. Late callback trap and sibling completion are intentional lifecycle checks, not performance failures.'},
    'runnerReuse': {'proof': 'phase4-takt-runner-reuse.json', 'behavior': 'Unchanged previously qualified 16-case native runner, only host wrapper root/temp/log paths adjusted.', 'dependencyScope': 'Runner has no SDK/runtime dependencies. Source, manifest and executable match previous qualification. Only whole-lock delta is unrelated rrt-reactor-ic adding cdk-rsx-reactor; all other resolved packages and the Takt runner closure are identical.'},
    'coverageLimits': 'Existing scalar Takt probe exercises fitting inline payloads, typed u64-to-u128 conversion, KEEP, failed upgrade, definition graph blocking, late/sibling callbacks, timeout and unresolved ReadOnly addresses. External/scalar fallback and owning ByteSlot/NativeSlice ValueSlot alias, late-trap, bounded reclaim and two KEEP cases are qualified by the separate ValueSlot10 actual IC packet at ver1/research/experiments/value-slot-ic/receipt.json. This is not full behavioral parity proof for every RRT API.',
}
receipt['files'] = [{'path': str(path.relative_to(packet)), 'bytes': path.stat().st_size, 'sha256': sha(path)} for path in sorted(packet.rglob('*')) if path.is_file() and path.name not in ['receipt.json', 'README.md']]
write_json(packet / 'receipt.json', receipt)
print(json.dumps({'checks': len(checks), 'archiveBytes': (packet / 'artifacts.tar.gz').stat().st_size, 'files': len(receipt['files']), 'outerInputs': len(outer['files']), 'orchestrationSeconds': wall, 'stageTimes': stage_times}, indent=2))
