#!/usr/bin/env python3
"""Cross-check the selected Rust hash function against upstream's C reference.

This compiles two tiny native libraries in the review directory, without Cargo
or any shared target. It is an algorithm check, not a collection/IC measurement.
"""
import ctypes
import datetime
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import urllib.request

ROOT = Path('/srv/shared/code/icrustmem')
OUT = ROOT / 'playground/minima-collections-20261021/results/review/xxh64'
SOURCE = ROOT / 'playground/minima-collections-20261021/worktrees/filters/ver1/crates/cdk-rsx-collections-minima/src/hash.rs'
URL = 'https://raw.githubusercontent.com/Cyan4973/xxHash/v0.8.3/xxhash.h'
sha = lambda data: hashlib.sha256(data).hexdigest()
OUT.mkdir(parents=True, exist_ok=True)
(OUT / 'tmp').mkdir(exist_ok=True)
env = dict(os.environ, TMPDIR=str(OUT / 'tmp'))
header = urllib.request.urlopen(URL, timeout=30).read()
(OUT / 'xxhash-v0.8.3.h').write_bytes(header)
original = SOURCE.read_bytes()
source = original.decode()
function = source[source.index('pub(crate) fn xxh64('):source.index('\n#[cfg(test)]')]
rust = function + '''
#[unsafe(no_mangle)]
pub unsafe extern "C" fn check_rust(input: *const u8, len: usize, seed: u64) -> u64 {
    xxh64(unsafe { std::slice::from_raw_parts(input, len) }, seed)
}
'''
(OUT / 'selected-hash.rs').write_text(rust)
(OUT / 'reference.c').write_text('''#define XXH_INLINE_ALL
#include "xxhash-v0.8.3.h"
#include <stdint.h>
uint64_t check_reference(const void *input, size_t len, uint64_t seed) {
    return XXH64(input, len, seed);
}
''')
rustc = ROOT / 'ver1/.rustup/toolchains/nightly-2026-10-15-x86_64-unknown-linux-gnu/bin/rustc'
assert rustc.is_file(), rustc
commands = [
    ['cc', '-O2', '-fPIC', '-shared', str(OUT / 'reference.c'), '-o', str(OUT / 'reference.so')],
    [str(rustc), '--edition=2024', '--crate-type=cdylib', '-O', str(OUT / 'selected-hash.rs'), '-o', str(OUT / 'selected-hash.so')],
]
for command in commands:
    subprocess.run(command, env=env, cwd=OUT, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
reference = ctypes.CDLL(str(OUT / 'reference.so')).check_reference
selected = ctypes.CDLL(str(OUT / 'selected-hash.so')).check_rust
for function in [reference, selected]:
    function.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_uint64]
    function.restype = ctypes.c_uint64
cases = []
def check(data, seed, label):
    buffer = ctypes.create_string_buffer(data)
    expected = reference(buffer, len(data), seed)
    actual = selected(buffer, len(data), seed)
    assert actual == expected, (label, len(data), seed, actual, expected)
    cases.append({'label': label, 'bytes': len(data), 'seed': str(seed),
                  'inputSha256': sha(data), 'hash': f'{actual:016x}'})
lengths = list(range(66)) + [95, 96, 97, 127, 128, 129, 255, 256, 257, 511, 512, 513, 1023, 1024, 1025, 4095, 4096]
for length in lengths:
    for seed in [0, 1, 0x123456789abcdef0]:
        for pattern, data in [('zero', bytes(length)), ('incrementing', bytes(i % 256 for i in range(length))),
                              ('mixed', bytes((i * 131 + 17) % 256 for i in range(length)))]:
            check(data, seed, pattern)
random_source = random.Random(20261021)
for index in range(1000):
    length = random_source.randrange(4097)
    check(random_source.randbytes(length), random_source.getrandbits(64), 'random-' + str(index))
report = {'status': 'PASS', 'recordedUtc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
          'source': str(SOURCE), 'sourceSha256': sha(original),
          'reference': {'url': URL, 'bytes': len(header), 'sha256': sha(header),
                        'license': 'Original upstream BSD-2-Clause header retained'},
          'compiler': subprocess.check_output([str(rustc), '-vV'], text=True),
          'commands': commands, 'cases': cases,
          'scope': 'Independent native Rust-vs-upstream-C XXH64 algorithm check. No Cargo, shared target, SDK canister, or IC measurement.'}
(OUT / 'result.json').write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps({'status': 'PASS', 'vectors': len(cases), 'sourceSha256': sha(original),
                  'referenceHeaderSha256': sha(header)}))
