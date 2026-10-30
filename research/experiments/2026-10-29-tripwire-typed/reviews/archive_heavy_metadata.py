#!/usr/bin/env python3
"""Preserve a completed canonical Heavy capture without compiled binaries."""
import argparse
import base64
import gzip
import hashlib
import json
from pathlib import Path


def fingerprint(data):
    return dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest())


def put(path, data):
    if path.exists():
        assert path.read_bytes() == data, path
    else:
        path.write_bytes(data)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('artifacts', type=Path)
    parser.add_argument('results', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--sdk', required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    manifest = json.loads((args.artifacts / 'manifest.json').read_bytes())
    audit = json.loads((args.results / 'heavy16-audit.json').read_bytes())
    process = json.loads((args.results / 'process-receipt.json').read_bytes())
    assert audit['status'] == 'PASS' and process['returncode'] == 0 and process['source_unchanged']
    assert audit['artifact_sha256'] == manifest['wasmSha256']
    archive = json.loads(gzip.decompress((args.artifacts / 'reactor_cell.source-archive.json.gz').read_bytes()))
    for entry in archive['files']:
        data = base64.b64decode(entry['contents_base64'], validate=True)
        assert not data.startswith((b'\0asm', b'\x7fELF', b'\x1f\x8b')), entry['path']
        data.decode('utf-8')
    omitted = []
    copied = []
    for entry in manifest['outputs']:
        path = Path(entry['path'])
        data = path.read_bytes()
        assert fingerprint(data) == {k: entry[k] for k in ['bytes', 'sha256']}, path
        if data.startswith((b'\0asm', b'\x7fELF')):
            omitted.append(dict(name=path.name, **fingerprint(data)))
            continue
        put(args.output / path.name, data)
        copied.append(path.name)
    for folder, names in [(args.artifacts, ['manifest.json', 'reactor_cell.SHA256SUMS']),
                          (args.results, ['launch.json', 'process-receipt.json', 'heavy16-audit.json'])]:
        for name in names:
            put(args.output / name, (folder / name).read_bytes())
            if name not in copied:
                copied.append(name)
    result_path, = [p for p in args.results.glob('heavy-*.json')]
    raw = result_path.read_bytes()
    compressed = gzip.compress(raw, mtime=0)
    put(args.output / 'result-packet.json.gz', compressed)
    put(args.output / 'result.md', result_path.with_suffix('.md').read_bytes())
    log = (args.results / 'process.log').read_bytes()
    put(args.output / 'process.log.gz', gzip.compress(log, mtime=0))
    index_path, = args.results.glob('memory-trace/*/completed/index.json')
    put(args.output / 'completed-index.json.gz', gzip.compress(index_path.read_bytes(), mtime=0))
    receipt = dict(format='tripwire-typed-heavy-compact-evidence-v1', factory_commit=manifest['commit'],
                   sdk_commit=args.sdk, installed_wasm_sha256=manifest['wasmSha256'],
                   source_artifact_directory=str(args.artifacts), source_results_directory=str(args.results),
                   copied_artifact_and_run_files=copied,
                   result=dict(original_file=result_path.name, raw=fingerprint(raw), gzip=fingerprint(compressed)),
                   source_archive_files_checked=len(archive['files']), source_archive_contains_only_utf8_text=True,
                   omitted_executable_outputs=omitted,
                   scope='Exact compact source/build/launch/result/audit receipts. Compiled binaries and full raw traces remain local; the completed index preserves every raw/gzip shard hash and original path.')
    put(args.output / 'archive-receipt.json', (json.dumps(receipt, indent=2) + '\n').encode())
    sums = []
    for path in sorted(args.output.iterdir()):
        if path.name != 'SHA256SUMS':
            data = path.read_bytes()
            assert not data.startswith((b'\0asm', b'\x7fELF')), path
            sums.append(f"{hashlib.sha256(data).hexdigest()}  {path.name}\n")
    put(args.output / 'SHA256SUMS', ''.join(sums).encode())
    print(json.dumps(dict(output=str(args.output), files=len(sums), omitted_binaries=len(omitted),
                          source_files=len(archive['files']), bytes=sum(p.stat().st_size for p in args.output.iterdir()))))


if __name__ == '__main__':
    main()
