#!/usr/bin/env python3
"""Publish compact actual-control ledgers; executable/source capsules stay put."""
import gzip
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil

BASE = Path('/srv/shared/code/icrustmem')
HERE = BASE / 'playground/forum-growth-20261023/rrt-ic'
DEST = HERE / 'publication'
PRIORS = {
    'nyxus': BASE / 'playground/rrt-engine-20261022/experiment/minima-payloads/heavy-main',
    'hylix': BASE / 'playground/sdk-entry-20261022/results/bulk-recovery/main-gate/hylix-heavy',
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + '\n')


def compressed(source, target):
    target.write_bytes(gzip.compress(source.read_bytes(), compresslevel=9, mtime=0))


DEST.mkdir(exist_ok=True)
exporter_path = BASE / 'playground/rrt-engine-20261022/exact-guards/export-evidence.py'
spec = importlib.util.spec_from_file_location('qualified_ledger_exporter', exporter_path)
exporter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(exporter)
exporter.DEST = DEST
comparison = {
    'status': 'PASS_CURRENT_ACTUAL_HEAVY16_BOTH_ENGINES_NO_REGRESSION',
    'scope': 'Fresh complete actual Heavy16 of each unchanged exact current artifact; no invented second binary or rebuilt-artifact claim.',
    'currentSourceCommit': '07652039',
    'engines': {},
    'ledgerExporter': {'path': str(exporter_path), 'sha256': sha(exporter_path.read_bytes())},
    'limitations': [
        'Each fresh result is one deterministic complete run, not a statistical latency study.',
        'Capacity means grown Wasm/stable bytes, not live allocations or host RSS.',
        'Observer query instructions are measured separately and excluded from replicated totals.',
        'Aborted DTS attempts and scheduler-only accounting are absent from this trace generation.',
        'Compact ledgers omit runtime dictionaries and original shard non-execution fields. Original executables, complete traces and source capsules remain at pinned local paths.',
        'The current SDK candidate inherits this control only if every selected canister/tool/build/config/generator/interpretation input remains unchanged. A changed compiled closure requires a separate selected artifact run.',
    ],
}
for engine, prior in PRIORS.items():
    run = HERE / (engine + '-heavy-current')
    artifact = HERE / ('artifacts-' + engine)
    current_audit, prior_audit = load(run / 'heavy16-audit.json'), load(prior / 'heavy16-audit.json')
    assert current_audit['status'] == prior_audit['status'] == 'PASS'
    receipt = load(run / 'process-receipt.json')
    assert receipt['returncode'] == 0 and receipt['source_unchanged'] and receipt['changed_inputs'] == []
    compared = [
        'artifact_sha256', 'exact_work', 'checked_trace_rows', 'primary', 'complete', 'tail',
        'functions', 'primary_rounds', 'tail_rounds', 'complete_rounds', 'complete_millis',
        'complete_cycles', 'physical_calls', 'workflow_latency_millis', 'memory_after_drain',
    ]
    differences = {key: {'before': prior_audit[key], 'after': current_audit[key]}
                   for key in compared if current_audit[key] != prior_audit[key]}
    assert not differences, (engine, differences)
    current_result = next(run.glob('heavy-*.json'))
    prior_result = next(prior.glob('heavy-*.json'))
    old, new = load(prior_result)['runs'][0], load(current_result)['runs'][0]
    work_fields = ['perCanister', 'certifiedThrough', 'rootLatencyMillis', 'queueDelayMillis', 'latencyMillis',
                   'requestItems', 'resultItems', 'scheduleItems', 'eventItems', 'offeredFrames',
                   'wireFramesOffered', 'reofferedFrames', 'physicalCalls', 'schedulerTurns',
                   'instructionYields', 'deferredAdmission', 'roundsSeries']
    unequal_work = [key for key in work_fields if old[key] != new[key]]
    assert not unequal_work, (engine, unequal_work)
    work_bytes = json.dumps({key: new[key] for key in work_fields}, sort_keys=True, separators=(',', ':')).encode()
    original_manifest = Path(load(artifact / 'manifest.json')['rehost']['originalManifest']['path'])
    for source, name in [
        (run / 'heavy16-audit.json', engine + '-heavy16-audit.json'),
        (prior / 'heavy16-audit.json', engine + '-prior-heavy16-audit.json'),
        (run / 'process-receipt.json', engine + '-process-receipt.json'),
        (HERE / (engine + '-identity.json'), engine + '-identity.json'),
        (HERE / (engine + '-input-closure.json'), engine + '-input-closure.json'),
    ]:
        shutil.copyfile(source, DEST / name)
    compressed(artifact / 'manifest.json', DEST / (engine + '-canonical-manifest.json.gz'))
    compressed(original_manifest, DEST / (engine + '-original-canonical-manifest.json.gz'))
    compressed(current_result, DEST / (engine + '-heavy-result.json.gz'))
    compressed(run / 'launch.json', DEST / (engine + '-launch.json.gz'))
    exporter.ledger(engine, run, artifact)
    comparison['engines'][engine] = {
        'status': 'PASS_EXACT_MATCH_PRIOR_CONTROL',
        'artifact_sha256': current_audit['artifact_sha256'],
        'priorRun': str(prior), 'currentRun': str(run),
        'priorAuditSha256': sha((prior / 'heavy16-audit.json').read_bytes()),
        'currentAuditSha256': sha((run / 'heavy16-audit.json').read_bytes()),
        'comparedAuditFields': compared, 'differences': differences,
        'exactReplyAndWorkFields': work_fields, 'exactReplyAndWorkSha256': sha(work_bytes),
        'exact_work': current_audit['exact_work'],
        'instructions': current_audit['complete']['replicated']['instructions'],
        'instructions_delta': 0, 'instructions_delta_percent': 0,
        'complete_rounds': current_audit['complete_rounds'],
        'complete_millis': current_audit['complete_millis'],
        'physical_calls': current_audit['physical_calls'],
        'workflow_latency_millis': current_audit['workflow_latency_millis'],
        'memory_after_drain': current_audit['memory_after_drain'],
        'complete': current_audit['complete'],
    }
for name in ['prepare-controls.py', 'run-heavy-rehost.py', 'audit-heavy-rehost.mjs',
             'audit-heavy-historical-rehost.mjs', 'verify-input-closure.py',
             'candidate-source-exclusion.json', 'selected-source-exclusion.json',
             'selected-feature-source-review.json', 'bind-selected-source.py',
             'variant-app66-feature-source-review.json', 'variant-app66-source-exclusion.json',
             'variant-app12f-feature-source-review.json', 'variant-app12f-source-exclusion.json',
             'export-controls.py',
             'ic-source-review.json', 'pocket-ic-explain.json']:
    shutil.copyfile(HERE / name, DEST / name)
shutil.copyfile(HERE / 'hylix-heavy-current/strict-audit-v1-failure.json', DEST / 'hylix-strict-audit-v1-failure.json')
shutil.copyfile(HERE / 'hylix-heavy-current/post-run-reaudit-receipt.json', DEST / 'hylix-post-run-reaudit-receipt.json')
shutil.copyfile(BASE / 'playground/rrt-engine-20261022/hylix-rounds/baseline-artifact-rehost.json', DEST / 'hylix-historical-source-rehost.json')
compressed(BASE / 'playground/sdk-entry-20261022/results/bulk-recovery/main-gate/artifacts/hylix/manifest.json', DEST / 'hylix-initial-canonical-manifest.json.gz')
write(HERE / 'comparison.json', comparison)
write(DEST / 'comparison.json', comparison)

verifier = (BASE / 'research/experiments/2026-10-22-rrt-exact-drivers/evidence/verify-evidence.py').read_text()
verifier = verifier.replace("            replicated = (row['dirty_pages_tracked'] and 'query' not in api\n                          and 'inspect' not in api and not api.startswith('composite '))", "            replicated = 'query' not in api and 'inspect' not in api and not api.startswith('composite ')\n            if replicated:\n                assert row['dirty_pages_tracked'] is True\n            else:\n                assert row['dirty_pages_tracked'] in (None, False)")
begin = verifier.index("    control = verify('control')")
end = verifier.index("\n\n\nif __name__", begin)
verifier = verifier[:begin] + '''    comparison = read('comparison.json')
    assert comparison['status'] == 'PASS_CURRENT_ACTUAL_HEAVY16_BOTH_ENGINES_NO_REGRESSION'
    for engine in ['nyxus', 'hylix']:
        manifest = verify(engine)
        original_bytes = gzip.decompress((ROOT / (engine + '-original-canonical-manifest.json.gz')).read_bytes())
        assert sha(original_bytes) == manifest['rehost']['originalManifest']['sha256']
        original = json.loads(original_bytes)
        rehost = dict(manifest)
        rehost.pop('rehost')
        sources, old_sources = rehost.pop('sources'), original.pop('sources')
        assert rehost == original
        assert len(sources) == len(old_sources)
        for row, old in zip(sources, old_sources):
            assert {k:v for k,v in row.items() if k != 'path'} == {k:v for k,v in old.items() if k != 'path'}
        if engine == 'hylix':
            historical = read('hylix-historical-source-rehost.json')
            assert sha(original_bytes) == historical['rehosted_manifest_sha256']
            initial_bytes = gzip.decompress((ROOT / 'hylix-initial-canonical-manifest.json.gz').read_bytes())
            assert sha(initial_bytes) == historical['original_manifest_sha256']
            initial = json.loads(initial_bytes)
            initial_sources = initial.pop('sources')
            assert initial == original
            differences = [(a,b) for a,b in zip(old_sources,initial_sources) if a != b]
            assert len(differences) == historical['relocated_records'] == 1
            a,b = differences[0]
            assert a['path'] == historical['frozen_path'] and b['path'] == historical['original_path']
            assert a['sha256'] == b['sha256'] == historical['frozen_sha256']
            assert a['bytes'] == b['bytes']
            failure = read('hylix-strict-audit-v1-failure.json')
            assert failure['differenceCount'] == 1 and failure['processReceipt']['source_unchanged'] is True
        current, prior = read(engine + '-heavy16-audit.json'), read(engine + '-prior-heavy16-audit.json')
        checked = comparison['engines'][engine]
        for field in checked['comparedAuditFields']:
            assert current[field] == prior[field]
        assert checked['differences'] == {}
        assert checked['instructions'] == current['complete']['replicated']['instructions']
        assert checked['instructions_delta'] == checked['instructions_delta_percent'] == 0
        assert checked['currentAuditSha256'] == sha((ROOT / (engine + '-heavy16-audit.json')).read_bytes())
        assert checked['priorAuditSha256'] == sha((ROOT / (engine + '-prior-heavy16-audit.json')).read_bytes())
        closure = read(engine + '-input-closure.json')
        assert closure['status'] == 'PASS_COMPLETE_CAPTURED_INPUT_AND_SELECTED_BUILD_CLOSURES'
        assert len(closure['explicitUnrelatedOriginalMinimaSnapshots']) == 6
        assert not any('minima' in row['package'] for row in closure['selectedCanonicalToolClosure'])
        identity = read(engine + '-identity.json')
        assert identity['minimaInSelectedDependencyClosure'] is False
        assert not any('minima' in row['package'] for row in identity['selectedDependencyGraphIncludesBuildAndDevSuperset'])
        result_bytes = gzip.decompress((ROOT / (engine + '-heavy-result.json.gz')).read_bytes())
        assert sha(result_bytes) == current['result_sha256']
        result = json.loads(result_bytes)['runs'][0]
        launch = json.loads(gzip.decompress((ROOT / (engine + '-launch.json.gz')).read_bytes()))
        assert launch['manifest_sha256'] == sha(gzip.decompress((ROOT / (engine + '-canonical-manifest.json.gz')).read_bytes()))
        assert launch['wasm_sha256'] == manifest['wasmSha256']
        work = json.dumps({key:result[key] for key in checked['exactReplyAndWorkFields']}, sort_keys=True, separators=(',', ':')).encode()
        assert sha(work) == checked['exactReplyAndWorkSha256']
    selected = read('selected-source-exclusion.json')
    assert selected['status'] == 'PASS_FROZEN_APP_SOURCE_OUTSIDE_BOTH_RRT_COMPILED_CLOSURES'
    changed = {row['path']:row['sha256'] for row in selected['changedFilesFromControl']}
    assert all(path.startswith(('bench/forum-analytics/', 'ver1/crates/cdk-rsx-collections-minima/')) for path in changed)
    for row in read('candidate-source-exclusion.json')['frozenFiles']:
        assert changed[row['path']] == row['sha256']
    for engine in ['nyxus', 'hylix']:
        identity = read(engine + '-identity.json')
        assert selected['engines'][engine]['artifact_sha256'] == identity['wasmSha256']
        assert selected['engines'][engine]['selectedLocalSourceRowsMatching'] == len(identity['selectedLocalSourceRows'])
    source_review = read('selected-feature-source-review.json')
    assert selected['reviewerScript']['sha256'] == sha((ROOT / 'bind-selected-source.py').read_bytes())
    assert selected['sourceCommit'] == source_review['sourceCommit']
    assert source_review['rrtProof']['sha256'] == sha((ROOT / 'selected-source-exclusion.json').read_bytes())
    for field in ['path', 'manifestSha256', 'wasmSha256', 'sourceUnchangedDuringBuild', 'verifiedSourceRows', 'verifiedOutputRows']:
        assert selected['canonicalAppArtifact'][field] == source_review['selectedArtifact'][field]
    print('Both actual Heavy16 control ledgers, all source-locator identities and exact prior comparisons pass.')
''' + verifier[end:]
(DEST / 'verify.py').write_text(verifier)
report = (HERE / 'RRT-CONTROLS.md').read_text()
report = report.replace('hylix-heavy-current/strict-audit-v1-failure.json', 'hylix-strict-audit-v1-failure.json')
report = report.replace('hylix-heavy-current/post-run-reaudit-receipt.json', 'hylix-post-run-reaudit-receipt.json')
report = report.replace('publication/comparison.json', 'comparison.json').replace('python3 publication/verify.py', 'python3 verify.py')
(DEST / 'RRT-CONTROLS.md').write_text(report)
with (DEST / 'SHA256SUMS').open('w') as stream:
    for path in sorted(DEST.iterdir()):
        if path.is_file() and path.name != 'SHA256SUMS':
            stream.write(sha(path.read_bytes()) + '  ' + path.name + '\n')
print('Compact controls packet:', DEST)
