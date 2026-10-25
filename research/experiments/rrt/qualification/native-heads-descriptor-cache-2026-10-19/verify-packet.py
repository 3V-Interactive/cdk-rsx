#!/usr/bin/env python3
"""Verify working-tree or committed packet bytes without rerunning unchanged code."""
import argparse
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tarfile

parser = argparse.ArgumentParser()
parser.add_argument('--git-commit')
args = parser.parse_args()
here = Path(__file__).resolve().parent


def read(name):
    path = here / name
    if args.git_commit:
        root = Path(subprocess.check_output(['git', 'rev-parse', '--show-toplevel'], cwd=here, text=True).strip())
        return subprocess.check_output(['git', 'show', f'{args.git_commit}:{path.relative_to(root)}'], cwd=here)
    return path.read_bytes()


receipt = json.loads(read('receipt.json'))
packet = read('packet.tar.gz')
assert hashlib.sha256(packet).hexdigest() == receipt['packet']['sha256']
assert len(packet) == receipt['packet']['bytes']
with tarfile.open(fileobj=io.BytesIO(packet), mode='r:gz') as archive:
    index = json.load(archive.extractfile('index.json'))
    assert index['files'] == receipt['files'] and index['objects'] == receipt['objects']
    members = {x.name for x in archive.getmembers()}
    assert members == {'index.json'} | {x['member'] for x in receipt['objects']}
    objects = {}
    for item in receipt['objects']:
        data = archive.extractfile(item['member']).read()
        assert len(data) == item['bytes'] and hashlib.sha256(data).hexdigest() == item['sha256']
        objects[item['member']] = item
    for item in receipt['files']:
        assert objects[item['object']]['sha256'] == item['sha256']
        assert objects[item['object']]['bytes'] == item['bytes']
assert receipt['logical_files'] == len(receipt['files'])
assert receipt['unique_objects'] == len(receipt['objects'])
print(json.dumps({'packet_hash_verified': True, 'git_commit': args.git_commit,
                  'logical_files': receipt['logical_files'], 'unique_objects': receipt['unique_objects'],
                  'status': receipt['status']}))
