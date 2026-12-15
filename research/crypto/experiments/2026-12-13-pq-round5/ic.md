# Direct and aggregate verification with changing claims

Only verification ran on local PocketIC. The [native worker](../../../../benches/crypto/lean-vm/fixture/README.md)
proved the same three disjoint 500-record windows per family as the Round 4
worker rebuilt for this study. We checked every statement and proof against
both native verifiers and compared the two output directories byte for byte.
Each IC request supplies an independently reconstructed list of expected
key and message pairs. The application must choose this list itself.

**At N256 choose direct clean XMSS for instruction and heap cost.**
Aggregating saves 297,854 request bytes at the median but adds about 74M
instructions on wasm64. At N400 the proof saves 23.31M instructions and
554,254 request bytes. It also commits 117 more 4 KiB heap pages per call.
If committed delta limits useful work between checkpoints, direct verification
can still be preferable. At the observed N400 medians, amortizing the
wasm64 preparation cost against instruction savings alone takes 307 calls.
The corresponding N500 figure is 75. These ratios ignore application storage,
waiting for signatures, prover cost, updates to the prepared program and
any workload outside these calls.

## Whole updates

Each pair is **clean direct / scoped clean proof**. Values are medians after
excluding the first call at each size. Only the first size starts cold.
Each size had nine updates per route on the same installation, three
different input windows in order, repeated three times. The three N500
windows have different canonical claims and proofs. This removes the
repeated-statement effect in the [Round 4 N500 control](../2026-12-13-pq-ic4/README.md).
The [earlier crossover sweep](../2026-12-13-pq-ic4/README.md#where-proofs-first-saved-instructions)
used different keys. These samples do not locate the first crossing here.

Instructions include page charges. Dirty regions use 64 KiB, committed pages
use 4 KiB. Committed delta is the scheduler's charge checked against the
heap and stable trackers. All stable deltas were zero. There were no
discarded attempts. See the [local IC source review](../2026-12-13-scratch-delta/README.md)
for distinctions between these metrics and scheduler limits.

| Wasm | Family and N | Whole M | Page M | Dirty regions | Committed pages | Request bytes |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 64 | XMSS 100 | 74.236 / 260.383 | 1.12 / 17.20 | 7 / 35 | 4 / 120 | 196,606 / 170,719 |
| 64 | XMSS 256 | 189.080 / 263.088 | 1.92 / 17.36 | 12 / 36 | 4 / 119 | 503,302 / 205,448 |
| 64 | XMSS 281 | 207.659 / 263.173 | 2.08 / 17.36 | 13 / 36 | 5 / 119 | 552,452 / 211,400 |
| 64 | XMSS 282 | 208.247 / 270.815 | 2.08 / 17.36 | 13 / 36 | 4 / 121 | 554,418 / 213,480 |
| 64 | XMSS 400 | 294.988 / 271.679 | 2.56 / 17.36 | 16 / 36 | 4 / 121 | 786,406 / 232,152 |
| 64 | XMSS 500 | 368.573 / 272.519 | 3.04 / 17.36 | 19 / 36 | 4 / 121 | 983,006 / 239,576 |
| 64 | SPHINCS 32 | 174.690 / 261.000 | 0.96 / 17.20 | 6 / 35 | 3 / 118 | 182,982 / 183,895 |
| 64 | SPHINCS 100 | 544.805 / 273.990 | 1.92 / 17.36 | 12 / 36 | 3 / 120 | 571,806 / 205,071 |
| 32 | XMSS 100 | 73.141 / 254.750 | 1.12 / 16.64 | 7 / 32 | 4 / 105 | 196,606 / 170,719 |
| 32 | XMSS 256 | 186.281 / 257.331 | 1.92 / 16.80 | 12 / 33 | 4 / 105 | 503,302 / 205,448 |
| 32 | XMSS 281 | 204.586 / 257.433 | 2.08 / 16.80 | 13 / 33 | 5 / 105 | 552,452 / 211,400 |
| 32 | XMSS 282 | 205.164 / 264.959 | 2.08 / 16.80 | 13 / 33 | 4 / 105 | 554,418 / 213,480 |
| 32 | XMSS 400 | 290.616 / 265.794 | 2.56 / 16.80 | 16 / 33 | 4 / 106 | 786,406 / 232,152 |
| 32 | XMSS 500 | 363.107 / 266.618 | 3.04 / 16.80 | 19 / 33 | 4 / 106 | 983,006 / 239,576 |
| 32 | SPHINCS 32 | 172.482 / 255.310 | 0.96 / 16.64 | 6 / 32 | 3 / 105 | 182,982 / 183,895 |
| 32 | SPHINCS 100 | 537.902 / 267.862 | 1.92 / 16.80 | 12 / 33 | 3 / 104 | 571,806 / 205,071 |

The separate authenticated guest preparation update carried 1,506,121
bytes. On wasm64 it used 7,133,675,576 instructions including 193,680,000
page instructions, dirtied 1,210 regions and committed 10,670 pages.
On wasm32 the corresponding figures were 6,972,227,003 including
193,360,000, 1,208 regions and 10,673 pages. The guest remains resident.
Fresh installation and the harness configuration are outside the table.

The owned direct control at XMSS400 charged 297.44M instructions and
1,556 KiB on wasm64 versus 294.99M and 16 KiB for borrowed clean input.
The proof route took 271.68M and 484 KiB. All 144 pairs matched raw input
hashes, canonical claims, verdicts and round order across both widths. An
untraced replay of each route passed. The aggregate reports, including
the internal body counts, matched across traced and ordinary calls.
On this shared host, untraced median elapsed times at XMSS256 were
51.24 / 60.32 ms on wasm64 and 49.58 / 62.45 ms on wasm32. At XMSS400
they were 67.89 / 63.58 ms and 68.51 / 65.47 ms. These are local PocketIC
timings under changing CPU load.

The proof runner recorded 156 main updates including setup, 156 ordinary
controls and 76 separate diagnostic updates. The latter rejected a wrong
guest, malformed records and a false deferred value, then accepted recovery
and recursive proofs. Direct controls recorded 288 measured and 288
untraced updates. Both paths used history off. Application writes add
their own committed cost. No live canister, upgrade or network was involved.

## Artifact identity

The [canonical build](../../../../docs/building.md) used the pinned
nightly, archived sources and debug artifacts. All four receipts indicate
unchanged inputs during the build. The SDK tree was
`c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a`. SHA-256 over sorted SDK
manifest records formatted as `<sha256>  <repository-relative path>\n`
under `cdk-rsx/`, excluding toolchain and Cargo home, was
`394f4372093e4e80b6b96d6a2426ef3ae14eb38e003a25072123832ba59490a1`
for both direct builds (1,761 files) and
`7af7114d540d6ab8e0dc181791d2b4dbbfb65b89ddc055fb7b8f4d6d8220357b`
for both proof builds (1,743 files). The direct builds straddled integration
of the native input generators. Their source archives differ. We measured
both modules independently. The matching proof archive inputs under
`benches/` and `cdk-rsx/` used 1,790 files with digest
`94409b2c6036cae8785bf3d5062c52bd08c1585f6dbf12ec2954a8a26735ae97`.
The native overlays were never applied to a canister manifest. Locked
runtime dependencies excluded the worker, aggregation and both prover cores.

| Route | Build commit | Wasm bytes | Prepared SHA-256 |
| --- | --- | ---: | --- |
| Direct 64 | `b841132f2c2d5b8f98e9e5fb696292001311f856` | 447,864 | `3b6ad217c886603557f98f9bfad40071320f00bd9850b27d5fb58ac920dc3fa1` |
| Direct 32 | `122ac79c9b17e10e3c72f912bbcc7656b5deee4d` | 423,171 | `62ecd1f843fc52078f0786ecfb7375a4a0ffbd25e856d9f25ba0bab3520e5294` |
| Proof 64 | `04dd834ec6edc4fccf0aaf28d6f2450f1f74c301` | 511,375 | `af412d4f4ea25383d389d939c91dd881e8510a78840eb62a8570fd84c2e909d5` |
| Proof 32 | `127a982b4cd6240c5f7908a29d468aefe9a3c443` | 480,732 | `8dded660b60b04b3ba08c1364a227bd36855fc792a9c0ccde664fdfbaa87d599` |

The local PocketIC profiler SHA-256 was
`1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5`.
We used Node 24.22.3 for direct calls and trace comparisons and Bun
1.3.13 for the proof runner's large source archives. See the
[reproduction guide](reproduce.md) for all commands.
