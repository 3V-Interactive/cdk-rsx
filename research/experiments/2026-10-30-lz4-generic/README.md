# Generic LZ4 and gzip on IC Wasm64

The [generated report](../../benchmarks/bench-2026-10-30-lz4-gzip.md) compares
sizes and raw codec/whole validated-update instructions for 18 exact inputs,
batches 1 and 32, LZ4 and Rust gzip levels 1/6. There are 216 rows and 432
measured updates; both samples have identical counters. Whole updates retain
post-clock verification, including decompression of compression outputs.

Source `bc686ed4`, SDK `d0e53afc`, canonical Wasm
`84a6c4d5d8b655f67798b807749bb57e3261b19eee67267609bad6dfcbfb9e4a`.
Only benchmark code changed; the reusable LZ4 algorithm, SDK and RRT are unchanged.
[Build manifest](build-manifest.json) and [receipt](build-receipt.json) retain
original absolute paths. [Implementation](implementation.md) describes gzip
state allocation, bounded buffers and matched-stream verification.

[Corpus](corpus.md), [manifest](corpus-manifest.json) and
[archive receipt](corpus-archive.json) describe the exact docs, synthetic JSON,
pseudorandom bytes, repetitive log and two complete Wasm files. The
[archive](corpus.tar.gz) preserves their exact bytes and generator. Wasm name
sections are included; gzip framing and CRC are included, while LZ4 uses raw blocks.

[Single-operation audit](single-audit.json), [batch audit](batch32-audit.json)
and [gzip correctness audit](gzip-correctness-audit.json) independently validate
complete traces, output bytes, actual encoder/decoder stream pairing, page fees,
cycle ledgers and source identity. [Gzip cases](gzip-correctness.json) cover
four valid/empty cases and 26 malformed/output-bound rejections without traps.
All owned servers exited; no SDK/engine runtime behavior was changed.

The [summary](summary.json) and [CSV](summary.csv) separate body and whole
costs. The dated [summarizer](summarize.py) reproduces them from original local
results using its directory argument. Raw traces and full output files remain
under `playground/lz4-generic-20261030/results-{single,batch32}-002`; their exact
hashes/paths are in the receipts. Those local paths are not a portable raw-trace
archive and are not reinterpreted as fresh builds elsewhere.

Native and host logs are retained alongside this file. The first native attempt
had a test-only reference type mismatch, then passed after correction. Two first
host launches failed before instance creation because sparse setup removed an
owned dependency link; fresh launches passed after restoring that link. All
failures are preserved. No broad benchmark or wall-clock throughput claim is made.
