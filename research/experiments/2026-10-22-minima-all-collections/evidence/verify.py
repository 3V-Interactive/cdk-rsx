#!/usr/bin/env python3
"""Verify retained packet bytes/paths; does not replay omitted raw/source audits."""
from pathlib import Path, PurePosixPath
import argparse
import hashlib
import json
import subprocess
import tarfile


def digest(path):
    value = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            value.update(block)
    return value.hexdigest()


def safe(name):
    path = PurePosixPath(name)
    assert not path.is_absolute() and '..' not in path.parts and '.' not in path.parts, name
    assert path.parts and path.parts[0] == 'minima-all-2026-10-22', name
    return path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('evidence', nargs='?', default=str(Path(__file__).resolve().parent))
    parser.add_argument('--sample-out')
    parser.add_argument('--receipt')
    args = parser.parse_args()
    directory = Path(args.evidence).resolve()
    index = json.loads((directory / 'packet-index.json').read_text())
    assert digest(directory / 'contents.json') == index['contentsSha256']
    assert digest(directory / 'members.SHA256SUMS') == index['membersInventorySha256']
    expected = {}
    for line in (directory / 'members.SHA256SUMS').read_text().splitlines():
        checksum, name = line.split('  ', 1)
        safe(name)
        assert len(checksum) == 64 and name not in expected
        expected[name] = checksum
    contents = json.loads((directory / 'contents.json').read_text())
    sizes = {row['archivePath']: row['bytes'] for row in contents['retainedFiles']}
    sizes.update({row['archivePath']: row['bytes'] for row in index['metadataFiles']})
    assert set(sizes) == set(expected)
    combined = hashlib.sha256()
    parts = []
    for row in index['parts']:
        assert Path(row['path']).name == row['path']
        path = directory / row['path']
        assert path.stat().st_size == row['bytes'] and digest(path) == row['sha256']
        parts.append(path)
        with path.open('rb') as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b''):
                combined.update(block)
    assert combined.hexdigest() == index['archiveSha256']
    selected = set(index['sampleExtractPaths']) if args.sample_out else set()
    assert selected <= set(expected) and sum(sizes[name] for name in selected) <= 32 * 1024 * 1024
    output = Path(args.sample_out).resolve() if args.sample_out else None
    if output:
        assert not output.exists()
        output.mkdir(parents=True)
    cat = subprocess.Popen(['cat', *map(str, parts)], stdout=subprocess.PIPE)
    xz = subprocess.Popen(['xz', '-dc'], stdin=cat.stdout, stdout=subprocess.PIPE)
    cat.stdout.close()
    seen, regular, links, extracted = set(), {}, {}, []
    with tarfile.open(fileobj=xz.stdout, mode='r|') as archive:
        for member in archive:
            safe(member.name)
            if member.isdir():
                continue
            assert member.name in expected and member.name not in seen, member.name
            seen.add(member.name)
            if member.islnk():
                safe(member.linkname)
                assert member.linkname in expected and expected[member.name] == expected[member.linkname]
                assert sizes[member.name] == sizes[member.linkname]
                links[member.name] = member.linkname
                assert member.name not in selected, 'Sample selection must use canonical regular members'
                continue
            assert member.isfile() and member.size == sizes[member.name], member.name
            checksum = hashlib.sha256()
            stream = archive.extractfile(member)
            destination = output.joinpath(*PurePosixPath(member.name).parts) if member.name in selected else None
            if destination:
                destination.parent.mkdir(parents=True, exist_ok=True)
            writer = destination.open('xb') if destination else None
            try:
                for block in iter(lambda: stream.read(1024 * 1024), b''):
                    checksum.update(block)
                    if writer:
                        writer.write(block)
            finally:
                if writer:
                    writer.close()
            assert checksum.hexdigest() == expected[member.name], member.name
            regular[member.name] = checksum.hexdigest()
            if destination:
                assert digest(destination) == expected[member.name]
                extracted.append(member.name)
    xz.stdout.read()
    assert xz.wait() == 0 and cat.wait() == 0
    assert seen == set(expected)
    for name in links:
        target, visited = name, set()
        while target in links:
            assert target not in visited
            visited.add(target)
            target = links[target]
        assert target in regular and regular[target] == expected[name]
    assert set(extracted) == selected
    receipt = {'status': 'PASS_RETAINED_MEMBER_SHA_AND_PATH_CHECKS',
               'archiveSha256': index['archiveSha256'], 'archiveBytes': index['archiveBytes'],
               'members': len(seen), 'regularPayloads': len(regular), 'hardlinks': len(links),
               'parts': len(parts), 'boundedExtractedMembers': extracted,
               'scope': 'Verifies every retained payload/path and part/concatenation hash. It does not replay IC runs, prove an omitted original trace transformation independently, reconstruct omitted module/source/debug maps, or run unchanged absolute-path auditors.'}
    if args.receipt:
        Path(args.receipt).write_text(json.dumps(receipt, indent=2) + '\n')
    print(json.dumps(receipt, indent=2))


if __name__ == '__main__':
    main()
