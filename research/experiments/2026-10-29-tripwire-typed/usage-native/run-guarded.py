#!/usr/bin/env python3
"""Run one native command with exact factory/SDK content snapshots."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time

parser = argparse.ArgumentParser()
parser.add_argument('--cwd', required=True)
parser.add_argument('--label', required=True)
parser.add_argument('command', nargs=argparse.REMAINDER)
args = parser.parse_args()
command = args.command[1:] if args.command[:1] == ['--'] else args.command
if not command:
    parser.error('missing command')
root = Path(args.cwd).resolve()
evidence = Path(__file__).resolve().parent

def git(directory, *arguments):
    return subprocess.check_output(['git', '-C', str(directory), *arguments])

def snapshot():
    result = {}
    identities = {}
    for name, directory in [('factory', root), ('sdk', root / 'cdk-rsx')]:
        identities[name] = {
            'head': git(directory, 'rev-parse', 'HEAD').decode().strip(),
            'status': git(directory, 'status', '--short').decode().splitlines(),
        }
        files = git(directory, 'ls-files', '-z', '--cached', '--others', '--exclude-standard').split(b'\0')
        for raw in files:
            if not raw:
                continue
            relative = os.fsdecode(raw)
            path = directory / relative
            if path.is_file():
                result[name + ':' + relative] = hashlib.sha256(path.read_bytes()).hexdigest()
    return {'identities': identities, 'files': dict(sorted(result.items()))}

before = snapshot()
(evidence / (args.label + '-before.json')).write_text(json.dumps(before, indent=2) + '\n')
started = time.monotonic()
with (evidence / (args.label + '.log')).open('w') as log:
    completed = subprocess.run(command, cwd=root, stdout=log, stderr=subprocess.STDOUT, close_fds=True)
after = snapshot()
(evidence / (args.label + '-after.json')).write_text(json.dumps(after, indent=2) + '\n')
changed = [name for name in sorted(before['files'].keys() | after['files'].keys())
           if before['files'].get(name) != after['files'].get(name)]
summary = {
    'command': command, 'cwd': str(root), 'returncode': completed.returncode,
    'elapsed_seconds': time.monotonic() - started,
    'source_preserved': not changed and before['identities'] == after['identities'],
    'changed_files': changed, 'tracked_and_untracked_input_files': len(before['files']),
    'identities': before['identities'],
    'environment': {name: os.environ.get(name) for name in ['CARGO_TARGET_DIR', 'CARGO_HOME', 'RUSTUP_HOME', 'TMPDIR', 'RUSTC', 'CARGO_UNSTABLE_CHECKSUM_FRESHNESS', 'CARGO_BUILD_FINGERPRINT']},
    'rlimit_nofile': resource.getrlimit(resource.RLIMIT_NOFILE),
}
(evidence / (args.label + '-receipt.json')).write_text(json.dumps(summary, indent=2) + '\n')
print(json.dumps(summary, indent=2))
sys.exit(completed.returncode if completed.returncode else (0 if summary['source_preserved'] else 1))
