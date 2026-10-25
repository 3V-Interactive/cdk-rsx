#!/usr/bin/env python3
"""Reference qualified controls by hash without copying their raw evidence."""
import hashlib
import json
from pathlib import Path

ROOT = Path('/srv/shared/code/icrustmem')
HERE = Path(__file__).resolve().parent
STUDY = ROOT / 'research/experiments/2026-10-22-minima-writes'
sha = lambda data: hashlib.sha256(data).hexdigest()


def pin(path):
    path = Path(path)
    assert path.name != 'game_of_compute_and_memory.md'
    data = path.read_bytes()
    return {'path': str(path.relative_to(ROOT)), 'bytes': len(data), 'sha256': sha(data)}


def main():
    plan = json.loads((HERE.parent / 'main-v3-existing-tools/comparison-plan.json').read_bytes())
    artifacts = {}
    lanes = {}
    for lane, expected in plan['baselineResults'].items():
        path = Path(expected['path'])
        value = pin(path)
        assert value['sha256'] == expected['sha256']
        result = json.loads(path.read_bytes())
        assert result['status'] == 'PASS'
        if lane == 'papers':
            receipts = [result[key] for key in ['primaryArtifact', 'diagnosticArtifact', 'rejectedArtifact']]
        elif lane in {'operations', 'batches'}:
            receipts = [result['artifact']]
        else:
            receipts = list(result['artifacts'].values())
        names = []
        for receipt in receipts:
            manifest = Path(receipt['manifestPath'])
            manifest_pin = pin(manifest)
            assert manifest_pin['sha256'] == receipt['manifestSha256']
            saved = json.loads(manifest.read_bytes())
            assert saved['commit'] == plan['baselineCommit']
            key = str(manifest.relative_to(ROOT))
            artifacts[key] = {'manifest': manifest_pin, 'commit': saved['commit'],
                              'installedWasm': {'path': receipt['wasmPath'], 'sha256': receipt['wasmSha256']},
                              'publicWire': {'path': receipt['interfacePath'], 'sha256': receipt['interfaceSha256']}}
            names.append(key)
        lanes[lane] = {'rows': len(result['rows']), 'result': value, 'artifactReferences': names}
    packet = pin(ROOT / 'research/experiments/2026-10-22-minima-round-four/evidence/minima-round4-2026-10-22.tar.xz')
    assert (packet['bytes'], packet['sha256']) == (9323788, '276f50356266c4d43b59bdf12ad638350905ef8c86b5e460ce21f8f97e22df2c')
    source = json.dumps(plan['sourceInputs']['before'], sort_keys=True, separators=(',', ':')).encode()
    output = {'format': 'minima-write-round-reused-controls-v1', 'status': 'PASS_HASHED_REFERENCES',
              'qualifiedSourceCommit': plan['baselineCommit'],
              'oldRoundFourPacket': packet,
              'oldRoundFourVerification': pin(ROOT / 'research/experiments/2026-10-22-minima-round-four/evidence/verification.json'),
              'existing426': {'lanes': lanes, 'rows': sum(row['rows'] for row in lanes.values()),
                              'projectSourceInputCount': len(plan['sourceInputs']['before']),
                              'projectSourceMapCanonicalSha256': sha(source), 'artifacts': artifacts},
              'runtimeReuseProof': pin(HERE.parent / 'final-main-v3-runtime-protection.json'),
              'comparisonTool': pin(ROOT / 'playground/minima-r4-20261022/tools/compare-round.py'),
              'matchedHelper': pin(ROOT / 'research/experiments/2026-10-22-minima-all-collections/tooling/compare-matched.py'),
              'scope': 'Old426 controls and unchanged qualified RRT artifacts are referenced, not repackaged or rerun. New comparison output contains before metrics/pins, but no duplicate old raw trace corpus.'}
    assert output['existing426']['rows'] == 426
    path = STUDY / 'reused-controls.json'
    path.write_text(json.dumps(output, indent=2) + '\n')
    print(json.dumps({'status': output['status'], 'old426': 426, 'oldArtifacts': len(artifacts), 'output': str(path)}))


if __name__ == '__main__':
    main()
