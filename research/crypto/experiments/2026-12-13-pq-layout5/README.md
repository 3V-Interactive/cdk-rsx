# What one extra leanXMSS signature costs in leanVM

13 December 2026 · Round 5, experiment C · Native experimental CPU prover

**Keep the layout diagnostic. Leave the padding patch out of the default
worker.** Across 204 matched warm proofs per arm, the patched worker used
590.251 CPU-seconds against 590.164 for the control (+0.015%). Skipping
constant blocks nearly halved the final constraint evaluation time at
282 signatures. That step accounted for just 0.35% of proving CPU there.
The two workers produced identical claims and proofs throughout.

The larger effect came from the required proof layout. Going from 281 to
282 signatures grew encoded data from **368 to 624 MiB** and median control
CPU from **3.088 to 4.105 seconds**. Commitment and opening accounted for
79% of the increase in a separate phase comparison. The exact boundary
can depend on the input. At 97 signatures two of three signed sets needed
a larger stack.

## Why the cost jumps

All three sets crossed 32,768 Keccak rows at the same point. The first
set illustrates the complete layout. The memory log stayed at 19 as
memory use went from 442,680 to 444,184 guest cells.

| Table | Rows at 281 | Padded | Rows at 282 | Padded |
| --- | ---: | ---: | ---: | ---: |
| XOR | 48,726 | 65,536 | 48,898 | 65,536 |
| MUL | 27,710 | 32,768 | 27,808 | 32,768 |
| SET | 68,473 | 131,072 | 68,668 | 131,072 |
| DEREF | 29,199 | 32,768 | 29,291 | 32,768 |
| JUMP | 8,443 | 16,384 | 8,473 | 16,384 |
| KECCAK | 32,767 | 32,768 | 32,883 | 65,536 |

The [pinned verifier layout](https://github.com/leanEthereum/leanVM/blob/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/verifier/src/layout.rs)
places 97 field words per padded Keccak step. There are 50 state slots,
16 head columns and 31 counters. Fourteen head columns occupy spare
slots in the 64-slot state window. Counting those twice would overstate
the cost. The observed growth was exactly 97 × 32,768 = 3,178,496 words.

| Witness or encoder quantity | 281 | 282 |
| --- | ---: | ---: |
| Placed F64 words | 8,159,232 | 11,337,728 |
| Stack log₂ | 23 | 24 |
| Occupied lanes | 63 | 44 |
| Allocated stack words | 8,257,536 | 11,534,336 |
| Encoded base rows | 524,288 | 1,048,576 |
| F64 words per base row after rounding | 64 | 48 |
| Encoded MiB in level order | 256, 64, 32, 16 | 384, 128, 64, 32, 16 |
| Peak live Rust heap, median MiB | 625 | 858 |
| Peak above entry, median MiB | 508 | 740 |
| Recomputed at opening, median MiB | 182.3 | 139.7 |

Crossing 2²³ words doubled each lane's capacity and the base row count.
Fewer occupied lanes still required 50% more encoded base bytes. All 513
level observations in the warm layout sweep used `BeforeDeep`. The amount
of codeword data saved for opening also changed. For example, the first
extension level retained 2 MiB at 281 and 128 MiB at 282. Less rebuilding
can coexist with higher overall CPU. The opening still has to make and
commit the larger extension codewords.

Other Keccak doublings occurred at 35→36, 70→71 and 140→141. Memory log
increased at 74→75, 161→162 and 334→335. The XOR, SET, JUMP and DEREF
doublings at 94→95, 265→266, 272→273 and 319→320 respectively added lanes
without changing encoded bytes. The base row already had spare space
after rounding to eight words.

### A boundary that moved between inputs

In a separate replay, each set ran 96, 97, 97, 96 per arm after a 96-row
warm-up. At 96 all three layouts used stack log 22 and 62 lanes. The
control times below are means of the two calls per size and set.

| Set | SET rows at 96 → 97 | Encoded MiB | Worker CPU-ms |
| --- | ---: | ---: | ---: |
| 0 | 32,524 → 32,718 | 184 → 184 | 1,401 → 1,393 |
| 1 | 32,578 → 32,773 | 184 → 272 | 1,394 → 1,827 |
| 2 | 32,577 → 32,772 | 184 → 272 | 1,395 → 1,880 |

At 98 all three sets used stack log 23 and 33 lanes. Keep batch timing
and ordering decisions with the caller. A split would need to pay for
two complete proofs and both IC checks. This study measured intact
batches and provides no universal cutoff.

## What the patch saved

The [candidate](../../../../benches/crypto/lean-vm/tuning/layout5/candidate.patch)
shares equality weights across columns in the last multilinear evaluation
of each table. Inside a complete block of identical rows the low weights
sum to one. The prover sums the high weights of all such trailing blocks
once per table and multiplies by the padding value in each column. This
also handles nonzero Keccak output padding. The final mixed block of up
to 1,024 rows still runs in full. Every commitment and challenge stays
in place.

The separate phase run used one warm-up and three warm proofs per size
per binary. Each instrumented worker had its own fresh sidecar and matched
an ordinary worker byte for byte. These are mean process CPU-ms. Commit,
PCS open and Keccak are distinct children of the control's Prove span.
The evaluation columns are nested inside Prove constraints and already
included in their respective Prove totals.

| N | Prove control | Commit | PCS open | Keccak | Evals control | Evals C | Prove C |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 256 | 2,824 | 763 | 613 | 986 | 7.60 | 7.91 | 2,839 |
| 281 | 2,933 | 766 | 621 | 1,045 | 9.48 | 8.23 | 2,971 |
| 282 | 4,058 | 1,247 | 1,032 | 1,108 | 14.22 | 7.50 | 4,039 |

Across all nine warm proofs the ratio of summed evaluation CPU to summed
Prove CPU went from 0.319% to 0.240%. The patch saved 6.72 CPU-ms at 282
and cost 0.31 CPU-ms at 256 in this small sample. Commitment and opening
together grew by 892 CPU-ms of the 1,125 CPU-ms increase in control Prove
between 281 and 282.

## Warm cost curve

The two CPU columns are worker CPU-ms per signature. Elapsed columns are
ms per checked job. All times come from ordinary workers. The other
columns give proof bytes, stack log₂ and lanes, then MiB of encoded
codewords, extra peak heap and recomputed output. These last three sizes
come from replaying each distinct prefix once with diagnostics. Values
are nearest-rank p50 across three sets, six calls per timed adjacent probe
and three per timed anchor. The two layouts at 97 are shown separately
in the stack and encoded columns. The supplementary 96→97 run is excluded.

| N | CPU control | CPU C | Elapsed control | Elapsed C | Proof B | Log · lanes | Encoded | Extra peak | Recomputed |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | 24.30 | 25.74 | 240 | 252 | 170,096 | 21 · 56 | 84 | 119 | 76.0 |
| 35 | 20.22 | 20.72 | 217 | 222 | 171,096 | 21 · 57 | 92 | 127 | 86.0 |
| 36 | 26.85 | 26.66 | 284 | 281 | 157,768 | 22 · 35 | 136 | 157 | 85.9 |
| 64 | 16.56 | 16.58 | 308 | 307 | 162,920 | 22 · 39 | 136 | 165 | 91.8 |
| 70 | 15.65 | 15.89 | 319 | 319 | 161,960 | 22 · 39 | 136 | 166 | 87.8 |
| 71 | 19.01 | 19.00 | 383 | 383 | 172,200 | 22 · 51 | 168 | 223 | 107.0 |
| 74 | 17.58 | 17.15 | 389 | 366 | 173,000 | 22 · 51 | 168 | 223 | 108.7 |
| 75 | 19.08 | 19.33 | 406 | 414 | 178,040 | 22 · 57 | 184 | 247 | 122.4 |
| 94 | 15.19 | 15.18 | 405 | 405 | 180,136 | 22 · 59 | 184 | 251 | 119.2 |
| 95 | 16.45 | 16.57 | 437 | 439 | 182,720 | 22 · 62 | 184 | 257 | 118.6 |
| 97 | 18.24 | 18.26 | 489 | 490 | 162,792 | 22 · 62 or 23 · 33 | 184/272 | 298 | 131.5 |
| 98 | 21.07 | 21.22 | 563 | 568 | 163,112 | 23 · 33 | 272 | 298 | 136.9 |
| 100 | 17.72 | 18.06 | 491 | 503 | 163,496 | 23 · 33 | 272 | 298 | 138.4 |
| 128 | 15.12 | 15.37 | 530 | 540 | 163,688 | 23 · 33 | 272 | 298 | 136.3 |
| 140 | 14.10 | 14.04 | 542 | 540 | 164,592 | 23 · 34 | 272 | 300 | 143.3 |
| 141 | 15.59 | 15.75 | 603 | 678 | 175,920 | 23 · 46 | 304 | 383 | 154.7 |
| 160 | 14.22 | 14.08 | 620 | 614 | 177,848 | 23 · 47 | 304 | 389 | 157.2 |
| 161 | 13.89 | 14.04 | 610 | 615 | 176,312 | 23 · 47 | 304 | 389 | 148.8 |
| 162 | 14.47 | 14.59 | 638 | 641 | 181,704 | 23 · 53 | 336 | 437 | 160.5 |
| 192 | 14.33 | 14.70 | 748 | 935 | 186,896 | 23 · 58 | 368 | 489 | 181.5 |
| 224 | 13.37 | 13.51 | 810 | 822 | 186,832 | 23 · 58 | 368 | 489 | 181.2 |
| 256 | 12.10 | 12.37 | 841 | 879 | 186,992 | 23 · 58 | 368 | 490 | 180.5 |
| 265 | 11.05 | 11.24 | 805 | 804 | 186,672 | 23 · 58 | 368 | 490 | 183.2 |
| 266 | 11.34 | 11.29 | 810 | 808 | 190,016 | 23 · 62 | 368 | 504 | 173.9 |
| 272 | 10.87 | 10.95 | 795 | 799 | 190,368 | 23 · 62 | 368 | 505 | 182.6 |
| 273 | 11.36 | 11.21 | 879 | 816 | 191,688 | 23 · 63 | 368 | 508 | 183.0 |
| 279 | 10.76 | 10.86 | 804 | 810 | 191,016 | 23 · 63 | 368 | 508 | 184.5 |
| 280 | 10.63 | 10.90 | 797 | 817 | 191,176 | 23 · 63 | 368 | 508 | 178.4 |
| 281 | 10.99 | 11.00 | 840 | 827 | 191,144 | 23 · 63 | 368 | 508 | 182.3 |
| 282 | 14.56 | 14.55 | 1090 | 1089 | 193,152 | 24 · 44 | 624 | 740 | 139.7 |
| 283 | 14.81 | 14.49 | 1116 | 1084 | 193,312 | 24 · 44 | 624 | 740 | 139.3 |
| 284 | 14.23 | 14.25 | 1085 | 1073 | 193,472 | 24 · 44 | 624 | 740 | 138.6 |
| 319 | 13.79 | 14.28 | 1162 | 1213 | 192,448 | 24 · 44 | 624 | 741 | 138.8 |
| 320 | 13.94 | 13.95 | 1178 | 1210 | 193,992 | 24 · 45 | 624 | 752 | 141.0 |
| 334 | 12.99 | 13.00 | 1150 | 1147 | 195,160 | 24 · 47 | 624 | 766 | 136.6 |
| 335 | 14.56 | 14.57 | 1289 | 1283 | 200,872 | 24 · 53 | 688 | 863 | 153.7 |
| 366 | 13.57 | 13.61 | 1303 | 1322 | 201,000 | 24 · 53 | 688 | 863 | 154.8 |
| 368 | 13.25 | 13.21 | 1281 | 1283 | 200,456 | 24 · 53 | 688 | 863 | 152.0 |
| 400 | 13.32 | 13.46 | 1398 | 1413 | 203,328 | 24 · 56 | 688 | 888 | 154.2 |
| 500 | 11.41 | 11.64 | 1498 | 1531 | 203,552 | 24 · 56 | 688 | 890 | 150.4 |

## Scope and reproducibility

Use the [build and replay instructions](../../../../benches/crypto/lean-vm/tuning/layout5/README.md)
with the 16,000-row domain-zero leanXMSS screen from generator revision
`122ac79c9b17e10e3c72f912bbcc7656b5deee4d`. Generate the whole screen
before slicing it, since the signing range affects the public parameters.
The first 1,500 records provided three disjoint 500-record sets, 13
round-robin test keys, 1,500 distinct key/leaf pairs and 1,500 distinct
claims. Each size used a prefix of each set. Replays always used the same
saved signature for the same message.

* One active indexed four-thread process at a time ran on physical cores
  12–15 of a shared Threadripper PRO 3975WX, Linux 6.12.119 x86-64, AVX2
  and PCLMULQDQ, without GFNI. Each process had a 16 GiB address-space
  limit, retained glibc 2.42 heap and normal memory mode. Other tasks
  could run on those cores. The workers took turns, reversing order
  after each job. Adjacent sizes ran lower, higher, higher, lower.
* Warm jobs include source checks, aggregation, serialization, both full
  local verifications with final deferred evaluation and the reply.
  Linux process CPU includes all worker threads. Elapsed also covers the
  pipe client and its claim reconstruction. Each arm first ran an excluded
  256-signature job including guest preparation (3.063 s control and
  3.057 s C elapsed). Signing, queueing, network and IC calls were outside
  the test. This single-worker comparison cannot establish sustained
  capacity or a change in IC cost.
* Each ordinary arm finished 40,902 signature instances across 204 warm
  jobs. Control and C used 14.429 and 14.431 CPU-ms per signature over
  that mix, with 166.289 and 166.628 seconds of total elapsed time. C
  needed less CPU on 85 pairs. Per-set CPU totals in seconds were
  182.33/182.92, 185.06/185.63 and 222.78/221.70 (control/C). Host load
  rose during the third set and a short documentation check overlapped
  that set. Avoid interpreting small differences as reliable speedups.
* The isolated layout worker replayed all 120 distinct prefixes after
  warm-up. It checked the eight proof header fields, actual row counts,
  memory log, allocated columns and stack against the verifier layout.
  It also compared each predicted row count, width and byte count with
  the actual transform plan. The extra heap is peak requested Rust bytes
  during aggregation above the live count at entry. It excludes allocator
  overhead, stacks and other RSS. Recomputed bytes count outputs of every
  visited fused butterfly sweep, including repeated writes. This measure
  excludes copies, hashing and hardware cache traffic.
* Both supplementary runs and the main sweep completed with matching
  claims and proof bytes. The staged core passed 28 tests including
  comparison with dense evaluation on partial and nonzero tails. The
  layout fixture passed four tests and the replay driver passed three.
  The candidate passed both reply formats in the
  [worker rejection and recovery suite](../../../../benches/crypto/lean-vm/fixture/check_worker.py)
  for leanXMSS and leanSPHINCS. A separate diagnostic run also exercised
  recursive aggregation and rejection of a false deferred claim.

### Build identities

The ordinary workers used repository base
`8609de51f62194a95dd942ca7ee6b914d57503b6`, overlay builder
`c853dd595f1202d80db6f4853e9d067dd3010a74` and leanVM
`05d8a464e96ee79132fdfc3ca9323ea6b427f76f`. The control used the original
fast native prover. C added only the candidate patch. The diagnostic
worker also enabled the fixture layout hooks and diagnostic patch.
The phase builds used the integration tree at
`58f8a4af8281a9e1f5ce65f292494a0e70befff6` for control and
`1981cd3c0947a792610d3753d61bc1b2c49ee188` for C, with layout reporting
disabled. All builds kept protocol 7, inverse-rate log 2, the guest and
both verifiers unchanged.
The SDK supplied the pinned nightly `7df81381d027710708209f36b98d11b1c88f8d2e`.
Cargo used locked offline release builds, native CPU, thin LTO and one
codegen unit.

| Input or build | SHA-256 |
| --- | --- |
| Compressed guest | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| First 1,500 signed records | `d6d55ca9fe36f221caf75c21dc14edab4c986fa7ab96c040401a8cc20f73d140` |
| Candidate patch | `1fa529821aaa87c659703a07ddd2176fc77ca985626d28fe9eafce818e6185d3` |
| Diagnostic patch | `2f7294eea8311727d693eb6b9a48f50bfa72b8da64363a1ceba8877db9921429` |
| Ordinary and layout staged lock | `5dd92f0da4d02d5e8eab1e1ed8206d24df89ad0cbcb99b58c5b72435249611fe` |
| Phase staged lock | `157c45d3feb2aeca8564d13bca748a09d99afab3a30f912e2377b0195260bd78` |
| Ordinary control | `f9dfdd9413de85d3eb4399360773e2d0c1166135e9834fb4098b5026ec805008` |
| Ordinary C | `e42c2af67f1d6c0dc4e6f73ede685d36bdfe46cc77a08e1081f824be5d89cf00` |
| Layout diagnostic | `31153d025320d0a221c9f29947c5165f6528cbffa338867c849e154434ccf3df` |
| Phase control | `960e0ed34ba4c553b52f8f57235b876266e45061cd0ea7a334ab3de007fd6c13` |
| Phase C | `ef088ad1581f3b6180f226e29db6317d28c3a25f0aff939389a25e9ca12015f0` |
