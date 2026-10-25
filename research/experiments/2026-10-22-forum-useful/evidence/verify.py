#!/usr/bin/env python3
"""Verify the useful-forum portable packet without the original workspace."""
import base64
from collections import Counter
from fractions import Fraction
import gzip
import hashlib
import json
from pathlib import Path
import tarfile

HERE = Path(__file__).resolve().parent
ROOT_PREFIX = '/srv/shared/code/icrustmem/'


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def compact(value):
    return json.dumps(value, separators=(',', ':'), ensure_ascii=True).encode()


def main():
    index = json.loads((HERE / 'INDEX.json').read_text())
    archive = HERE / index['archive']['path']
    assert archive.stat().st_size == index['archive']['bytes']
    assert sha(archive.read_bytes()) == index['archive']['sha256']
    blobs = {}
    with tarfile.open(archive, 'r:gz') as stream:
        for member in stream:
            assert member.isfile() and member.name in index['objects'] and member.name not in blobs
            raw = stream.extractfile(member).read()
            assert len(raw) == index['objects'][member.name] and sha(raw) == member.name
            blobs[member.name] = raw
    assert blobs.keys() == index['objects'].keys()

    def key(path):
        return str(path).removeprefix(ROOT_PREFIX)

    reconstructed = {}

    def read(path):
        entry = index['files'][key(path)]
        if entry['sha256'] in reconstructed:
            return reconstructed[entry['sha256']]
        storage = entry['storage']
        if storage == 'literal':
            raw = blobs[entry['object']]
        else:
            assert storage == 'trace'
            decoded = b''.join(blobs[part] for part in entry['parts'])
            assert sha(decoded) == entry['uncompressed_sha256']
            raw = gzip.compress(decoded, compresslevel=entry['gzip_level'], mtime=0)
        assert len(raw) == entry['bytes'] and sha(raw) == entry['sha256'], key(path)
        if storage != 'literal':
            reconstructed[entry['sha256']] = raw
        return raw

    def load(path):
        raw = read(path)
        return json.loads(gzip.decompress(raw) if str(path).endswith('.gz') else raw)

    # Included payloads bind exact packet bytes. Projection entries separately retain
    # the original digest, without claiming the omitted original is reconstructible.
    for path in index['files']:
        read(path)
    source_files = outputs = local_source_files = retained_outputs = 0
    for path in index['manifests']:
        manifest = load(path)
        assert manifest['sourceUnchangedDuringBuild']
        source_output = next(x for x in manifest['outputs'] if x['path'].endswith('.source-archive.json.gz'))
        source = load(source_output['path'])
        source_map = {source['recorded_build_root'] + item['path']: item for item in source['files']}
        for name, obj in source['local_contents'].items():
            item = next(x for x in source['files'] if x['path'] == name)
            assert len(blobs[obj]) == item['bytes'] and sha(blobs[obj]) == item['sha256']
            local_source_files += 1
        for item in manifest['sources']:
            archived = source_map[item['path']]
            assert archived['bytes'] == item['bytes'] and archived['sha256'] == item['sha256']
            source_files += 1
        for item in manifest['outputs']:
            output_key = key(item['path'])
            if output_key in index['omittedFiles']:
                omitted = index['omittedFiles'][output_key]
                assert omitted['bytes'] == item['bytes'] and omitted['sha256'] == item['sha256']
            elif 'projection' in index['files'][output_key]:
                projection = index['files'][output_key]
                assert projection['originalBytes'] == item['bytes'] and projection['originalSha256'] == item['sha256']
            else:
                raw = read(item['path'])
                assert len(raw) == item['bytes'] and sha(raw) == item['sha256']
                retained_outputs += 1
            outputs += 1
        wasm_output = next(x for x in manifest['outputs'] if x['path'].endswith('.wasm') and not x['path'].endswith('.raw.wasm'))
        assert wasm_output['sha256'] == manifest['wasmSha256']

    def stats_mean(stats):
        mean = Fraction(int(stats['total']), int(stats['samples']))
        assert Fraction(stats['mean']) == mean
        assert Fraction(stats['min']) <= mean <= Fraction(stats['max'])
        return mean

    row_count = execution_count = 0

    def verify_row(row):
        nonlocal row_count, execution_count
        trace = load(row['tracePath'])
        assert trace['truncated'] is False
        assert int(trace['dropped_executions']) == int(trace['dropped_instructions']) == 0
        executions = trace['executions']
        for execution in executions:
            assert not execution['detail_truncated']
            assert execution['attempt']['instructions_available']
            assert execution['attempt']['memory_details_available']
            assert not execution['attempt']['slice_details_truncated']
        total = sum(int(e['instructions']) for e in executions)
        fees = sum(int(e['page_access_instructions']) for e in executions)
        assert total == int(row['instructions']['total']), row['label']
        heap_name = next(name for name in ['heapPageFees', 'heapFees', 'heapPageAccessInstructions'] if name in row)
        assert fees == int(row[heap_name]['total']), row['label']
        stats_mean(row['instructions'])
        stats_mean(row[heap_name])
        row_count += 1
        execution_count += len(executions)

    forum = []
    cohort_counts = {}
    diagnostic_statuses = {}
    lifecycle_count = 0
    cms = load(index['cmsControls'])
    assert cms['status'] == 'PASS' and len(cms['rows']) == 6
    for run in index['runs']:
        if run['kind'] == 'forum':
            result = load(run['result'])
            assert result['status'] == 'PASS'
            assert len(result['rows']) == 41
            for row in result['rows']:
                if row.get('profiles'):
                    # Large raw profile dictionaries are omitted; original
                    # result/ledger bytes and raw capture hashes are retained.
                    assert key(row['tracePath']) in index['omittedFiles']
                    for profile in row['profiles']:
                        ledger = profile['ledger']
                        assert ledger['reconciled'] and int(ledger['unexplained_instructions']) == 0
                        assert int(ledger['reported_instructions']) == int(row['instructions']['total'])
                else:
                    verify_row(row)
            for stage in result['lifecycle']:
                assert stage['status'] == 'PASS'
            assert result['expiry']['status'] == 'PASS'
            forum.append(result)
        else:
            before, after = load(run['baseline']), load(run['candidate'])
            assert before['status'] == 'PASS'
            assert len(after['rows']) == run['rows']
            old_rows = {row['label']: row for row in before['rows']}
            if run['cohort'] == 'sketches':
                for row in cms['rows']:
                    assert row['label'] not in old_rows
                    old_rows[row['label']] = row
            assert old_rows.keys() == {row['label'] for row in after['rows']}
            for row in after['rows']:
                verify_row(row)
            for stage in after.get('lifecycle', []):
                assert stage['status'] == 'PASS'
                lifecycle_count += 1
            if run['cohort'] in ['core', 'sketches']:
                assert after['status'] == 'PRIMARY_PASS_DIAGNOSTIC_FAILED'
                assert after['primaryQualification'] == after['originalResultStatus'] == 'PASS'
                assert after['diagnosticQualification'] == 'FAILED_MODULE_ORIGIN_MAP_CAP'
                assert len(after['diagnosticFailures']) == (17 if run['cohort'] == 'core' else 9)
            elif run['cohort'] in ['operations', 'batches']:
                assert 'AssertionError' in after['error']
            else:
                assert after['status'] == 'PASS'
            cohort_counts[run['cohort']] = len(after['rows'])
            diagnostic_statuses[run['cohort']] = after.get('status', 'FAILED_PROFILE')
    assert sum(cohort_counts.values()) == index['primaryMatrixCases'] == 596
    assert lifecycle_count == 26
    # Verify the numerical comparison tables against original exact totals.
    comparison_rows = 0
    outcome_counts = Counter()

    def business(value):
        if isinstance(value, list): return [business(x) for x in value]
        if isinstance(value, dict):
            return {k: business(v) for k, v in value.items()
                    if k not in ['body_instructions', 'bodyCounter0', 'sample']}
        return value

    for run in index['runs']:
        if run['kind'] != 'minima': continue
        path = 'playground/forum-useful-20261022/minima-results/' + run['cohort'] + '-primary-comparison.json'
        comparison = load(path)
        old = {r['label']: r for r in load(run['baseline'])['rows']}
        if run['cohort'] == 'sketches': old.update({r['label']: r for r in cms['rows']})
        new = {r['label']: r for r in load(run['candidate'])['rows']}
        assert len(comparison['rows']) == len(new)
        for row in comparison['rows']:
            a, b = stats_mean(old[row['label']]['instructions']), stats_mean(new[row['label']]['instructions'])
            assert Fraction(row['baselineMean']) == a and Fraction(row['candidateMean']) == b
            assert Fraction(row['deltaMean']) == b - a
            assert row['costDeltaPercent'] == float((b / a - 1) * 100)
            assert row['semanticRepliesEqual'] in [True, None]
            if 'replies' in old[row['label']] and 'replies' in new[row['label']]:
                assert business(old[row['label']]['replies']) == business(new[row['label']]['replies'])
                for sample, reply in enumerate(new[row['label']]['replies']):
                    if 'sample' in reply:
                        assert reply['sample'] == sample
                # Capacity values are retained and equal in these per-call DTOs.
                assert row['replyCapacityValuesChanged'] is False
            outcome_counts['cheaper' if b < a else 'costlier' if b > a else 'tie'] += 1
            comparison_rows += 1
    assert comparison_rows == 596
    assert outcome_counts == Counter(cheaper=5, tie=463, costlier=128)
    print(json.dumps({'status': 'PASS', 'files': len(index['files']), 'objects': len(blobs),
                      'canonicalOutputInventoryChecks': outputs, 'retainedArtifactOutputByteChecks': retained_outputs,
                      'sourceInventoryChecks': source_files, 'localSourceByteChecks': local_source_files,
                      'verifiedResultRows': row_count, 'verifiedPhysicalExecutions': execution_count,
                      'broadPrimaryCases': comparison_rows, 'broadOutcomes': dict(outcome_counts),
                      'broadLifecycleStages': lifecycle_count, 'cohorts': cohort_counts,
                      'sourceRunnerStatuses': diagnostic_statuses,
                      'explicitOmittedPayloads': len(index['omittedFiles']),
                      'projectedSourceOrProfileFiles': sum('projection' in e for e in index['files'].values()),
                      'scope': 'Portable primary-byte/source-hash/local-source/cost verification. Large binary/external source/origin payloads are omitted explicitly. Diagnostic failures remain failures; business and wrapper audits are retained.'}, indent=2))


if __name__ == '__main__':
    main()
