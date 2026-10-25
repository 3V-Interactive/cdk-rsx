#!/usr/bin/env python3
"""Archive exact producer bytes once per hash; preserve original gzip bytes."""
import argparse
import datetime
import gzip
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--workspace', type=Path, default=Path('/srv/shared/code/icrustmem'))
    parser.add_argument('--source-root', type=Path, required=True)
    args = parser.parse_args()
    workspace, source = args.workspace.resolve(), args.source_root.resolve()
    out = Path(__file__).resolve().parent
    runtime = 'a44f211af3b978aa42a3fb71ced5c142a8ceba1b'
    assert subprocess.check_output(['git', 'rev-parse', runtime], cwd=source, text=True).strip() == runtime
    files, objects, omitted = [], {}, []

    def add(logical, path, *, data=None, role='evidence'):
        path = Path(path)
        data = path.read_bytes() if data is None else data
        digest = sha(data)
        objects.setdefault(digest, data)
        files.append({'logical_name': logical, 'origin_path': str(path), 'role': role,
                      'object': f'objects/{digest}', 'sha256': digest, 'bytes': len(data),
                      'encoding': 'verbatim producer bytes; no inner decompression'})

    folders = [
        'native-head-cache-focused', 'native-head-cache-sdk-app',
        'native-head-cache-fourcans-canonical', 'native-head-cache-fourcans',
        'native-head-cache-fourcans-outer', 'native-head-cache-short-ordinary',
        'native-head-cache-short-observer', 'native-head-cache-full-ordinary-8',
        'native-head-cache-full-observer-8', 'native-head-cache-full-ordinary-16',
        'native-head-cache-chat-canonical', 'native-head-cache-native-map-lifecycle',
    ]
    for folder in folders:
        root = workspace / 'rrt/tmp/perf-round3' / folder
        for path in sorted(root.rglob('*')):
            if not path.is_file() or {'__pycache__', '.cdk-rsx-build-locks'}.intersection(path.parts):
                continue
            relative = path.relative_to(root)
            if folder == 'native-head-cache-sdk-app' and str(relative) in ['runner', 'observer']:
                omitted.append({'path': str(path), 'sha256': sha(path.read_bytes()), 'bytes': path.stat().st_size,
                                'reason': 'Reused immutable qualified host/observer executable. Exact pins and source identity are preserved in launch/artifact receipts; this packet preserves newly built canister binaries.'})
                continue
            add(f'{folder}/{relative}', path)

    four = json.loads((workspace / 'rrt/tmp/perf-round3/native-head-cache-fourcans-canonical/full-comparison.json').read_text())
    short = json.loads((workspace / 'rrt/tmp/perf-round3/native-head-cache-fourcans-canonical/short-comparison.json').read_text())
    controls = {v['path'] for k, v in four['runs'].items() if not k.startswith('candidate_')}
    controls.update(v['path'] for k, v in short['runs'].items() if not k.startswith('candidate_'))
    for path in sorted(controls):
        p = Path(path)
        add(f'qualified-controls/{p.parent.name}/{p.name}', p, role='unchanged qualified control')
    for name, root in [
        ('phase4-sdk', workspace / 'rrt/tmp/perf-round1/phase4-sdk-app'),
        ('selected-native-map-sdk', workspace / 'rrt/tmp/perf-round2/native-map-sdk-app'),
        ('accepted-c124-sdk', workspace / 'rrt/tmp/perf-round2/worktrees/contract-pair/rrt/tmp/descriptor-sdk-app-startup'),
    ]:
        path = root / 'results.json'
        if not path.exists() and name == 'phase4-sdk':
            script = (workspace / 'rrt/tmp/perf-round3/native-head-cache-sdk-app/compare-phase4.py').read_text()
            import ast
            parsed = ast.parse(script)
            for node in ast.walk(parsed):
                if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name) and t.id == 'base' for t in node.targets):
                    path = Path(node.value.args[0].value) / 'results.json'
                    break
        if not path.is_file() and path.with_suffix('.json.gz').is_file():
            path = path.with_suffix('.json.gz')
        assert path.is_file(), path
        add(f'qualified-controls/{name}/{path.name}', path, role='unchanged qualified control')

    broad_root = workspace / 'rrt/tmp/perf-round3/sdk-api-cache/comparison'
    broad = json.loads((broad_root / 'summary.json').read_text())
    for path in sorted(broad_root.iterdir()):
        if path.is_file():
            add(f'independent-sdk-api/{path.name}', path, role='independent broad SDK gate')
    for name, key in [('control', 'baseline_file'), ('candidate', 'candidate_file')]:
        path = Path(broad[key])
        assert sha(path.read_bytes()) == broad['baseline_sha256' if name == 'control' else 'candidate_sha256']
        add(f'independent-sdk-api/{name}-api.json.gz', path, role='independent broad SDK gate')
    for path in sorted((source / 'ver1/canisters/native-map-screen').rglob('*')):
        if path.is_file() and path.suffix in {'.rs', '.toml', '.py', '.mjs'} and '__pycache__' not in path.parts:
            add(f'unchanged-native-map-fixture/{path.relative_to(source)}', path, role='unchanged fixture source')
    patch = subprocess.check_output(['git', 'diff', 'f1a1804f', runtime, '--', 'ver1/crates', 'rrt/crates'], cwd=source)
    add('combined-runtime.patch', source / 'combined-runtime.patch', data=patch, role='exact isolated runtime diff')

    index = {
        'format': 'content-addressed-evidence-v1', 'runtime_commit': runtime, 'base_commit': 'f1a1804f',
        'status': 'UNSELECTED: material first-population SDK API regression; no runtime adoption',
        'captured_at': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'scope': '86 native tests,96-row populated SDK screen, short+full8 Four ordinary/whole observer and full16 ordinary, fresh canonical Chat only, unchanged10-check NativeMap actual-IC lifecycle, and independent1024-case broad SDK adverse evidence. No ChatPIC or Takt16 combined result.',
        'encoding': 'Each tar objects/SHA256 member is the exact original producer byte stream, including any original .gz compression. Do not decompress an inner gzip before checking this hash.',
        'files': files, 'omitted_reused_executables': omitted,
        'objects': [{'member': f'objects/{digest}', 'sha256': digest, 'bytes': len(data)} for digest, data in sorted(objects.items())],
    }
    packet = out / 'packet.tar.gz'
    with packet.open('wb') as destination:
        with gzip.GzipFile(filename='', fileobj=destination, mode='wb', mtime=0, compresslevel=9) as zipped:
            with tarfile.open(fileobj=zipped, mode='w|') as archive:
                for name, data in [('index.json', (json.dumps(index, indent=2) + '\n').encode())] + [(f'objects/{digest}', data) for digest, data in sorted(objects.items())]:
                    member = tarfile.TarInfo(name)
                    member.size = len(data)
                    member.mode = 0o644
                    member.mtime = 0
                    archive.addfile(member, io.BytesIO(data))
    receipt = {**index, 'packet': {'path': 'packet.tar.gz', 'sha256': sha(packet.read_bytes()), 'bytes': packet.stat().st_size},
               'logical_files': len(files), 'unique_objects': len(objects),
               'source_and_result_producers_retained_verbatim': True,
               'selection_hold': {'gate': 'independent SDK API N100', 'cases': broad['cases'], 'all_outcomes_match': broad['all_outcomes_match'],
                                  'all_step_memory_equal': broad['all_step_memory_equal'], 'whole_instruction_change_percent': broad['whole_pct'],
                                  'worst_case': 'retained Cell population1040121→1199105instructions(+15.285%)',
                                  'next': 'Investigate actual Wasm cold-cache construction independently; no fix or unrun gate is claimed here.'},
               'four_comparisons': four['comparisons'], 'short_comparisons': short['comparisons']}
    (out / 'receipt.json').write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps({k: receipt[k] for k in ['status', 'logical_files', 'unique_objects', 'packet']}))


if __name__ == '__main__':
    main()
