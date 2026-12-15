"""Deterministic public OpenSSL inputs for the installed ML-DSA group comparison."""
from pathlib import Path
import sys

from inputs import generate


def groups(out):
    out.mkdir()
    for name, keys in (("distinct", 500), ("one-key", 1), ("interleaved", 13),
                       ("two", 42), ("three", 28)):
        generate(out, "ml-" + name, keys)
    # Copy complete signed records. One shared key among interleaved singletons.
    stride = 1312 + 36 + 2420
    mixed = bytearray((out / "ml-distinct").read_bytes())
    common = (out / "ml-one-key").read_bytes()
    for start in range(0, len(mixed), 3 * stride):
        mixed[start:start + stride] = common[start:start + stride]
    (out / "ml-mixed").write_bytes(mixed)


if __name__ == "__main__":
    groups(Path(sys.argv[1]))
