#!/usr/bin/env python3
import hashlib, json, subprocess, sys, time
from pathlib import Path
ROOT = Path('/srv/shared/code/newstack/playground/tripwire-compact-20261029/integration')
OUT = Path(__file__).resolve().parent

def git(repo, *args):
    return subprocess.check_output(['git', '-C', str(repo), *args])

def snapshot():
    sources = {}
    for prefix, repo, paths in [
        ('factory/', ROOT, ['rrt', 'tools', 'tests/pocketic', 'bench/protocols', 'crypto/algo/hash/vendor/blake3']),
        ('sdk/', ROOT / 'cdk-rsx', ['ver1']),
    ]:
        for name in git(repo, 'ls-files', '-z', '--', *paths).decode().split('\0'):
            path = repo / name
            if name and path.is_file():
                sources[prefix + name] = hashlib.sha256(path.read_bytes()).hexdigest()
    return {
        'source_root': str(ROOT),
        'factory_head': git(ROOT, 'rev-parse', 'HEAD').decode().strip(),
        'factory_tree': git(ROOT, 'rev-parse', 'HEAD^{tree}').decode().strip(),
        'sdk_head': git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD').decode().strip(),
        'sdk_tree': git(ROOT / 'cdk-rsx', 'rev-parse', 'HEAD^{tree}').decode().strip(),
        'factory_status': git(ROOT, 'status', '--short').decode(),
        'sdk_status': git(ROOT / 'cdk-rsx', 'status', '--short').decode(),
        'generated_wire_runtime': {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((ROOT / 'tests/pocketic/.generated').glob('*')) if p.is_file()},
        'files': sources,
    }

def save(path, value):
    with path.open('x') as out:
        json.dump(value, out, indent=2)
        out.write('\n')

name, *command = sys.argv[1:]
if command and command[0] == '--':
    command.pop(0)
before = snapshot()
save(OUT / f'{name}.source-before.json', before)
(OUT / f'{name}.source-before.patch').write_bytes(git(ROOT, 'diff', '--binary'))
if not command:
    print(f'Snapshot saved: {name} ({len(before["files"])} files)', flush=True)
    sys.exit(0)
start = time.time()
print(f'Starting {name}: {command}', flush=True)
with (OUT / f'{name}.stdout').open('xb') as stdout, (OUT / f'{name}.stderr').open('xb') as stderr:
    result = subprocess.run(command, cwd=ROOT, stdout=stdout, stderr=stderr)
after = snapshot()
save(OUT / f'{name}.source-after.json', after)
receipt = {
    'name': name, 'command': command, 'exit_code': result.returncode,
    'started_unix': start, 'elapsed_seconds': time.time() - start,
    'source_unchanged_during_command': before == after,
    'cargo_target_dir': __import__('os').environ.get('CARGO_TARGET_DIR'),
    'tmpdir': __import__('os').environ.get('TMPDIR'),
    'pinned_environment': '/srv/shared/code/newstack/cdk-rsx/ver1/tools/env.sh',
}
save(OUT / f'{name}.receipt.json', receipt)
print(f'Finished {name}: exit {result.returncode}; unchanged={before == after}; {receipt["elapsed_seconds"]:.2f}s', flush=True)
sys.exit(result.returncode or (0 if before == after else 90))
