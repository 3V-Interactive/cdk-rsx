#!/usr/bin/env python3
"""Bind the independently reviewed original-Map candidate to canonical bytes.

This is a read-only source/artifact audit. It neither builds nor requalifies
forum performance. The complete RRT controls are qualified separately.
"""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import re
import subprocess

BASE = Path('/srv/shared/code/icrustmem')
ROUND = BASE / 'playground/forum-growth-20261023'
HERE = ROUND / 'rrt-ic'
APP = ROUND / 'app'
SCOPES = ['bench/forum-analytics', 'ver1/crates/cdk-rsx-collections-minima']
EXPECTED_COMMIT = 'bf45d776f9b3b8949b8db31f2d17c40b8f5fea49'


def read(path):
    return json.loads(Path(path).read_bytes())


def sha(path):
    path = Path(path)
    assert path.name != 'game_of_compute_and_memory.md'
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args):
    return subprocess.check_output(['git', '-C', str(APP), *args], text=True).strip()


def write(name, data):
    (HERE / name).write_text(json.dumps(data, indent=2) + '\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--manifest', type=Path, required=True)
    parser.add_argument('--native-log', type=Path, required=True)
    args = parser.parse_args()
    assert git('rev-parse', 'HEAD') == EXPECTED_COMMIT
    assert not git('diff', 'HEAD', '--', *SCOPES)
    assert not git('ls-files', '--others', '--exclude-standard', '--', *SCOPES)
    manifest = read(args.manifest)
    assert manifest['commit'] == EXPECTED_COMMIT
    assert manifest['sourceUnchangedDuringBuild'] is True
    assert manifest['canonicalBuild']['source_unchanged_during_build'] is True
    assert manifest['canonicalBuild']['cargo_fingerprint'] == 'content'
    for row in manifest['sources'] + manifest['outputs']:
        path = Path(row['path'])
        assert path.stat().st_size == row['bytes'], str(path)
        assert sha(path) == row['sha256'], str(path)
    assert len(manifest['sources']) == 504 and len(manifest['outputs']) == 14
    outputs = {Path(r['path']).name: r for r in manifest['outputs']}
    prepared = outputs['forum-analytics-bench.wasm']['sha256']
    assert prepared == manifest['wasmSha256']
    raw = outputs['forum-analytics-bench.raw.wasm']['sha256']
    assert raw == manifest['canonicalBuild']['raw_wasm_sha256']
    baseline_path = ROUND / 'harness/artifacts-baseline-final/forum-analytics-bench.manifest.json'
    baseline = read(baseline_path)
    baseline_outputs = {Path(r['path']).name: r for r in baseline['outputs']}
    wire = outputs['forum-analytics-bench.wire.json']['sha256']
    assert wire == baseline_outputs['forum-analytics-bench.wire.json']['sha256']
    assert outputs['forum-analytics-bench.wire.ts']['sha256'] == baseline_outputs['forum-analytics-bench.wire.ts']['sha256']

    changed_paths = git('diff', '--name-only', '07652039', 'HEAD', '--', *SCOPES).splitlines()
    # No tracked changes outside these two private application/Minima scopes.
    all_changed = git('diff', '--name-only', '07652039', 'HEAD', '--', 'bench', 'ver1', 'rrt', 'rrts').splitlines()
    assert changed_paths == all_changed
    changed = [{'path': p, 'sha256': sha(APP / p)} for p in changed_paths]
    changed_set = set(changed_paths)
    sdk_freeze = read(HERE / 'candidate-source-exclusion.json')
    frozen_sdk = {r['path']: r['sha256'] for r in sdk_freeze['frozenFiles']}
    assert len(frozen_sdk) == 5
    assert {p for p in changed_set if p.startswith(SCOPES[1] + '/')} == set(frozen_sdk)
    assert all(sha(APP / p) == digest for p, digest in frozen_sdk.items())
    baseline_review = read(HERE / 'baseline-feature-source-review.json')
    for row in baseline_review['reviewedSources']:
        if row['path'].startswith('bench/forum-analytics/src/moderation/'):
            assert sha(APP / row['path']) == row['sha256']
    assert not git('diff', '98c27738', 'HEAD', '--', 'bench/forum-analytics/src/moderation')
    engines = {}
    for engine in ['nyxus', 'hylix']:
        identity = read(HERE / (engine + '-identity.json'))
        closure = read(HERE / (engine + '-input-closure.json'))
        assert identity['minimaInSelectedDependencyClosure'] is False
        assert not any('minima' in r['package'] for r in identity['selectedDependencyGraphIncludesBuildAndDevSuperset'])
        assert not any('minima' in r['package'] for r in closure['selectedCanonicalToolClosure'])
        selected = identity['selectedLocalSourceRows']
        captured = [r for r in closure['allCapturedLocalInputsMatchingClean076']
                    if not r['path'].startswith(SCOPES[1] + '/')]
        for rows in [selected, captured]:
            assert not changed_set.intersection(r['path'] for r in rows)
            for row in rows:
                assert sha(APP / row['path']) == row['sha256'], row['path']
        artifact = read(HERE / ('artifacts-' + engine) / 'manifest.json')
        assert artifact['wasmSha256'] == identity['wasmSha256']
        wasm = next(r for r in artifact['outputs'] if r['sha256'] == artifact['wasmSha256'])
        assert sha(wasm['path']) == identity['wasmSha256']
        engines[engine] = {
            'artifact_sha256': identity['wasmSha256'],
            'selectedLocalSourceRowsMatching': len(selected),
            'broaderNonMinimaSourceBuildConfigRowsMatching': len(captured),
            'artifactRebuilt': False,
            'canisterAndCanonicalToolReachMinima': False,
        }
    stamp = datetime.now(timezone.utc).isoformat()
    exclusion = {
        'status': 'PASS_FROZEN_APP_SOURCE_OUTSIDE_BOTH_RRT_COMPILED_CLOSURES',
        'recordedUtc': stamp, 'sourceRoot': str(APP), 'sourceCommit': EXPECTED_COMMIT,
        'reviewerScript': {'path': str(Path(__file__).resolve()), 'sha256': sha(__file__)},
        'controlCommit': '07652039', 'engines': engines,
        'canonicalAppArtifact': {
            'path': str(args.manifest), 'manifestSha256': sha(args.manifest),
            'wasmSha256': prepared, 'sourceUnchangedDuringBuild': True,
            'verifiedSourceRows': len(manifest['sources']),
            'verifiedOutputRows': len(manifest['outputs']),
        },
        'changedFilesFromControl': changed,
        'selectedSDKFilesEqualFrozen49250116': True,
        'proof': 'Every reachable local canister/build/generator/config/interpretation input and broader non-Minima captured input equals the exact current controls; all changes are private forum files or unreachable Minima files. Existing exact artifact bytes remain the qualified artifacts, separately freshly run through complete Heavy16.',
        'scope': 'This qualifies source/artifact reuse for RRT/RRts. Forum performance/lifecycle selection remains separately qualified by the harness.',
    }
    write('selected-source-exclusion.json', exclusion)

    native = args.native_log.read_text()
    assert re.search(r'test result: ok\. 71 passed; 0 failed;', native)
    template = read(HERE / 'variant-app66-feature-source-review.json')
    template.update({
        'status': 'PASS_SELECTED_SOURCE_PRIVACY_AND_RRT_CLOSURE_REVIEW_RUNTIME_FINAL_PENDING',
        'recordedUtc': stamp, 'sourceCommit': EXPECTED_COMMIT,
        'nativeEvidence': {
            'path': str(args.native_log), 'sha256': sha(args.native_log),
            'testsPassed': 71, 'failed': 0, 'nativeSourceRoot': str(APP),
            'nativeSourceCommit': EXPECTED_COMMIT,
            'sourceBinding': 'Harness declared the frozen source for its native run; the independent canonical source/output verification binds the unchanged snapshot below.',
        },
        'selectedArtifact': {
            'path': str(args.manifest), 'manifestSha256': sha(args.manifest),
            'wasmSha256': prepared, 'rawWasmSha256': raw,
            'publicWireSha256': wire, 'sourceUnchangedDuringBuild': True,
            'verifiedSourceRows': len(manifest['sources']),
            'verifiedOutputRows': len(manifest['outputs']),
            'publicWireIdenticalToFullFeatureBaseline': True,
        },
        'rrtProof': {
            'path': str(HERE / 'selected-source-exclusion.json'),
            'sha256': sha(HERE / 'selected-source-exclusion.json'),
            'sourceCommit': EXPECTED_COMMIT, 'exactCurrentArtifactsUnchanged': True,
            'freshActualHeavy16BothEngines': 'PASS, zero differences from each prior exact control',
        },
    })
    for row in template['reviewedSources']:
        path = APP / row['path']
        row.update(sha256=sha(path), bytes=path.stat().st_size)
    template['additionalSelectedReview'] = template['additionalSelectedReview'][:3] + [
        'The entire moderation owner is byte-identical to the original full-feature baseline98c, including its80B Report and exact Map<u64,Report> log. All positive-ID, permanent100000 cap, exact identity/replay, pending queue and immutable admission/decision behavior remains authoritative.',
        'Both1024-row chunks and private64B packing are removed after actual instruction/page-fee regressions. Their source safety passes and rejected performance receipts remain separate provenance; neither variant qualifies the selected original-Map artifact.',
        'Reviewing currentbf45 versus the full-feature baseline98c confirms only grouped engagement caller/tests and the five frozen Minima files differ in product source; no unsafe, codec, migration, old-format adapter or allocation-policy change is introduced.',
    ]
    template.pop('rejectedVariant', None)
    template['rejectedVariants'] = [
        {
            'sourceCommit': '66bb7dbe4641cca56e8a674c7134b2b63fcea687',
            'sourceReview': str(HERE / 'variant-app66-feature-source-review.json'),
            'sourceReviewSha256': sha(HERE / 'variant-app66-feature-source-review.json'),
            'performanceReceipt': str(ROUND / 'harness/chunk-rejection.json'),
            'performanceReceiptSha256': sha(ROUND / 'harness/chunk-rejection.json'),
            'status': 'REJECTED_FOR_ACTUAL_PERFORMANCE',
        },
        {
            'sourceCommit': '12f373db42b21d53473090b8715b8e476c5b9554',
            'sourceReview': str(HERE / 'variant-app12f-feature-source-review.json'),
            'sourceReviewSha256': sha(HERE / 'variant-app12f-feature-source-review.json'),
            'performanceReceipts': [
                {'path': str(HERE / name), 'sha256': sha(HERE / name)}
                for name in ['small-app12f-rejected-independent-cost-review.json',
                             'large-app12f-rejected-independent-cost-review.json']
            ],
            'status': 'REJECTED_FOR_ACTUAL_PERFORMANCE',
        },
    ]
    write('selected-feature-source-review.json', template)
    assert git('rev-parse', 'HEAD') == EXPECTED_COMMIT
    print('PASS selected original-Map source/privacy and both unchanged RRT closures:', EXPECTED_COMMIT)
    print('canonical prepared', prepared, 'source rows', len(manifest['sources']), 'outputs', len(manifest['outputs']))
    print('Actual selected forum runtime/table/publication review remains pending.')


if __name__ == '__main__':
    main()
