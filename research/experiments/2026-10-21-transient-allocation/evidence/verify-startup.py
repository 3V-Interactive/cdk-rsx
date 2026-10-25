#!/usr/bin/env python3
"""Verify this evidence packet offline, using only the Python standard library.

Usage: python3 -I verify-evidence.py evidence.tar.xz
       python3 -I verify.py /path/to/extracted/bounded-startup-evidence
No workspace paths from the provenance records are opened or executed.
"""
import argparse
import gzip
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import sys
import tarfile


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def safe_name(name):
    p = PurePosixPath(name)
    require(not p.is_absolute() and name == p.as_posix() and
            all(x not in ('', '.', '..') for x in p.parts),
            'Unsafe packet path: ' + name)
    return name


def load_packet(path):
    if path.is_dir():
        result = {}
        for p in path.rglob('*'):
            require(not p.is_symlink(), 'Symlink in packet: ' + str(p))
            if p.is_file():
                result[safe_name(p.relative_to(path).as_posix())] = p.read_bytes()
        return result
    result = {}
    with tarfile.open(path, mode='r:xz') as archive:
        for member in archive:
            name = safe_name(member.name)
            require(name.startswith('bounded-startup-evidence/'),
                    'Unexpected archive root: ' + name)
            name = name[len('bounded-startup-evidence/'):]
            require(member.isfile(), 'Nonregular archive entry: ' + name)
            require(name not in result, 'Duplicate archive entry: ' + name)
            result[name] = archive.extractfile(member).read()
    return result


def patched_files(patch, base):
    """Apply these ordinary text git diffs exactly, without shell/git/patch."""
    lines = patch.decode('utf8').splitlines(keepends=True)
    result = {}
    i = 0
    while i < len(lines):
        if not lines[i].startswith('diff --git '):
            i += 1
            continue
        i += 1
        while i < len(lines) and not lines[i].startswith('--- '):
            require(not lines[i].startswith('diff --git '), 'Patch has no text header')
            i += 1
        require(i + 1 < len(lines), 'Incomplete patch header')
        old = lines[i][4:].rstrip('\n')
        new = lines[i + 1][4:].rstrip('\n')
        require(old.startswith('a/') and new.startswith('b/') and old[2:] == new[2:],
                'Only existing unrenamed text files are expected')
        name = safe_name(old[2:])
        require(name in base and name not in result, 'Unexpected patch file: ' + name)
        source = base[name].decode('utf8').splitlines(keepends=True)
        output = []
        cursor = 0
        i += 2
        while i < len(lines) and not lines[i].startswith('diff --git '):
            match = re.fullmatch(r'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@[^\n]*\n?', lines[i])
            require(match is not None, 'Unexpected patch hunk: ' + lines[i][:100])
            start, old_count, new_start, new_count = (
                int(match[1]), int(match[2] or 1), int(match[3]), int(match[4] or 1))
            index = start - 1 if old_count else start
            require(index >= cursor, 'Overlapping patch hunks')
            output.extend(source[cursor:index])
            require(len(output) == (new_start - 1 if new_count else new_start),
                    'New patch line offset does not match')
            cursor = index
            consumed = added = 0
            i += 1
            while i < len(lines) and not lines[i].startswith(('@@ ', 'diff --git ')):
                line = lines[i]
                require(line[:1] in (' ', '+', '-'), 'Unsupported patch line')
                text = line[1:]
                if line[0] in ' -':
                    require(cursor < len(source) and source[cursor] == text,
                            'Patch context differs: ' + name + ':' + str(cursor + 1))
                    cursor += 1
                    consumed += 1
                if line[0] in ' +':
                    output.append(text)
                    added += 1
                i += 1
            require((consumed, added) == (old_count, new_count), 'Patch hunk length mismatch')
        output.extend(source[cursor:])
        result[name] = ''.join(output).encode('utf8')
    require(result, 'Empty patch')
    return result


def count_ranges(ranges):
    previous = -1
    total = 0
    for start, end in ranges:
        start, end = int(start), int(end)
        require(0 <= start < end and start >= previous, 'Invalid/overlapping page ranges')
        previous = end
        total += end - start
    return total


def main(path):
    files = load_packet(path)
    require('manifest.json' in files, 'Missing manifest.json')
    manifest = json.loads(files['manifest.json'])
    require(manifest['format'] == 'bounded-startup-evidence-v1', 'Unknown packet format')
    expected = {'manifest.json'}
    by_provenance = {}
    for record in manifest['files']:
        name = safe_name(record['packet_path'])
        require(name not in expected, 'Duplicate manifest path: ' + name)
        expected.add(name)
        require(name in files, 'Missing payload: ' + name)
        data = files[name]
        require(len(data) == record['bytes'] and sha(data) == record['sha256'],
                'Payload hash/size mismatch: ' + name)
        require(not data.startswith((b'\x7fELF', b'MZ')), 'Native executable in packet: ' + name)
        for origin in record['provenance']:
            by_provenance.setdefault(origin['path'], []).append(name)
    require(expected == set(files), 'Unlisted/missing packet entries')

    def data(name):
        require(name in files, 'Missing referenced packet path: ' + name)
        return files[name]

    def obj(name):
        return json.loads(data(name))

    def original(origin, digest=None):
        candidates = by_provenance.get(origin, [])
        matches = [name for name in candidates if digest is None or sha(data(name)) == digest]
        require(matches, 'Missing retained provenance/hash: ' + origin)
        return matches[0]

    patch_count = 0
    for check in manifest['patch_checks']:
        base = {name: data(check['base_prefix'] + '/' + name) for name in check['paths']}
        applied = patched_files(data(check['patch']), base)
        require(set(applied) == set(check['paths']), 'Patch file set differs')
        for name in check['paths']:
            require(applied[name] == data(check['selected_prefix'] + '/' + name),
                    'Patch result differs from selected source: ' + name)
        patch_count += 1

    equality = obj(manifest['format_equality'])
    require(equality['status'] == 'PASS', 'Formatting equality receipt not PASS')
    equality_names = []
    for record in equality['records']:
        origin = record['path']
        if not origin.startswith('/'):
            origin = manifest['original_repository_root'] + '/' + origin
        equality_names.append(original(origin, record['sha256']))
    require(data(equality_names[0]) == data(equality_names[1]), 'Prepared formatting outputs differ')

    source_checks = 0
    for check in manifest['retained_source_checks']:
        require(sha(data(check['packet_path'])) == check['sha256'],
                'Retained source receipt mismatch: ' + check['packet_path'])
        source_checks += 1
    for check in manifest['artifact_checks']:
        build = obj(check['manifest'])
        require(build['sourceUnchangedDuringBuild'] is True and
                sha(data(check['wasm'])) == build['wasmSha256'],
                'Canonical artifact/source identity mismatch')
        require(build['commit'] == manifest['base_revision'], 'Unexpected base revision')
        for record in check['fixture_sources']:
            expected_source = next(x for x in build['sources'] if x['path'] == record['original_path'])
            require(sha(data(record['packet_path'])) == expected_source['sha256'] and
                    len(data(record['packet_path'])) == expected_source['bytes'],
                    'Fixture source does not match canonical build: ' + record['packet_path'])
            source_checks += 1

    binary_hash = manifest['pinned_server_sha256']
    receipt = obj('review/source-receipt.json')
    require(receipt['binary']['sha256'] == binary_hash and receipt['binary']['matches_pin'],
            'Reviewed binary identity differs')
    catalog = obj('review/prior/compiled-catalog.json')
    require(catalog['server_binary_sha256'] == binary_hash and
            catalog['catalog_sha256'] == receipt['prior_evidence']['embedded_catalog_identity'],
            'Compiled catalog identity differs')
    catalog_sources = receipt['prior_evidence']['current_rechecked_catalog_sources']
    require(len(catalog_sources) == 31, 'Catalog source count differs')
    for source in catalog_sources:
        require(source['matches'] and source['sha256'] == source['embedded_sha256'],
                'Reviewed catalog source mismatch')
        original(source['path'], source['sha256'])
    trace_exports = execution_count = profile_count = 0
    stack_limits = []
    run_trace_totals = {}
    run_receipt_summaries = {}
    for run in manifest['trace_sets']:
        exports = rows_count = 0
        all_sequences = set()
        totals = {}
        summaries = {}
        for receipt_name in sorted(name for name in files if
                                   name.startswith(run['prefix'] + '/') and name.endswith('/receipt.json')):
            receipt = obj(receipt_name)
            prefix = receipt_name[:-len('receipt.json')]
            compressed = data(prefix + 'trace.json.gz')
            raw = gzip.decompress(compressed)
            require(sha(compressed) == receipt['gzipSha256'] and sha(raw) == receipt['rawSha256'] and
                    len(compressed) == receipt['gzipBytes'] and len(raw) == receipt['rawBytes'],
                    'Trace compression/receipt mismatch: ' + receipt_name)
            trace = json.loads(raw)
            summary = receipt['summary']
            require(trace['server_binary_hash'] == binary_hash == summary['serverBinaryHash'],
                    'Server identity differs')
            require(trace['format_version'] == 2 and int(trace['wasm_page_size']) == 65536,
                    'Unexpected trace format/page size')
            for field in ('truncated', 'dropped_instructions_incomplete', 'runtime_costs_truncated',
                          'subnet_runtime_costs_truncated', 'runtime_cost_totals_incomplete',
                          'subnet_runtime_cost_totals_incomplete'):
                require(trace[field] is False, 'Trace detail incomplete: ' + field)
            require(int(trace['dropped_executions']) == 0 and int(trace['dropped_instructions']) == 0,
                    'Dropped execution counters')
            require(summary['truncated'] is False and summary['instructionTotalsComplete'] is True and
                    summary['memoryDetailsComplete'] is True and not summary['runtimeCostsTruncated'] and
                    not summary['subnetRuntimeCostsTruncated'] and not summary['runtimeCostTotalsIncomplete'] and
                    not summary['subnetRuntimeCostTotalsIncomplete'], 'Receipt summary incomplete')
            executions = trace['executions']
            require(summary['observedExecutions'] == len(executions) == len(summary['rows']),
                    'Receipt row count mismatch')
            if receipt['expectedCalls'] is not None:
                require(len(executions) == receipt['expectedCalls'], 'Unexpected execution count')
            require(receipt['callError'] is None, 'Positive trace contains a call error')
            before_cycles = int(obj(prefix + 'cycles-before.json')['cycles'])
            after_cycles = int(obj(prefix + 'cycles-after.json')['cycles'])
            require(before_cycles == int(receipt['beforeCycles']) and
                    after_cycles == int(receipt['afterCycles']) and
                    before_cycles - after_cycles == int(receipt['cycleDebit']),
                    'Cycle snapshot/receipt mismatch')
            derived = {name: {'instructions': 0, 'pageAccessInstructions': 0, 'accessedPages': 0,
                             'dirtyPages': 0, 'executions': 0, 'roundInstructions': 0}
                       for name in ('replicated', 'query', 'inspection')}
            for execution, row in zip(executions, summary['rows']):
                seq = execution['sequence_number']
                require(seq not in all_sequences, 'Duplicate execution sequence within a run')
                all_sequences.add(seq)
                require(execution['module_hash'] in run['module_hashes'] and
                        execution['module_hash_kind'] == 'installed_uncompressed_sha256',
                        'Wrong installed module identity')
                attempt = execution['attempt']
                require(attempt['status'] == 'completed' and attempt['instructions_available'] and
                        attempt['memory_details_available'] and not attempt['slice_details_truncated'] and
                        not execution['detail_truncated'], 'Incomplete/aborted execution detail')
                accessed = count_ranges(execution['accessed_pages'])
                dirty = count_ranges(execution['dirty_pages'])
                require(int(execution['page_access_instructions']) == 80000 * (accessed + dirty),
                        'Heap fee does not match accessed+dirty page ranges')
                values = {'sequence': seq, 'api': execution['api_type'], 'function': execution['function'],
                          'instructions': execution['instructions'],
                          'pageAccessInstructions': execution['page_access_instructions'],
                          'accessedPages': str(accessed), 'dirtyPages': str(dirty),
                          'moduleHash': execution['module_hash'], 'moduleHashKind': execution['module_hash_kind'],
                          'attempt': attempt, 'disposition': execution['disposition']}
                require(all(row[k] == value for k, value in values.items()), 'Derived row differs from receipt')
                category = ('query' if execution['api_type'] == 'non replicated query' else 'replicated')
                require(row['category'] == category, 'Receipt category mismatch')
                for key in ('instructions', 'pageAccessInstructions', 'accessedPages', 'dirtyPages'):
                    derived[category][key] += int(values[key])
                derived[category]['executions'] += 1
                derived[category]['roundInstructions'] += int(attempt['total_round_instructions'])
                profile = execution.get('instruction_profile')
                if profile:
                    require(not profile['truncated'] and not profile['page_details_truncated'],
                            'Instruction/page profile incomplete')
                    ledger = profile['ledger']
                    pieces = ('static_instructions', 'dynamic_instructions', 'api_instructions',
                              'stable_api_instructions', 'heap_page_instructions',
                              'stable_page_instructions', 'other_known_instructions')
                    require(sum(int(ledger[k]) for k in pieces) == int(ledger['raw_instructions']) and
                            int(ledger['raw_instructions']) + int(ledger['adjustment']) +
                            int(ledger['unexplained_instructions']) == int(ledger['reported_instructions']) ==
                            int(execution['instructions']) and ledger['reconciled'] is True and
                            int(ledger['unexplained_instructions']) == 0 and
                            int(ledger['heap_page_instructions']) == int(execution['page_access_instructions']),
                            'Instruction ledger does not reconcile')
                    require(int(ledger['stable_page_instructions']) == 0, 'Unexpected stable fee in heap fixture')
                    stack_limits.append(profile['stack_details_truncated'])
                    profile_count += 1
            for category, counts in derived.items():
                require(all(int(summary['groups'][category][key]) == value for key, value in counts.items()),
                        'Derived group differs from receipt')
            totals[receipt['label']] = derived
            summaries[receipt['label']] = summary
            exports += 1
            rows_count += len(executions)
        require(exports == run['expected_exports'] and rows_count == run['expected_executions'],
                'Run export/execution count mismatch: ' + run['prefix'])
        trace_exports += exports
        execution_count += rows_count
        run_trace_totals[run['id']] = totals
        run_receipt_summaries[run['id']] = summaries

    baseline = obj(manifest['baseline_result'])
    candidate = obj(manifest['boot_result'])
    for value in (baseline, candidate):
        require(value['status'] == 'PASS' and value['binarySha256'] == binary_hash,
                'Common fixture result identity/status mismatch')
    for run_id, value, fixture, artifact in (
            ('baseline', baseline, 'fixtures/common-baseline', 'baseline/artifacts'),
            ('boot', candidate, 'fixtures/common-boot', 'boot/artifacts')):
        require(sha(data(fixture + '/run.mjs')) == value['runnerSha256'] and
                sha(data(artifact + '/transient-probe.wasm')) == value['wasmSha256'],
                'Common result runner/artifact identity differs')
        original(value['manifestPath'], sha(data(artifact + '/transient-probe.manifest.json')))
        summaries = [(item['label'], item['summary']) for item in value['cases'] + value['firstActions']]
        summaries += [('first-restored-' + item['label'], item['summary']) for item in value['firstRestoredActions']]
        summaries += [('install-init', value['install']), ('keep-restoration', value['restoration']),
                      ('query-fence', value['query']), ('mixed-profile', value['profile']['summary'])]
        require(len(summaries) == 21, 'Common summary count differs')
        for label, summary in summaries:
            require(summary == run_receipt_summaries[run_id][label],
                    'Common result differs from raw trace receipt: ' + label)
    for key in ('cases', 'firstActions', 'firstRestoredActions'):
        require(len(baseline[key]) == len(candidate[key]), 'Common case count differs')
        for before, after in zip(baseline[key], candidate[key]):
            require(before['label'] == after['label'], 'Common case label differs')
            for field in ('kind', 'size', 'count', 'calls', 'result'):
                if field in before:
                    require(before[field] == after[field], 'Common case value differs: ' + field)
            require(before['summary']['groups'] == after['summary']['groups'], 'Business counters differ')
    require(len(candidate['cases']) == 11 and sum(x['calls'] for x in candidate['cases']) == 352,
            'Warmed workload count differs')
    comparison = obj(manifest['comparison'])
    require(comparison['status'] == 'PASS', 'Comparison not PASS')
    for record in comparison['rows']:
        key = 'install' if record['phase'] == 'install' else 'restoration'
        require(baseline[key]['groups']['replicated'] == record['baseline'] and
                candidate[key]['groups']['replicated'] == record['candidate'],
                'Startup comparison differs from results')
        label = 'install-init' if key == 'install' else 'keep-restoration'
        for run_id, result in (('baseline', baseline), ('boot', candidate)):
            for field, value in run_trace_totals[run_id][label]['replicated'].items():
                require(int(result[key]['groups']['replicated'][field]) == value,
                        'Startup result differs from raw trace')

    for memory_name in manifest['bounded_memory_reports']:
        memory = obj(memory_name)
        require(memory['stack_bytes'] <= memory['data_end'] <= memory['heap_base'] <= memory['static_limit'] and
                memory['startup_reset_offset'] == memory['stack_bytes'] and
                memory['startup_reset_bytes'] == memory['data_end'] - memory['stack_bytes'],
                'Bounded reset metadata inconsistent')
    qualifier = obj(manifest['startup_receipt'])
    bss = obj(manifest['bss_result'])
    require(qualifier['status'] == 'PASS' and bss['status'] == 'PASS' and len(bss['checks']) == 6,
            'BSS/TLS lifecycle qualification missing')
    require(len(bss['calls']) == 6, 'BSS/TLS trace summary count differs')
    for call in bss['calls']:
        require(call['summary'] == run_receipt_summaries['bss-tls'][call['label']],
                'BSS/TLS result differs from trace receipt')
    retained_qualifier_records = 0
    for record in qualifier['records']:
        if record['path'] in by_provenance:
            original(record['path'], record['sha256'])
            retained_qualifier_records += 1
    for key, name in (('baselineSha256', manifest['bss_baseline_wasm']),
                      ('candidateSha256', manifest['bss_candidate_wasm'])):
        require(bss[key] == sha(data(name)), 'BSS artifact identity mismatch')

    native = obj(manifest['native_receipt'])
    require(native['status'] == 'PASS' and native['passed'] == 192 and native['ignored'] == 1 and
            sha(data(manifest['native_log'])) == native['logSha256'], 'Native test receipt mismatch')
    log = data(manifest['native_log']).decode()
    results = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', log)
    require(len(results) == native['testGroups'] and sum(int(x[0]) for x in results) == 192 and
            all(int(x[1]) == 0 for x in results) and sum(int(x[2]) for x in results) == 1,
            'Native log totals differ')
    for record in native['sources']:
        original(manifest['original_repository_root'] + '/' + record['path'], record['sha256'])

    return {'status': 'PASS', 'packet_format': manifest['format'], 'payload_files': len(manifest['files']),
            'payload_bytes': sum(x['bytes'] for x in manifest['files']), 'manifest_sha256': sha(files['manifest.json']),
            'exact_source_patches': patch_count, 'retained_source_checks': source_checks,
            'trace_exports': trace_exports, 'recorded_executions': execution_count,
            'reconciled_profiles': profile_count, 'stack_details_truncated_preserved': stack_limits,
            'warmed_business_calls_equal': 352, 'first_action_groups_equal': 6,
            'qualifier_retained_records': retained_qualifier_records,
            'native_passed': 192, 'native_ignored': 1,
            'formatting_prepared_bytes_equal': True,
            'catalog_source_hashes_checked': 31,
            'scope': 'Offline packet integrity and recorded-evidence checks only; no build or canister execution.'}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('packet', type=Path, nargs='?', default=Path(__file__).resolve().parent)
    args = parser.parse_args()
    try:
        print(json.dumps(main(args.packet), indent=2))
    except (ValueError, KeyError, OSError, EOFError, json.JSONDecodeError, tarfile.TarError) as error:
        print('FAIL: ' + str(error), file=sys.stderr)
        sys.exit(1)
