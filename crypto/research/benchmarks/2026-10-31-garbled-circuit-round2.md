# Portable crypto function costs — round 2

The GC default remains batched AES64 with the two-word GF doubling improvement. AES32 helps evaluation but substantially worsens garbling. The separate SIMD ChaCha8/12 profiles improve bulk PRG costs; they have different randomness contracts from the frozen BLAKE3 GC suite.

All figures are actual prepared Wasm64 updates on the same pinned PocketIC normal13 binary, with two freshly staged samples per population. The table reports raw Counter 0 body, complete checked update, and page fees in **IC instructions**. Page fees are already included in whole updates. No harness subtraction, extrapolation from N=1, or native timing is used. Values are rounded to 0.1; exact totals, controls and every sample remain in JSON.

Current function costs:

| Function/profile | Actual invocations | Cost unit | Raw body | Whole update | Page fees |
| --- | --- | --- | --- | --- | --- |
| GC xor | 1,000 | per operation/query | 154.3 | 1,552.6 | 400.0 |
| GC gf-double | 1,000 | per operation/query | 174.3 | 1,571.0 | 400.0 |
| GC aes-setup | 1,000 | per operation/query | 18,801.3 | 28,961.8 | 2,080.0 |
| GC aes-block | 1,000 | per operation/query | 7,716.3 | 9,114.8 | 400.0 |
| GC gate-hash | 1,000 | per operation/query | 8,352.3 | 9,749.3 | 400.0 |
| GC and-garble | 1,000 | per operation/query | 10,623.3 | 50,560.6 | 640.0 |
| GC and-evaluate | 1,000 | per operation/query | 9,334.3 | 10,733.1 | 480.0 |
| GC prg-init | 1,000 | per operation/query | 8,339.3 | 11,846.6 | 720.0 |
| GC prg-session-init | 1,000 | per operation/query | 6,470.3 | 10,160.6 | 560.0 |
| GC prg-session-stream | 1,000 | per operation/query | 1,491.3 | 4,998.6 | 720.0 |
| GC prg-secret32 | 1,000 | per operation/query | 2,419.3 | 4,184.6 | 560.0 |
| GC eq8-garble-gate-only | 1,000 | per operation/query | 99,160.3 | 171,939.0 | 2,640.0 |
| GC eq8-evaluate-gate-only | 1,000 | per operation/query | 67,135.3 | 73,668.5 | 2,880.0 |
| Generic aes32-block | 1,000 | per real AES block | 7,060.4 | 11,335.9 | 720.0 |
| Generic aes32-pair | 1,000 | per real AES block | 3,654.7 | 5,987.0 | 320.0 |
| Generic aes32-four | 1,000 | per real AES block | 3,586.1 | 5,071.3 | 160.0 |
| game-prg-chacha8-v1.secret32 (SIMD) | 1,000 | per 32-byte derivation | 2,042.4 | 4,644.0 | 560.0 |
| game-prg-chacha12-v1.secret32 (SIMD) | 1,000 | per 32-byte derivation | 2,316.4 | 4,917.9 | 560.0 |
| control-prg-chacha20-v1.secret32 (SIMD) | 1,000 | per 32-byte derivation | 2,862.4 | 5,463.5 | 560.0 |
| GC BLAKE3 fill 16 B | 1 | per actual fill | 1,834.0 | 334,749.0 | 320,000.0 |
| GC BLAKE3 fill 128 B | 1 | per actual fill | 3,065.0 | 340,447.0 | 320,000.0 |
| GC BLAKE3 fill 1,024 B | 1 | per actual fill | 13,691.0 | 386,101.0 | 320,000.0 |
| GC BLAKE3 fill 65,536 B | 1 | per actual fill | 986,643.0 | 3,939,149.0 | 560,000.0 |
| GC BLAKE3 fill 1,048,576 B | 1 | per actual fill | 15,774,483.0 | 58,019,758.0 | 4,160,000.0 |
| game-prg-chacha8-v1 fill 16 B | 1 | per actual fill | 1,224.0 | 334,012.0 | 320,000.0 |
| game-prg-chacha8-v1 fill 128 B | 1 | per actual fill | 1,722.0 | 339,167.0 | 320,000.0 |
| game-prg-chacha8-v1 fill 1,024 B | 1 | per actual fill | 8,702.0 | 380,964.0 | 320,000.0 |
| game-prg-chacha8-v1 fill 65,536 B | 1 | per actual fill | 683,790.0 | 3,635,936.0 | 560,000.0 |
| game-prg-chacha8-v1 fill 1,048,576 B | 1 | per actual fill | 10,932,750.0 | 53,177,771.0 | 4,160,000.0 |
| game-prg-chacha12-v1 fill 16 B | 1 | per actual fill | 1,498.0 | 334,286.0 | 320,000.0 |
| game-prg-chacha12-v1 fill 128 B | 1 | per actual fill | 2,270.0 | 339,609.0 | 320,000.0 |
| game-prg-chacha12-v1 fill 1,024 B | 1 | per actual fill | 11,998.0 | 384,260.0 | 320,000.0 |
| game-prg-chacha12-v1 fill 65,536 B | 1 | per actual fill | 894,734.0 | 3,846,880.0 | 560,000.0 |
| game-prg-chacha12-v1 fill 1,048,576 B | 1 | per actual fill | 14,307,854.0 | 56,552,981.0 | 4,160,000.0 |
| control-prg-chacha20-v1 fill 16 B | 1 | per actual fill | 2,044.0 | 334,938.0 | 320,000.0 |
| control-prg-chacha20-v1 fill 128 B | 1 | per actual fill | 3,366.0 | 340,705.0 | 320,000.0 |
| control-prg-chacha20-v1 fill 1,024 B | 1 | per actual fill | 18,590.0 | 390,821.0 | 320,000.0 |
| control-prg-chacha20-v1 fill 65,536 B | 1 | per actual fill | 1,316,622.0 | 4,268,768.0 | 560,000.0 |
| control-prg-chacha20-v1 fill 1,048,576 B | 1 | per actual fill | 21,058,062.0 | 63,303,189.0 | 4,160,000.0 |

GC and generic AES32 rows above use the new GC64 image; the generic AES32 calls still execute the separate u32 backend. One/two/four-block AES calls process 1000/2000/4000 real blocks, so their per-block denominators are explicit. A one-block AES32 call includes one zero dummy lane; a pair has two real blocks and four blocks use two pairs. The full [79-population GC64 JSON](../experiments/2026-10-31-garbled-circuit/round2/ic/optimized-results/results.json) and [79-population AES32 JSON](../experiments/2026-10-31-garbled-circuit/round2/ic/aes32-results/results.json) retain every requested batch and size.

Cached AES/hash/AND rows exclude schedule construction; `aes-setup` measures construction and retention separately. Equality garbling includes fresh per-query BLAKE3 PRG construction. Prepared-prefix stream construction is distinct from the actual `prg-secret32` work. The [fixture contract](../../bench/garbled-circuit/README.md) records staging and verification boundaries.

The frozen GC suite is `c93cec6c2f3fd4e73d9928f5a2634786706b6691feddc055e990e1a6e00f0daf`. The three standalone profiles are `game-prg-chacha8-v1`, `game-prg-chacha12-v1` and `control-prg-chacha20-v1`; their GC suite IDs are null. Each derives one session key under its own BLAKE3 context and uses `LE64(query) || purpose || [0;3]` as the IETF nonce. The generic AES profile is `rustcrypto-aes128-fixslice32-v1`. SIMD preserves each named profile's exact bytes; it does not make ChaCha comply with the BLAKE3 GC contract. ChaCha8/12 remain explicitly experimental reduced-round choices.

Before/after GC comparison at N=1000, per actual operation/query:

| GC operation | Prior → new body | Body reduction | Prior → new whole | Whole reduction |
| --- | --- | --- | --- | --- |
| gf-double | 384.3 → 174.3 | 54.64% | 1,781.0 → 1,571.0 | 11.79% |
| and-garble | 11,347.3 → 10,623.3 | 6.38% | 51,992.6 → 50,560.6 | 2.75% |
| and-evaluate | 9,511.3 → 9,334.3 | 1.86% | 10,910.1 → 10,733.1 | 1.62% |
| eq8-garble-gate-only | 104,228.3 → 99,160.3 | 4.86% | 178,055.0 → 171,939.0 | 3.43% |
| eq8-evaluate-gate-only | 68,183.3 → 67,135.3 | 1.54% | 74,716.5 → 73,668.5 | 1.40% |

GF doubling saves exactly 210 body instructions per operation in this N=1000 measurement; its whole-call total falls by 210,000 with unchanged page fees. The other rows compare complete qualified artifacts; they do not isolate every compiler/layout effect.

AES32 is not the garbler default. Against matched GC64 at N=1000:

| GC operation | AES64 → AES32 body | Body change | AES64 → AES32 whole | Whole change |
| --- | --- | --- | --- | --- |
| and-garble | 10,623.3 → 18,102.3 | +70.40% | 50,560.6 → 55,587.6 | +9.94% |
| and-evaluate | 9,334.3 → 8,721.3 | -6.57% | 10,733.1 → 10,120.1 | -5.71% |
| eq8-garble-gate-only | 99,160.3 → 151,513.3 | +52.80% | 171,939.0 → 220,001.0 | +27.95% |
| eq8-evaluate-gate-only | 67,135.3 → 62,844.3 | -6.39% | 73,668.5 → 69,377.5 | -5.82% |

Positive changes are additional cost. AES32's evaluator savings do not offset its substantial garbler regression for the selected shared GC backend.

The nine matched scalar-to-SIMD PRG improvements use identical profile IDs, keys, nonces, output bytes and actual sizes:

| Profile/population | Scalar → SIMD body | Body reduction | Scalar → SIMD whole | Whole reduction |
| --- | --- | --- | --- | --- |
| game-prg-chacha8-v1 N1000 secret32, per query | 2,655.4 → 2,042.4 | 23.09% | 5,258.1 → 4,644.0 | 11.68% |
| game-prg-chacha8-v1 64 KiB actual fill | 1,403,657.0 → 683,790.0 | 51.29% | 4,355,848.0 → 3,635,936.0 | 16.53% |
| game-prg-chacha8-v1 1 MiB actual fill | 22,450,697.0 → 10,932,750.0 | 51.30% | 64,695,763.0 → 53,177,771.0 | 17.80% |
| game-prg-chacha12-v1 N1000 secret32, per query | 3,191.4 → 2,316.4 | 27.42% | 5,793.9 → 4,917.9 | 15.12% |
| game-prg-chacha12-v1 64 KiB actual fill | 1,952,521.0 → 894,734.0 | 54.18% | 4,904,712.0 → 3,846,880.0 | 21.57% |
| game-prg-chacha12-v1 1 MiB actual fill | 31,232,521.0 → 14,307,854.0 | 54.19% | 73,477,693.0 → 56,552,981.0 | 23.03% |
| control-prg-chacha20-v1 N1000 secret32, per query | 4,261.4 → 2,862.4 | 32.83% | 6,863.6 → 5,463.5 | 20.40% |
| control-prg-chacha20-v1 64 KiB actual fill | 3,050,249.0 → 1,316,622.0 | 56.84% | 6,002,515.0 → 4,268,768.0 | 28.88% |
| control-prg-chacha20-v1 1 MiB actual fill | 48,796,169.0 → 21,058,062.0 | 56.84% | 91,041,341.0 → 63,303,189.0 | 30.47% |

The short-secret cross-profile result needs both columns: BLAKE3 uses 2,419.3 body / 4,184.6 whole instructions per query, while SIMD ChaCha8 uses 2,042.4 body / 4,644.0 whole. The fixture post-checks and output layouts differ. A lower SIMD ChaCha8 body is therefore **not an end-to-end win** for the checked secret32 update; the measured whole update is higher. Session preparation is outside these bodies, and secret32 includes stream construction, overwrite and per-query retirement. Bulk fills stage the stream.

Qualification and accounting:

- The new primary images pass 79 complete populations each; the SIMD image passes its 24 selected PRG populations. Every body and separate empty harness has two fresh samples. The previous qualified optimized image has 46 populations.
- All new images pass 65,536 native equality pairs, 1024 actual-Wasm equality pairs, 64 BLAKE3 byte cases, 44 game-PRG cases and 32 AES cases. Native game/AES outputs additionally match maintained RustCrypto oracles; the byte probes cover profile domains, nonzero-buffer overwrite, chunks, canaries, positions and atomic counter-limit rejection.
- Bodies include typed loops, black-box barriers, output writes, helper retirement and faults between Counter 0 probes. Retained-output verification, checksums, wrappers/replies and cleanup remain in whole updates. A garbling fixture's whole update also evaluates its output after timing, so it is not pure Alice protocol cost.
- OT and full private-protocol IC rows remain 52 explicit BLOCKED rows with null costs, not measured zeroes. No network payload/framing/round counts were measured. Required wall-clock median/p95 and peak-live-heap fields remain null. The standalone OT fuel evidence uses a different meter.

Evidence and exact identities:

- [Prior optimized results](../experiments/2026-10-31-garbled-circuit/ic-optimized/optimized-results/results.json), [correctness](../experiments/2026-10-31-garbled-circuit/ic-optimized/optimized-results/correctness.json), [artifact receipt](../experiments/2026-10-31-garbled-circuit/ic-optimized/optimized-results/artifact.json): features `batched-aes,prg-simd,prg-xof4`; Wasm SHA256 `d39a7c0bfcc86be1db9dd7f4535e35d6e7eff0582bf4b66c25baa8737d86fcdb`; canonical manifest SHA256 `324b70b5f5a562379410c19a30dc32022a5bc58a2dc3cb1987008b7b4b2cbd1e`.
- [New GC64 results](../experiments/2026-10-31-garbled-circuit/round2/ic/optimized-results/results.json), [correctness](../experiments/2026-10-31-garbled-circuit/round2/ic/optimized-results/correctness.json), [artifact receipt](../experiments/2026-10-31-garbled-circuit/round2/ic/optimized-results/artifact.json): features `batched-aes,prg-simd,prg-xof4`; Wasm SHA256 `eef1e7e11d15941741a67d46048310baeaf1f4a25168b4758926b9fb5a31acb3`; canonical manifest SHA256 `b63f7896f9a55bfd38bd70702ed66961af8712250a24b36c7247e7c2ea7ae22e`.
- [New AES32 candidate results](../experiments/2026-10-31-garbled-circuit/round2/ic/aes32-results/results.json), [correctness](../experiments/2026-10-31-garbled-circuit/round2/ic/aes32-results/correctness.json), [artifact receipt](../experiments/2026-10-31-garbled-circuit/round2/ic/aes32-results/artifact.json): features `aes32,prg-simd,prg-xof4`; Wasm SHA256 `47e2b08c4b5c47097ee86c8f2801cdf67c01a9353a72591c3e2fb56408287e11`; canonical manifest SHA256 `595197517f9a20851fc66d0503b5c3e719bd0328adccceba8180d4953ad8b21d`.
- [Game PRG SIMD results](../experiments/2026-10-31-garbled-circuit/round2/game-simd/results/results.json), [correctness](../experiments/2026-10-31-garbled-circuit/round2/game-simd/results/correctness.json), [artifact receipt](../experiments/2026-10-31-garbled-circuit/round2/game-simd/results/artifact.json): features `batched-aes,game-prg-simd,prg-simd,prg-xof4`; Wasm SHA256 `5f383e77af9e400a4ad3c50c7aa4fb6d1b757f6f6581fb24bb8bb9e864e7f578`; canonical manifest SHA256 `bff069f7f2678a77422dd15d83353c88f9480a419557aec2cd8cb2b571fa153c`.

Prior source-receipt parent commit: `b5a40b12f69e2acec90edf7c94fa9d1929716794`. New artifacts' parent commit: `99ada217533ca4c9f203bc43cbefb48182e75d15`. SDK: `d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`. Exact dirty inputs and debug/source identities are pinned by each canonical manifest; parent commits alone are not the full artifact identity. PocketIC executable SHA256: `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. All images use prepared wasm64 typed-root release builds with primary instrumentation disabled.

Curated [round-2 IC evidence](../experiments/2026-10-31-garbled-circuit/round2/ic/manifest.json) preserves the full 79-population JSON/CSV and counter image. The [SIMD evidence](../experiments/2026-10-31-garbled-circuit/round2/game-simd/results/results.json) is under `round2/game-simd`; complete original artifact/source/trace paths remain historical receipts:

- Prior optimized: `/srv/shared/code/newstack/playground/gc-20261031/final-round-001/optimized-results`.
- New GC64: `/srv/shared/code/newstack/playground/gc-20261031/round2-001/optimized-results`.
- New AES32 candidate: `/srv/shared/code/newstack/playground/gc-20261031/round2-001/aes32-results`.
- Game PRG SIMD: `/srv/shared/code/newstack/playground/gc-20261031/game-simd-001/results`.

Regenerate from the curated JSON without Cargo or a server:

```sh
python3 crypto/bench/garbled-circuit/report_round2.py --output crypto/research/benchmarks/2026-10-31-garbled-circuit-round2.md
```

The [report generator](../../bench/garbled-circuit/report_round2.py) accepts explicit `--prior`, `--gc`, `--aes32`, `--game-simd`, `--evidence-root` and optional `--json` paths. It rejects incomplete populations, mismatched runtime/features, wrong profiles and changed matched PRG checksums.
