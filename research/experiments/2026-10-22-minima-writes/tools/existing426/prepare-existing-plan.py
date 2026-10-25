#!/usr/bin/env python3
"""Pin source and protocol expectations before saved candidate results exist."""
import hashlib
import importlib.util
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('existing', HERE / 'compare-existing.py')
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
MAIN = c.MAIN
BASE = '53f7b15fbd617505874a3da03934a8a99f634f1c'
CANDIDATE = '2512e70ea26cf466d612e3302151fc38eafeec0d'
CROOT = MAIN
BEFORE = MAIN / 'playground/minima-r4-20261022/results/main'
AFTER = MAIN / 'playground/minima-writes-20261022/results/final-main-v3'
sha = lambda data: hashlib.sha256(data).hexdigest()


def read(path):
    assert Path(path).name != 'game_of_compute_and_memory.md'
    return Path(path).read_bytes()


def command(args):
    return subprocess.check_output(args, cwd=CROOT)


def main():
    assert command(['git', 'rev-parse', 'HEAD']).decode().strip() == CANDIDATE
    # Untracked research output is outside the frozen compiler/host closure.
    # No untracked user file is opened or hashed here.
    assert command(['git', 'diff', '--name-only']).decode() == ''
    assert command(['git', 'diff', '--cached', '--name-only']).decode() == ''
    results = {}
    sources = {}
    hosts = {}
    baseline_pins = {}
    for lane, (filename, _, _, _) in c.LANES.items():
        path = BEFORE / (lane + '-run') / filename
        data = read(path)
        result = json.loads(data)
        results[lane] = result
        baseline_pins[lane] = {'path': str(path), 'bytes': len(data), 'sha256': sha(data)}
        host_before = c.records(result['provenance'], str(MAIN))
        host_after = {path: sha(read(MAIN / path)) for path in host_before}
        hosts[lane] = {'before': host_before, 'after': host_after}
        if lane == 'papers':
            receipts = [result[name] for name in ['primaryArtifact', 'diagnosticArtifact', 'rejectedArtifact']]
        elif lane in {'operations', 'batches'}:
            receipts = [result['artifact']]
        else:
            receipts = list(result['artifacts'].values())
        for receipt in receipts:
            manifest_data = read(receipt['manifestPath'])
            assert sha(manifest_data) == receipt['manifestSha256']
            manifest = json.loads(manifest_data)
            assert manifest['commit'] == BASE
            assert str(Path(manifest['canonicalBuild']['manifest_path']).parent.parent.parent) == str(MAIN)
            for path, digest in c.previous.source_map(manifest, str(MAIN)).items():
                assert path not in sources or sources[path] == digest
                sources[path] = digest
    after_sources = {path: sha(read(CROOT / path)) for path in sources}
    for path, digest in after_sources.items():
        assert sha(command(['git', 'show', CANDIDATE + ':' + path])) == digest, path
    changes = c.m.source_changes(sources, after_sources)
    wrapper = 'bench/minima-papers/src/lab/mod.rs'
    host_path = 'bench/minima-papers/run.mjs'
    for row in changes:
        assert row['path'].startswith(('ver1/crates/cdk-rsx-engine-minima/',
                                       'ver1/crates/cdk-rsx-collections-minima/')) or row['path'] in {wrapper, host_path}, row
    fixture_inputs = {side: {path: digest for path, digest in value.items()
                            if path.startswith(('bench/minima/', 'bench/minima-papers/'))
                            and path.endswith(('.rs', '.toml', '.lock'))}
                      for side, value in [('before', sources), ('after', after_sources)]}
    compiled_fixture_changes = c.m.source_changes(fixture_inputs['before'], fixture_inputs['after'])
    assert [row['path'] for row in compiled_fixture_changes] == [wrapper]
    old_host = command(['git', 'show', BASE + ':' + host_path])
    new_host = read(MAIN / host_path)
    expected = old_host.replace(b'export async function loadArtifact(path,label) {',
                               b'export async function loadArtifact(path,label,validateInterface=checkInterface) {', 1)
    expected = expected.replace(b'  checkInterface(iface);\n', b'  validateInterface(iface);\n', 1)
    assert new_host == expected and new_host != old_host
    assert sha(old_host) == hosts['papers']['before'][host_path]
    expected_host_change = {'path': host_path, 'beforeSha256': sha(old_host), 'afterSha256': sha(new_host)}
    library_pins = {'ver1/crates/cdk-rsx-collections-minima/src/counting_bloom.rs',
                    'ver1/crates/cdk-rsx-collections-minima/src/cuckoo_filter.rs'}
    expected_library_pins = [row for row in changes if row['path'] in library_pins]
    assert {row['path'] for row in expected_library_pins} == library_pins
    for lane, sides in hosts.items():
        expected = ([expected_host_change] if lane == 'papers' else
                    expected_library_pins if lane == 'sketches' else [])
        assert c.m.source_changes(sides['before'], sides['after']) == expected, lane
    fixture_patch = command(['git', 'diff', BASE, CANDIDATE, '--', wrapper])
    host_patch = command(['git', 'diff', BASE, CANDIDATE, '--', host_path])
    library_patch = command(['git', 'diff', BASE, CANDIDATE, '--',
                             'ver1/crates/cdk-rsx-engine-minima', 'ver1/crates/cdk-rsx-collections-minima'])
    for name, data in [('fixture-changes.patch', fixture_patch), ('host-validator.patch', host_patch),
                       ('library-changes.patch', library_patch)]:
        (HERE / name).write_bytes(data)
    plan = {
        'format': 'minima-write-round-existing426-plan-v1',
        'roots': {'before': {'resultRoot': str(BEFORE), 'manifestRoot': str(MAIN), 'hostRoot': str(MAIN), 'commit': BASE},
                  'after': {'resultRoot': str(AFTER), 'manifestRoot': str(CROOT), 'hostRoot': str(MAIN), 'commit': CANDIDATE}},
        'baselineCommit': BASE, 'candidateCommit': CANDIDATE,
        'helperSha256': sha(read(c.HELPER)), 'previousToolSha256': sha(read(c.PREVIOUS_TOOL)),
        'picSha256': '2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f',
        'baselineResults': baseline_pins, 'sourceChanges': changes, 'fixtureInputs': fixture_inputs,
        'sourceInputs': {'before': sources, 'after': after_sources},
        'fixtureChanges': [wrapper], 'fixtureDiff': {'file': 'fixture-changes.patch', 'sha256': sha(fixture_patch)},
        'hostInputs': hosts, 'equivalentWorkRows': {},
        'hostProvenanceLibraryPinsProof': {
            'status': 'PASS_EXACT_LIBRARY_SOURCE_PINS_ONLY', 'changes': expected_library_pins,
            'hostSource': 'bench/minima/sketches.mjs',
            'hostSourceSha256': hosts['sketches']['before']['bench/minima/sketches.mjs'],
            'meaning': 'Unchanged sketches sourceReceipt lists these Rust library files only to read/hash them. Their exact changes are already pinned in the actual guest source closure. No executable host, oracle, preparation or request change.'},
        'hostProtocolChangeProof': {'status': 'PASS_EXACT_DEFAULT_PRESERVING_SUBSTITUTION',
                                   'changes': [expected_host_change],
                                   'patch': {'path': str(HERE / 'host-validator.patch'), 'sha256': sha(host_patch)},
                                   'meaning': 'Optional third validator defaults to previous checkInterface; every existing paper call still uses two arguments. No requests, ordering, assertions or measurement boundaries changed.'},
        'libraryPatchPin': {'path': str(HERE / 'library-changes.patch'), 'sha256': sha(library_patch)},
        'scope': 'Frozen source hashes constrain actual artifacts. Explicit hostRoot=MAIN is independent of selected guest manifestRoot=MAIN. No builds/IC calls, no mutation of frozen round-four packets.'}
    (HERE / 'comparison-plan.json').write_text(json.dumps(plan, indent=2) + '\n')
    proof = {'status': 'PASS_PREPARED_WAITING_ACTUAL_RESULTS', 'candidateCommit': CANDIDATE,
             'sourceChanges': changes, 'compiledFixtureChanges': compiled_fixture_changes,
             'hostProtocolChangeProof': plan['hostProtocolChangeProof'],
             'hostProvenanceLibraryPinsProof': plan['hostProvenanceLibraryPinsProof'],
             'sourceHashCounts': {'before': len(sources), 'after': len(after_sources)},
             'baselineResults': baseline_pins, 'roots': plan['roots'],
             'helperSha256': plan['helperSha256'], 'previousToolSha256': plan['previousToolSha256'],
             'planSha256': sha(read(HERE / 'comparison-plan.json')),
             'sourceReview': 'No application/public DTO/Cargo/shared SDK implementation change appears in this source hash closure. The only compiled fixture delta is the13-line paper Storage allocation/growth forwarding; the only executable host delta is the2-line default validator substitution. Two unchanged sketch-host provenance entries pin changed library Rust bytes without executing them. Library algorithm changes retain their separate owner reviews; actual API/interface hashes are checked when results arrive.'}
    (HERE.parent / 'main-v3-existing-comparison-peer-proof.json').write_text(json.dumps(proof, indent=2) + '\n')
    print(json.dumps({'status': proof['status'], 'sourceChanges': len(changes), 'compiledFixtureChanges': len(compiled_fixture_changes),
                      'expectedRows': 426, 'plan': str(HERE / 'comparison-plan.json')}))


if __name__ == '__main__':
    main()
