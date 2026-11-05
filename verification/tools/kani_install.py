#!/usr/bin/env python3
"""Read-only content admission for the pinned Kani/native-Rust installation.

The release archive authenticates Kani-owned executables, libraries and models,
with exactly one reviewed, content-pinned replacement of bin/cbmc.
Authored pins identify the previously provisioned native Rust and launcher
inputs. They are bootstrap trust anchors, not a proof of compiler correctness or
of the external ELF loader/system libraries. No tool is executed or installed.
"""
from pathlib import Path, PurePosixPath
import hashlib
import io
import json
import os
import re
import stat
import tarfile
import tomllib


HERE = Path(__file__).resolve()
PATCH = HERE.with_name('cbmc-nested-offset.patch')
INPUTS = (HERE, HERE.with_suffix('.toml'), HERE.with_name('kani.toml'), PATCH)
PIN = tomllib.loads(INPUTS[2].read_text())
CLOSURE = tomllib.loads(INPUTS[1].read_text())


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def file_hash(path):
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(block)
    return digest.hexdigest()


def digest(records):
    """Canonical path/type/content digest; timestamps never establish identity."""
    value = hashlib.sha256(b'kani-input-tree-v1\n')
    for name in sorted(records):
        value.update((json.dumps([name, *records[name]], separators=(',', ':'))
                      + '\n').encode())
    return value.hexdigest()


def inventory(root, *, exclude=(), roots=('.',), top_files=()):
    """Inventory selected trees without following an interior symbolic link."""
    records = {}

    def visit(path, recursive=True):
        name = path.relative_to(root).as_posix()
        if name in exclude:
            return
        mode = path.lstat().st_mode
        require(not stat.S_ISLNK(mode), 'Tool input symlink refused: ' + str(path))
        if stat.S_ISDIR(mode):
            records[name] = ('D',)
            if recursive:
                for child in sorted(path.iterdir()):
                    visit(child)
        else:
            require(stat.S_ISREG(mode), 'Tool input is not a regular file: ' + str(path))
            if mode & 0o111:
                require(mode & stat.S_IXUSR and os.access(path, os.X_OK, effective_ids=True),
                        'Tool executable lacks owner/effective execute permission: ' + str(path))
            records[name] = ('F', bool(mode & 0o111), path.stat().st_size, file_hash(path))

    for relative in roots:
        visit(root / relative)
    for relative in top_files:
        folder = root / relative
        visit(folder, recursive=False)
        for child in sorted(folder.iterdir()):
            require(not child.is_symlink(), 'Tool input symlink refused: ' + str(child))
            if not child.is_dir():
                visit(child)
    return records


def release_inventory(archive, root_name):
    """Decode only after its caller authenticates the complete archive bytes."""
    records = {'.': ('D',)}
    seen = set()
    with tarfile.open(fileobj=io.BytesIO(archive), mode='r:gz') as bundle:
        for member in bundle:
            path = PurePosixPath(member.name)
            require(not path.is_absolute() and '..' not in path.parts
                    and path.parts and path.parts[0] == root_name,
                    'Unsafe Kani release archive path: ' + member.name)
            name = PurePosixPath(*path.parts[1:]).as_posix()
            require(name not in seen, 'Duplicate Kani release archive member: ' + name)
            seen.add(name)
            if member.isdir():
                records[name] = ('D',)
            else:
                require(member.isfile() and member.sparse is None,
                        'Unsupported Kani release archive member: ' + name)
                value = hashlib.sha256()
                stream = bundle.extractfile(member)
                require(stream is not None, 'Missing Kani release file: ' + name)
                with stream:
                    for block in iter(lambda: stream.read(1024 * 1024), b''):
                        value.update(block)
                records[name] = ('F', bool(member.mode & 0o111), member.size, value.hexdigest())
    require(len(records) > 1, 'Empty Kani release archive')
    return records


def rust_inventory(root, target):
    # Compiler/driver/LLVM libraries, all native target libraries and linkers,
    # and the compiler's auxiliary binaries. Rust docs and other targets are
    # deliberately excluded; adding a new proof target needs a new pin/scope.
    return inventory(root, roots=('bin', 'libexec', 'lib/rustlib/' + target),
                     top_files=('lib',))


def capture(temp):
    """Authenticate selected inputs and return the identity for this invocation."""
    temp = Path(temp).resolve()
    require(type(CLOSURE['schema']) is int and CLOSURE['schema'] == 2
            and CLOSURE['version'] == PIN['version']
            and CLOSURE['target'] == PIN['target']
            and CLOSURE['rust_toolchain'] == PIN['rust_toolchain'],
            'Kani closure pin does not match the verifier pin')
    require(PIN.get('home_dir') == 'kani-fixed-home', 'Only the reviewed corrected Kani home is supported')
    backend = CLOSURE.get('backend')
    require(type(backend) is dict and set(backend) == {'source_commit', 'patch_sha256', 'sha256', 'size'}
            and all(type(backend[name]) is str and re.fullmatch(r'[0-9a-f]{64}', backend[name])
                    for name in ('patch_sha256', 'sha256'))
            and type(backend['source_commit']) is str and re.fullmatch(r'[0-9a-f]{40}', backend['source_commit'])
            and type(backend['size']) is int and backend['size'] > 0,
            'Incomplete or malformed corrected backend pin')
    require(PATCH.is_file() and not PATCH.is_symlink() and file_hash(PATCH) == backend['patch_sha256'],
            'Corrected backend source patch differs from its reviewed pin')
    home = temp / 'rustup'
    require(home.is_dir() and not home.is_symlink(),
            'Kani requires a real private Rustup home, not a shared-home symlink')
    provisioned = home / 'toolchains' / PIN['rust_toolchain']
    require((provisioned / 'bin/rustc').is_file(),
            'Kani proof toolchain absent; implicit installation is not permitted')
    name = 'kani-' + PIN['version']
    selected_home = temp / PIN['home_dir']
    require(selected_home.is_dir() and {path.name for path in selected_home.iterdir()} == {name},
            'Kani home must contain only the selected release; setup markers or extra entries are forbidden')
    required = selected_home / name
    require(required.is_dir(), 'Missing corrected Kani installation; integration owner must provision it')
    release = required.resolve(strict=True)
    require(release.is_dir(), 'Missing Kani release installation')
    rust = (release / 'toolchain').resolve(strict=True)
    require(rust == provisioned.resolve(),
            'Kani sysroot and private Rustup pin refer to different toolchains')
    archive = temp / (name + '.tar.gz')
    require(archive.is_file(), 'Missing authenticated Kani release archive')
    archive_bytes = archive.read_bytes()
    require(hashlib.sha256(archive_bytes).hexdigest() == PIN['bundle_sha256'],
            'Kani release archive differs from its published content pin')
    expected = release_inventory(archive_bytes, name)
    del archive_bytes
    base_release = digest(expected)
    original = expected.get('bin/cbmc')
    require(original is not None and original[:2] == ('F', True), 'Archive lacks the executable CBMC base')
    require(backend['sha256'] != original[3], 'Corrected backend must replace the archived backend')
    expected['bin/cbmc'] = ('F', True, backend['size'], backend['sha256'])
    actual = inventory(release, exclude=('toolchain',))
    require(actual == expected, 'Installed Kani tree differs from archive plus its exact corrected backend')
    require((release / 'rust-toolchain-version').read_text().strip() == PIN['rust_toolchain'],
            'Kani release requests a different Rust toolchain')
    native = rust_inventory(rust, PIN['target'])
    launchers = (temp / 'kani-launcher/bin').resolve(strict=True)
    launcher = inventory(launchers)
    require(digest(native) == CLOSURE['native_rust_sha256'],
            'Native proof compiler/sysroot differs from its reviewed content pin')
    require(digest(launcher) == CLOSURE['launcher_sha256'],
            'Kani bootstrap launchers differ from their reviewed content pin')
    return {
        'schema': 2,
        'version': PIN['version'],
        'target': PIN['target'],
        'rust_toolchain': PIN['rust_toolchain'],
        'archive_sha256': PIN['bundle_sha256'],
        'base_release_sha256': base_release,
        'release_sha256': digest(actual),
        'backend': {**backend, 'version': PIN['cbmc_version'],
                    'base_sha256': original[3], 'base_size': original[2]},
        'native_rust_sha256': digest(native),
        'launcher_sha256': digest(launcher),
        'release_files': sum(value[0] == 'F' for value in actual.values()),
        'native_rust_files': sum(value[0] == 'F' for value in native.values()),
        'launcher_files': sum(value[0] == 'F' for value in launcher.values()),
        'paths': {'home': str(selected_home.resolve(strict=True)),
                  'release': str(release), 'native_rust': str(rust),
                  'launchers': str(launchers), 'archive': str(archive.resolve())},
    }


def verify(identity, temp):
    """Recheck actual content at consumption; do not trust a saved receipt."""
    require(type(identity) is dict
            and json.dumps(identity, sort_keys=True) == json.dumps(capture(temp), sort_keys=True),
            'Kani tool inputs changed since admission')


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--temp', type=Path, default=HERE.parents[1] / 'tmp')
    options = parser.parse_args()
    print(json.dumps(capture(options.temp), indent=2))
