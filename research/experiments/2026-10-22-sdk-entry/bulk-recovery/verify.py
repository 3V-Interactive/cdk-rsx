#!/usr/bin/env python3
"""Verify bounded qualification/diagnostic packet bytes without extracting files."""
import argparse
import hashlib
import json
from pathlib import Path
import tarfile


def digest(stream):
    size, sha = 0, hashlib.sha256()
    while chunk := stream.read(1024 * 1024):
        size += len(chunk)
        sha.update(chunk)
    return size, sha.hexdigest()


def verify(path):
    packet = json.loads(path.read_text())
    archive = packet['archive']
    with (path.parent / archive['path']).open('rb') as stream:
        assert digest(stream) == (archive['bytes'], archive['sha256'])
    rows = packet.get('members', packet.get('files'))
    expected = {row.get('member', row['path']): row for row in rows}
    assert len(expected) == len(rows)
    seen = set()
    with tarfile.open(path.parent / archive['path'], 'r|xz') as stream:
        for member in stream:
            assert member.isfile() and member.name not in seen
            row = expected[member.name]
            with stream.extractfile(member) as data:
                assert digest(data) == (row['bytes'], row['sha256'])
            seen.add(member.name)
    assert seen == expected.keys()
    print(f'PASS {path.name}: {len(seen)} exact members')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('packets', nargs='*', type=Path)
    args = parser.parse_args()
    for path in args.packets or [Path(__file__).with_name('packet.json')]:
        verify(path)
