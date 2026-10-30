# Staged LZ4 baseline, 30 October 2026

The featureless extracted scalar baseline passed all 22 measured screen rows
and the actual installed-Wasm correctness gate. This is a benchmark baseline,
not a SIMD improvement or complete-application qualification.

Source is harness `314fea66273f754a09ffda6fe07ff5c262bf3dd7` with real SDK
checkout `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. The benchmark source
commits are `1699727f`, `0affbf59` and `314fea66`, after the common local
`unused_features` build integration fix (`39fd450f`, equivalent to root
`b465fbc1`). No SDK or neighboring implementation source changed in this lane.
The reusable algorithm remains registry-derived LZ4 0.14.0 with its upstream
license and source receipt. Its registry counterpart is a bench-only oracle.

Pinned native workspace tests passed four tests, including exact operation
counts, reused cohort versus single-slot checking, replacement refusal, actual
Wire bounds and bidirectional upstream block interoperability. Locked offline
full metadata, the native registry oracle/public Reactor producer and the
canonical debug build passed. The host matrix tests passed three tests. The
canonical featureless Wasm is 302,364 bytes; exact identities are in
[the summary](baseline-summary.json).

The actual-Wasm gate passed 8,128 cases in 17 bounded updates. Every one of
7,814 Wasm-produced compressed blocks was independently decoded by registry
upstream, and all decoded bytes/canaries were checked against original values.
The corpus includes offsets 1–31, all 256 input/output alignment pairs, lengths
around 16/32/48, table thresholds 65534/65535/65536, fast tokens, minimum match
lengths 4/5/6, every truncation of a valid block and all 256 initial token values.
The native oracle classified 314 adversarial cases; 313 reject and one valid
prefix is accepted with exact bytes. Baseline has no direct SIMD helper probes;
those belong to separate candidate correctness images. Canaries establish
observed write bounds, not the absence of reads beyond an initialized slice.

All screen calls perform exactly 32 codec operations with initialized reusable
cohort slots and check every result. Setup, reference staging, loop control,
one full warmup and each measured update have separate complete traces. A
prior call does not warm the next physical execution's page accounting. Each
compression cohort's bytes also match its exported first block, which the host
independently decodes upstream. Every decompression output equals the original.

Selected raw instruction totals follow; [the CSV](baseline.csv) contains every
row, output size, slot/scratch bytes, setup/warmup totals, latency and trace path.

| Input | Direction | Body Counter 0 | Whole update | Page instructions |
| --- | --- | ---: | ---: | ---: |
| repeat 128 B | compress | 406,971 | 982,103 | 320,000 |
| repeat 128 B | decompress | 40,509 | 540,163 | 320,000 |
| random 65,536 B | compress | 19,747,259 | 140,275,264 | 10,800,000 |
| random 65,536 B | decompress | 12,709,053 | 71,897,602 | 10,800,000 |
| packed 500 frames, 219,267 B | compress | 315,548,891 | 719,556,086 | 14,080,000 |
| packed 500 frames, 219,267 B | decompress | 148,087,101 | 345,258,626 | 21,280,000 |

The packed corpus uses the real current
`tripwire::encode_envelope(SharedBatch::from(Batch))` producer and an independent
upstream decoder to extract exact raw packed bytes. It contains mixed public
synthetic Request/Response/Notify/Event frames. Counts 1/8/32/128/500 produce
2,126/5,149/14,755/57,019/219,267 raw bytes. The 500-frame block compresses to
85,390 bytes. This is real packed framing with synthetic bodies, not captured
application traffic. Reuse its exact files for candidates.

The compression whole update includes local post-clock LZ4 decoding of every
output, bytewise original checks and bytewise first-output equivalence. A decoder
change can therefore improve this whole-call compression fixture without
changing its compression body. Decompression whole updates contain bytewise
checks after the timer. Report direction/body and whole call separately; these
whole calls are complete validated-fixture costs. Non-page instructions include
API, copies and computation. No page/control subtraction or extrapolation was
performed. Complete Heavy16 remains the application selection gate.

The original canonical artifact and raw results remain at:

- `/srv/shared/code/newstack/playground/lz4-simd-20261030/bench-baseline-artifact-001`
- `/srv/shared/code/newstack/playground/lz4-simd-20261030/bench-baseline-results-001`
- `/srv/shared/code/newstack/playground/lz4-simd-20261030/bench-evidence`

The [raw results archive](baseline-results.tar.gz) preserves exact traces,
input/output bytes, generated-runtime/host/source/server receipts, cycle
snapshots, native oracle, corpus and canonical build log. It excludes the owned
server executable, whose frozen original and SHA-256 are recorded. Archive
SHA-256 is `3eafa7d81037ac4ecbdf3a2dd24894c44b6e39d40ad90ceb657b89d41f66e0c7`.
The full canonical debug/source bundle remains in its original artifact directory;
absolute receipts were not moved or reinterpreted. The owned server shut down
cleanly and removed only its own temporary state. The Cargo/target/cache lease
was explicitly released before the Node measurement run.

The initial screen does not qualify every optional matrix dimension. Near-2 MiB
payloads, expanded batch sweeps, single-buffer diagnostics and direct helper
features are available in the runner and need their own actual-Wasm rows before
claims about those dimensions. The screen uses cohort buffers only, default
profiles 0 and one measured sample per row.
