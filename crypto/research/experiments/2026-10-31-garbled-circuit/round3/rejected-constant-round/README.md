# Rejected constant-round AES candidate

Correctness screening passed all 88 populations and matched every retained final001 output transcript. The compile-known public-zero round specialization was not promoted: it worsened equality garbling and increased prepared module size, without a clear whole-GC benefit. Main source was restored to the separately qualified final001 implementation; no alternative production branch is retained.

Actual N=1000 instruction costs per operation/query (retained final001 → rejected candidate):

| Function | Raw body | Whole checked update | Whole change |
| --- | --- | --- | --- |
| aes-block | 5,347.335 → 5,238.335 | 6,745.768 → 6,636.768 | -109.000 |
| gate-hash | 5,922.335 → 5,693.335 | 7,319.292 → 7,090.292 | -229.000 |
| and-garble | 9,391.337 → 9,383.337 | 39,472.581 → 39,072.581 | -400.000 |
| and-evaluate | 6,951.103 → 6,853.103 | 8,349.820 → 8,251.820 | -98.000 |
| eq8-garble-gate-only | 67,154.343 → 67,332.343 | 109,106.878 → 109,162.878 | +56.000 |
| eq8-evaluate-gate-only | 36,389.180 → 36,267.180 | 42,922.377 → 42,800.377 | -122.000 |

Prepared Wasm grows 542,043 → 576,359 bytes: +34,316 bytes (6.33%). Equality garbling whole cost rises by 56 instructions/query; evaluator falls by 122. These are measured function fixture updates, not a full OT protocol or an inferred application mix.

[Complete JSON](results/results.json), [CSV](results/results.csv), [correctness](results/correctness.json), [exact changed frozen sources](artifact/changed-source.json.gz), [proposal/model](proofs/README.md), [all 712 trace hashes](all-trace-hashes.json.gz) and [manifest](manifest.json) preserve this rejected experiment. The prepared Wasm gzip is a storage copy; original transport identities remain in the installation receipt. Raw/debug/source archives and full trace captures remain local at the original run. No failure evidence or original file was removed.

Original immutable run: `/srv/shared/code/newstack/playground/gc-20261031/round3-const-round-001`. This screening artifact does not inherit the independent final001 source audit: its source proposal/model and actual runner PASS are distinct qualification scopes.
