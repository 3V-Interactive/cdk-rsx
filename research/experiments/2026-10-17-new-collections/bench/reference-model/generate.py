#!/usr/bin/env python3
"""Independent Bloom goldens: upstream C hashing and a Python set of bit IDs."""
from pathlib import Path
import ctypes
import hashlib
import json
import shutil
import subprocess
import tempfile
import urllib.request

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
URL = "https://raw.githubusercontent.com/Cyan4973/xxHash/v0.8.3/xxhash.h"
HEADER_SHA = "17973c0dc49d9854ca26caa191f0e12f7a424b68858d9a78de3860d959d85e4b"
MASK = (1 << 64) - 1
SALTS = [0x47b6137b, 0x44974d91, 0x8824ad5b, 0xa2b7289d,
         0x705495c7, 0x2df1424b, 0x9efc4947, 0x5c6bfb31]


def main():
    header = urllib.request.urlopen(URL).read()
    assert hashlib.sha256(header).hexdigest() == HEADER_SHA
    temporary = Path(tempfile.mkdtemp(prefix="bloom-reference-", dir=ROOT / "ver1/tmp"))
    try:
        (temporary / "xxhash.h").write_bytes(header)
        library = temporary / "reference.so"
        subprocess.run(["gcc", "-O2", "-shared", "-fPIC", "-I", str(temporary),
                        str(HERE / "xxhash_integer.c"), "-o", str(library)], check=True)
        reference = ctypes.CDLL(str(library))
        hash_integer = reference.reference_hash_integer
        hash_integer.argtypes = [ctypes.c_uint64]
        hash_integer.restype = ctypes.c_uint64

        def probes(key, blocks):
            value = hash_integer(key)
            value = ((value ^ (value >> 30)) * 0xbf58476d1ce4e5b9) & MASK
            value = ((value ^ (value >> 27)) * 0x94d049bb133111eb) & MASK
            value ^= value >> 31
            block = ((value >> 32) * blocks) >> 32
            return [block * 256 + lane * 32 +
                    (((value & 0xffffffff) * salt) & 0xffffffff) // (1 << 27)
                    for lane, salt in enumerate(SALTS)]

        rows = []
        for size in [64, 100, 1100, 10_000, 100_000]:
            blocks = (size * 12 + 255) // 256
            occupied = set()
            for key in range(size):
                occupied.update(probes(key, blocks))
            positives = [key for key in range(size, size + 4096)
                         if all(bit in occupied for bit in probes(key, blocks))]
            rows.append({"capacity": size, "bit_capacity": blocks * 256,
                         "set_bits": len(occupied), "blocks": blocks, "seed": 0,
                         "absent_domain": [size, size + 4096],
                         "observed_positives": positives})
        record = {
            "source_url": URL, "source_sha256": HEADER_SHA,
            "reference_c_sha256": hashlib.sha256((HERE / "xxhash_integer.c").read_bytes()).hexdigest(),
            "mapping": "XXH64(u64 little-endian,seed0); RSX seed0 SplitMix64 finalizer; multiply-high block selector; Parquet eight salts; independent Python occupied-position set",
            "sizes": rows,
            "hash_vectors": {str(key): hash_integer(key) for key in
                             [0, 1, 99, 100, 1100, 10000, 100000, 100123, 2**64 - 1]},
        }
        (HERE / "bloom-reference.json").write_text(json.dumps(record, indent=2) + "\n")
    finally:
        shutil.rmtree(temporary)


if __name__ == "__main__":
    main()
