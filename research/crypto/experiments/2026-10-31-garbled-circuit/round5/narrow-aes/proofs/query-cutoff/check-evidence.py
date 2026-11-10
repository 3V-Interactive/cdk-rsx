from pathlib import Path
import difflib
import hashlib
import json
import re

scratch = Path('/dev/shm/gc-blake3-query-batch-20261031/short-batch')
root = Path('/srv/shared/code/newstack')
result_path = root / 'playground/gc-20261031/round4-small-batch-sweep-001/results.json'
result = json.loads(result_path.read_text())
assert result['status'] == 'PASS' and result['samples'] == 2
assert result['batches'] == list(range(1, 17)) + [32]
assert [x['variant'] for x in result['variants']] == ['control', 'selected']
median = lambda values: sum(sorted(map(int, values))) // 2
for comparison in result['comparisons']:
    batch = comparison['batch']
    for variant in result['variants']:
        row = next(x for x in variant['rows'] if x['batch'] == batch)
        assert row['status'] == 'MEASURED' and row['samples'] == 2
        for phase in ['body', 'empty_harness']:
            samples = row[phase]['samples']
            assert len(samples) == 2
            assert all(x['ok'] and x['reply']['ok'] for x in samples)
            assert all(x['reply']['checked_outputs'] == (batch if phase == 'body' else 0) for x in samples)
        for key, values in {
            'body': [x['reply']['body_instructions'] for x in row['body']['samples']],
            'whole': [x['endpoint']['instructions'] for x in row['body']['samples']],
            'page_access': [x['endpoint']['pageAccessInstructions'] for x in row['body']['samples']],
        }.items():
            assert median(values) == int(comparison[f"{variant['variant']}_{key}"])
    assert int(comparison['control_page_access']) == int(comparison['selected_page_access']) == 320_000
    if batch < 7:
        assert int(comparison['selected_body']) > int(comparison['control_body'])
        assert int(comparison['selected_whole']) > int(comparison['control_whole'])
    else:
        assert int(comparison['selected_body']) < int(comparison['control_body'])
        assert int(comparison['selected_whole']) < int(comparison['control_whole'])

relative = 'crypto/algo/hash/vendor/blake3/src/hazmat.rs'
base = (scratch / 'base' / relative).read_text()
candidate = (scratch / 'candidate' / relative).read_text()
method = lambda text: text.split('    pub fn fill_query_secrets(')[1].split('\n    }\n}')[0]
normalize = lambda text: re.sub(r'\s+', '', re.sub(r'//[^\n]*', '', text))
old_method, new_method = map(normalize, [method(base), method(candidate)])
guard = 'out.len()>=7&&matches!(self.platform,Platform::WASM32_SIMD)'
assert guard in new_method
assert new_method.replace(guard, 'matches!(self.platform,Platform::WASM32_SIMD)') == old_method
assert new_method.index('first_query.checked_add(last_offset)') < new_method.index(guard)
assert new_method.index(guard) < new_method.index('crate::wasm32_simd::fill_query_secrets')
assert 'forlengthin0usize..=8' in normalize(candidate)
assert 'Hasher::new_derive_key(context)' in candidate
assert 'u64::MAX - (length - 2) as u64' in candidate
assert 'assert_eq!(unchanged, [[0xa5; 32]; 8]);' in candidate
assert (root / relative).read_text() == base, 'Main source changed since scratch baseline'

patch = ''.join(difflib.unified_diff(base.splitlines(keepends=True), candidate.splitlines(keepends=True), fromfile='a/' + relative, tofile='b/' + relative))
(scratch / 'candidate.patch').write_text(patch)
sha = lambda value: hashlib.sha256(value).hexdigest()
evidence = {
    'kind': 'Exact existing-binary measured crossover plus source-only candidate proof; no candidate build or execution',
    'measurement_path': str(result_path), 'measurement_sha256': sha(result_path.read_bytes()),
    'sweep_script_sha256': sha((scratch / 'sweep.mjs').read_bytes()),
    'control_wasm_sha256': result['variants'][0]['artifact']['wasmSha256'],
    'selected_wasm_sha256': result['variants'][1]['artifact']['wasmSha256'],
    'cutoff': 7, 'smaller_measured_lengths_use_reader': list(range(1, 7)),
    'measured_winning_simd_lengths': list(range(7, 17)) + [32],
    'range_check_precedes_dispatch': True,
    'production_method_only_changes_public_length_guard': True,
    'authored_unrun_rust_tests': {'lengths': [0, 8], 'purposes': [0, 1, 2], 'full_byte_cold_derive_key_outputs': 324, 'atomic_rejections': 21, 'empty_successes': 9},
    'comparisons': result['comparisons'],
    'base_source_sha256': sha(base.encode()), 'candidate_source_sha256': sha(candidate.encode()),
    'patch_sha256': sha(patch.encode()), 'pass': True,
}
(scratch / 'cutoff-evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
print(json.dumps({k: v for k, v in evidence.items() if k != 'comparisons'}, indent=2))
