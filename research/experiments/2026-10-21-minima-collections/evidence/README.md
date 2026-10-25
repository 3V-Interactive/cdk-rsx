# Minima evidence packet

The [sealed packet](minima-2026-10-21.tar.xz) is **33,672,272 bytes (32.11 MiB)**.
Its [manifest](packet.json) and [verification receipt](verification.json) pin
4,162 logical files / 12,123 byte objects. SHA256:
`d404e712fed07a8f6b8b2acde83d6f5666ed8f06292f71d986cdd90354a5cc34`.

Selected records are `ic-v3` and separately populated `ic-sketches-v5`;
qualified controls are `ic-v2` and `ic-sketches-v4`. The four-row / 128-update
Count-Min crossover is retained under `notes/count-min/crossover/`.
`ic-v1` remains a failed partial diagnostic. Earlier packaging containers were
removed after verification; their [check receipts](packaging-checks.json) remain.

`packet.json` pins the archive, index and verifier hashes. The
archive contains `index.json` and SHA256-named byte objects. Its index maps each
original logical path to an identity object or exact reconstruction recipe.
Source files deduplicate across canonical source archives; trace module
catalogs and charge rules deduplicate as exact JSON byte slices. Original gzip
headers and compression levels are retained. Every reconstructed logical file
must match its original byte count and SHA256, including the gzip bytes.

Use the supplied Python script with the recorded zlib version (1.3.1):

```sh
python3 -B packet.py verify --sidecar packet.json
python3 -B packet.py verify --sidecar packet.json --extract restored
python3 -B packet-selftest.py
```

Verification checks the archive hash, index hash, every included byte object,
all logical hashes/counts and safe unique relative paths. It needs no checkout
or network. Exact gzip reconstruction depends on the recorded DEFLATE encoder;
the uncompressed trace/source byte objects remain included. Extraction writes
original logical files without replacing existing files. The object staging
and optional reconstructed output need more disk than the compressed packet.
The small self-test checks portable identity/source/trace round trips and
rejection of corrupted archive/objects, wrong logical sizes, unsafe paths and
wrong gzip recipes.

Prepared normal/reject Wasms, Wire interfaces, manifests, source archives,
source-before/build/toolchain receipts, raw execution traces, run results,
independent audit/oracle sources and vectors, licenses and owner notes are
included. Earlier copied notes are retained under `checkpoint/` even if an
owner later revised a live note. Raw/debug Wasms and the native builder tool
are listed as external outputs by their canonical hashes. Downloaded papers,
unlicensed Ertl headers, PocketIC binaries/state/log caches, compiler binaries,
targets, dependency installations and caches are excluded. External input pins
and their limitations remain in the index and original receipts.

The preserved frozen sketch report has a Cuckoo prose error. The
[v4 control report](../../../benchmarks/minima/sketches-v4-control.md) states the
correction without rewriting original source or result hashes.
