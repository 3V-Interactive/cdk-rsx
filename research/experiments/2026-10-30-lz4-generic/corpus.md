# Generic compression corpus, 30 October 2026

`manifest.json` contains 18 exact input files and their independent native-registry
LZ4 reference blocks. Paths are relative to this directory. Each row records the
population, exact byte length and SHA-256 of both raw and encoded bytes. Inputs
are public repository material or explicitly synthetic data, not captured user
traffic. No product sources are modified by this corpus.

| Family | Exact raw sizes | Construction |
| --- | --- | --- |
| `docs` | 128 / 2,048 / 65,536 / 1,048,576 B | Prefixes of 177 distinct frozen repository documents: ordinary Markdown prose, tables, contracts, code examples and provenance notes from Newstack, its SDK, and neighboring Takt. |
| `forum-json` | 128 / 2,048 / 65,536 / 1,048,576 B | Valid JSON arrays of synthetic posts; ids, authors, timestamps, threads, likes and discussion text vary deterministically. Larger inputs use eight topic templates with varied per-post follow-ups. |
| `random` | 128 / 2,048 / 65,536 / 1,048,576 B | SHA-256 counter-stream bytes with a fixed public seed. These are reproducible pseudorandom binary data; the reference LZ4 blocks expand rather than compress. |
| `repetitive-log` | 128 / 2,048 / 65,536 / 1,048,576 B | An intentionally repetitive fixed eight-line synthetic structured-log period. This is a repetition stress input, not a realistic varied log capture. |
| `wasm-compression-bench` | 302,782 B | Complete optimized featureless selected LZ4 performance fixture module. |
| `wasm-callback-probe` | 1,652,427 B | Complete actual callback-probe fixture module from the selected recovery artifact. |

Documentation prefixes can end inside a document or word. If a prefix ends
inside a UTF-8 code point, only that incomplete code point is replaced by spaces
to keep exact length and valid UTF-8; the manifest records the padding. No
document stream is repeated to reach the largest size. Source snapshots and
their ordered hashes are in `fixture-sources/index.json`.

JSON retains complete records and optionally a shorter final record, then adds
legal trailing JSON whitespace. The 128-byte case contains one compact post
and 18 whitespace bytes. The larger cases contain 5, 154 and 2,452 posts;
their respective whitespace padding is 0, 0 and 78 bytes. The final structured
log line can be partial. Neither JSON nor Wasm bytes are blindly truncated.

Both `.wasm` files start with `0061736d01000000` (Wasm magic and version 1), are
unwrapped binary modules, and retain every original section exactly. They are
not gzip artifacts, text files, stripped variants or size-limited samples.
Their original artifact paths, source commits, features, original manifest
hashes and custom-section names/sizes are recorded in the corpus manifest.
The compression fixture includes 44,525 B of `name` custom-section payload;
the callback fixture includes 399,623 B. These complete-file populations should
not be described as code-only Wasm. Full Fourcans was not selected because its
complete 3.67 MB image exceeds the fixture's 2,000,000-byte admission limit.

The original complete-module hashes are:

```text
09ddbe6766522d6278a09772cb9e4bfda71678431f4399804356faa35ce75912  wasm-compression-bench
974e3a70269135d1dd26050f52a69975e13ea223b3f94066fec5751cee41004d  wasm-callback-probe
```

Reproduce using the frozen local source snapshots and the existing independent
registry `lz4_flex` 0.14.0 oracle; no compiler or server is needed:

```sh
python3 /srv/shared/code/newstack/playground/lz4-generic-20261030/corpus/generate.py
```

Pass `--oracle /absolute/path/to/compression-oracle` to select the same executable
at another path. `generation.json` hashes the executable, generator and source
index. Every generation independently decodes every LZ4 block and compares all
raw bytes. `--snapshot-sources` is only for deliberately capturing a new corpus
from live repository files; ordinary reproduction uses the preserved snapshots.
LZ4 files are standard raw blocks, without a frame or prepended size. Gzip
variants and measured instruction/cycle results are the separate benchmark
runner's responsibility. This directory alone makes no performance claim.
