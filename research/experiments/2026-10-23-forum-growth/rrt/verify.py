"""Verify portable file hashes and reconcile every recorded execution cost.

Uses only Python's standard library. This checks the portable cost evidence;
binary, source-capsule, business-work and certificate re-audits need the larger
original artifacts described in README.md.
"""
import gzip
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
FIELDS = ('executions', 'instructions', 'pageAccessInstructions', 'access64', 'dirty64', 'errors')


def sha(data):
    return hashlib.sha256(data).hexdigest()


def read(name):
    return json.loads((ROOT / name).read_text())


def blank():
    return dict.fromkeys(FIELDS, 0)


def add(target, values):
    for field in FIELDS:
        target[field] += values[field]


def ranges_count(ranges, limit):
    previous = -1
    count = 0
    for start, end in ranges:
        start, end = int(start), int(end)
        assert 0 <= start < end <= limit and start >= previous
        count += end - start
        previous = end
    return count


def verify(name):
    audit = read(name + '-heavy16-audit.json')
    manifest = json.loads(gzip.decompress((ROOT / (name + '-canonical-manifest.json.gz')).read_bytes()))
    assert audit['status'] == 'PASS' and manifest['sourceUnchangedDuringBuild'] is True
    assert manifest['format'] == 'rrt-typed-root-artifacts-v1' and manifest['features'] == []
    assert manifest['wasmSha256'] == audit['artifact_sha256']
    totals = {phase: {bucket: blank() for bucket in ('replicated', 'discarded')}
              for phase in ('primary', 'complete')}
    functions, seen = {}, set()
    current, counts, rows = None, None, 0

    def end_shard():
        if current is not None:
            assert rows == current['rows']
            for bucket in ('replicated', 'discarded'):
                assert counts[bucket] == current[bucket]

    with gzip.open(ROOT / (name + '-execution-costs.jsonl.gz'), 'rt') as stream:
        header = json.loads(next(stream))
        assert header['format'] == 'rrt-execution-cost-ledger-v1'
        assert header['artifact_sha256'] == manifest['wasmSha256']
        assert header['server'] == manifest['server']
        assert header['audit_sha256'] == sha((ROOT / (name + '-heavy16-audit.json')).read_bytes())
        for line in stream:
            record = json.loads(line)
            if record['kind'] == 'shard':
                end_shard()
                current, rows = record, 0
                counts = {bucket: blank() for bucket in ('replicated', 'discarded')}
                continue
            assert record['kind'] == 'execution' and current is not None
            row = record['row']
            sequence = int(row['sequence_number'])
            assert sequence not in seen
            seen.add(sequence)
            assert row['module_hash'] == manifest['wasmSha256']
            assert row['module_hash_kind'] == 'installed_uncompressed_sha256'
            assert row.get('detail_truncated') is not True
            assert row.get('attempt', {}).get('instructions_available') is not False
            assert row.get('attempt', {}).get('memory_details_available') is not False
            limit = int(row['wasm_memory_size'])
            access = ranges_count(row['accessed_pages'], limit)
            dirty = ranges_count(row['dirty_pages'], limit)
            for start, end in row['dirty_pages']:
                assert any(int(a) <= int(start) and int(end) <= int(b) for a, b in row['accessed_pages'])
            instructions, fees = int(row['instructions']), int(row['page_access_instructions'])
            assert fees == 80_000 * (access + dirty) and fees <= instructions
            api = row['api_type'].lower()
            replicated = 'query' not in api and 'inspect' not in api and not api.startswith('composite ')
            if replicated:
                assert row['dirty_pages_tracked'] is True
            else:
                assert row['dirty_pages_tracked'] in (None, False)
            bucket = 'replicated' if replicated else 'discarded'
            values = dict(zip(FIELDS, (1, instructions, fees, access, dirty, int(row['outcome'] == 'error'))))
            add(counts[bucket], values)
            add(totals['complete'][bucket], values)
            if current['primary']:
                add(totals['primary'][bucket], values)
            if replicated:
                add(functions.setdefault(row['function'], blank()), values)
            rows += 1
    end_shard()
    assert len(seen) == audit['checked_trace_rows']
    assert totals['primary'] == audit['primary']
    assert totals['complete'] == audit['complete']
    assert functions == audit['functions']
    tail = {field: totals['complete']['replicated'][field] - totals['primary']['replicated'][field]
            for field in FIELDS}
    assert tail == audit['tail']
    print(name, len(seen), 'rows;', totals['complete']['replicated']['instructions'], 'replicated instructions; PASS')
    return manifest


def main():
    for line in (ROOT / 'SHA256SUMS').read_text().splitlines():
        expected, name = line.split('  ', 1)
        assert '/' not in name and name != 'SHA256SUMS'
        assert sha((ROOT / name).read_bytes()) == expected, name
    comparison = read('comparison.json')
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



if __name__ == '__main__':
    main()
