# Native leanVM commitment and opening costs

**The PCS candidate saved 3.0% of checked worker CPU at 256 leanXMSS
signatures.** Six warm calls per arm averaged 2.879 CPU-s on the Round 4
worker and 2.793 CPU-s on the candidate. A repeat saved 2.85%. At
10.91 CPU-ms/signature in the first screen, this change alone misses the
7.31 CPU-ms budget. Keep it experimental. Heap policy and host load
mattered, and two control populations regressed.

The [private patch and reproduction commands](../../../../benches/crypto/lean-vm/tuning/pcs5/README.md)
cover only the native experimental prover's PCS crate. There are no SDK
or IC runtime changes. These short sequential tests on a shared machine
measure CPU demand and service time. They establish no fixed-arrival
capacity or queue bound.

## Compare the same work

The [driver](../../../../benches/crypto/lean-vm/tuning/pcs5/screen.py)
kept two four-thread workers resident, both pinned to physical cores
0–3. One child proved at a time. Both processed one warm-up before the
timed prefixes. The two arms alternated first position by input. A
second pass at N256 reversed each pair. The three 500-record sets per
scheme each used 13 signing keys. Every job rebuilt its witness and
proof. A 32→500→32 sequence repeated the same small input within each
XMSS set. Timing excludes signing, startup, network and IC work.

The table gives arithmetic means per warm job with retained glibc.
CPU is the worker process clock. Elapsed time also includes the local
pipe and Python's independent claim check. Each cell shows **control →
candidate**. The first N256 trial is shown here. Each other size has
three calls per arm except for XMSS 32, which has six. The lane counts
are live and physically encoded 64-bit words per base row.

| Scheme | N | Base rows | Lanes | CPU ms | Elapsed ms | Proof bytes, range |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| XMSS | 32 | 131,072 | 56/56 | 773 → 761 | 237 → 236 | 169,040–170,416 |
| XMSS | 100 | 524,288 | 33/40 | 1,816 → 1,762 | 506 → 493 | 163,080–164,584 |
| XMSS | 256 | 524,288 | 58/64 | 2,879 → 2,793 | 772 → 754 | 186,512–187,760 |
| XMSS | 281 | 524,288 | 63/64 | 3,152 → 3,047 | 862 → 830 | 190,632–191,688 |
| XMSS | 282 | 1,048,576 | 44/48 | 4,251 → 4,083 | 1,129 → 1,085 | 192,512–193,280 |
| XMSS | 400 | 1,048,576 | 56/56 | 5,367 → 5,161 | 1,421 → 1,361 | 202,496–203,360 |
| XMSS | 500 | 1,048,576 | 56/56 | 5,822 → 5,567 | 1,543 → 1,461 | 202,592–203,584 |
| SPHINCS | 32 | 524,288 | 52/56 | 2,922 → 2,854 | 795 → 799 | 181,280–181,920 |
| SPHINCS | 100 | 2,097,152 | 41/48 | 9,131 → 8,862 | 2,376 → 2,306 | 197,624–197,944 |

At 281→282 the first XMSS set crossed 32,767→32,883 Keccak rows.
The encoded base grew from 256 to 384 MiB despite the lower lane count.
The candidate preserved that transition. SPHINCS 32 took slightly
longer in elapsed time even though it used less CPU.

## Where the savings came from

On this AVX2 and PCLMULQDQ host without VPCLMULQDQ the candidate finishes
a retained base codeword in place. The codeword occupies the same number
of rows either way. Up to 56 extra bytes align the first row for the
existing streaming stores. Reading the completed rows avoids repeating
deep transforms during opening. Within each radix sweep, adjacent rows
of the same slab use the same twiddles. Processing them as one slice
lets pairs of AVX2 vectors share a loop bound. The scalar tail remains.

The repeat's ordinary workers used 2,955 → 2,871 CPU-ms and 812 → 773
elapsed ms per N256 proof. The separate [diagnostic patch](../../../../benches/crypto/lean-vm/tuning/pcs5/diagnostic.patch)
produced the following CPU-ms means across six calls per arm. The
extension and projection rows are inside opening. Transform, lane
transpose, row hashing and upper levels use sums of thread CPU intervals.
The inclusive totals use process CPU and also cover scheduling, scatter,
initialization and other work. Row hashing includes any leaf staging.
Upper levels include the remaining block admission and tree bookkeeping.

| N256 phase | Total | Transform | Transpose | Row hash | Upper levels | Total ns per encoded row |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Base commitment | 764.13 → 699.55 | 318.32 → 279.55 | 16.37 → 15.70 | 300.82 → 297.33 | 73.93 → 72.84 | 1,457 → 1,334 |
| Opening | 615.06 → 585.35 | 124.31 → 96.85 | 0 → 0 | 131.10 → 130.55 | 64.16 → 63.71 | — |
| Extension commitments | 284.41 → 284.42 | 82.34 → 82.62 | 0 → 0 | 131.10 → 130.55 | 64.16 → 63.71 | 620 → 620 |
| Fold projections | 160.91 → 161.88 | — | — | — | — | — |

The base saved 64.58 CPU-ms (8.5%) and opening saved 29.72 CPU-ms
(4.8%). Outside the extension commitments, transform work in opening
fell from 41.98 to 14.23 CPU-ms. Extension commitment time was flat.
The process and thread counters are diagnostic. Only the ordinary
workers count toward the whole-job comparison.

- The 58 MiB base input becomes 256 MiB of encoded rows, including
  24 MiB in six leading zero lanes. The three extension levels each
  use 32 base words per row at inverse-rate logs 5, 8 and 11. They
  encode 262,144, 131,072 and 65,536 rows respectively, 112 MiB in all.
- Counting every live block at each fused transform sweep gives 1,536 MiB
  read and 1,536 MiB written per base commitment in both arms. Extension
  sweeps read and wrote 448 MiB each way. Opening, including those
  extensions, fell from 629.92 to 522.95 MiB each way. These are logical
  input and output bytes at the sweep boundary. They exclude cache
  refills, internal vector movement and hash state traffic.
- Base allocation requests averaged 27 calls and 258.12 MiB in both
  arms. Extensions used 75 calls and 4.19 MiB. The existing per-thread
  encoder scratch grows on demand and is reused. Allocation calls of
  at least 64 KiB took under 0.01 CPU-ms in each warm commitment total.
  First touches are charged where pages are accessed. Allocation volume
  counts requested sizes including reallocations and differs from RSS.
- Fold projections reused eight blocks per tile instead of 32 while
  retaining the same task ranges. With 1,024 words per block, a limb's
  scratch fell from 256 to 64 KiB. The six projection rounds requested
  81.19 → 27.76 MiB across 2,888 calls. There was no clear CPU gain.
  Round boundaries and transcript dependencies stayed in place.
- A separate three-set diagnostic comparison halved the candidate's
  planner L2 budget from 1 MiB to 512 KiB. Base CPU changed from
  706.41 to 694.93 ms and extensions from 283.82 to 279.08 ms. Base
  sweep bytes increased from 1,536 to 1,792 MiB each way. The smaller
  budget remains a sensitivity check given the extra traffic and the
  small sample. Both plans produced the same roots and proofs.

## Memory controls and limits

The low-memory option lowers the base retention threshold from 4 GiB
to 1 GiB. Even the largest XMSS base here occupies only 448 MiB. Both
limits retain it. With low memory and retained glibc, three calls per
size averaged the following CPU-ms per proof.

| XMSS N | Control | Candidate |
| ---: | ---: | ---: |
| 256 | 3,908 | 3,552 |
| 281 | 4,042 | 3,857 |
| 282 | 5,420 | 5,067 |
| 400 | 6,443 | 6,584 |
| 500 | 7,017 | 6,684 |

The N400 mean regressed 2.2% in this run. Other work on the host changed
between screens, so compare the paired columns within a run. At default
glibc, N256, 281 and 282 CPU-ms changed from 3,654, 3,850 and 5,198 to
3,610, 3,806 and 5,228. Over those nine jobs, elapsed time increased
from 11.77 to 11.95 s. No memory option is a general speed guarantee.

| Ordinary screen | Jobs per arm | Minor faults, total | Worker high-water RSS MiB |
| --- | ---: | ---: | ---: |
| Retained N256 | 6 | 2,135 → 2,219 | 648.7 → 648.5 |
| Retained mixed XMSS | 21 | 105,208 → 105,199 | 1,069.1 → 1,068.6 |
| Retained low-memory XMSS | 15 | 110,145 → 109,979 | 1,069.3 → 1,068.8 |
| Retained SPHINCS | 6 | 266,469 → 267,462 | 1,596.7 → 1,596.5 |
| Default XMSS | 9 | 2,095,035 → 2,100,882 | 910.6 → 914.2 |

No major faults occurred during those timed calls. The high-water mark
includes setup. The default workers held 216.3 → 221.0 MiB at the last
reply. Each process had a 16 GiB address-space limit. This screen did
not impose a process-group memory cap.

## Checks and source identities

Across seven screens, including startup proofs, repeats and the tile
comparison, all 146 ordinary and 126 diagnostic jobs completed. There
were 27 distinct input groups. All 273 pairs of profiled commitment
roots agreed. The driver checked complete claims and proof bytes as
well as cycles, VM memory and table heights. Every worker checked all
source signatures, published all claims and ran both the pinned upstream
and local verifiers, including deferred evaluation. Protocol 7, the
pinned guest IV and initial inverse-rate log 2 stayed fixed.

All 30 pinned PCS library tests passed with both native and generic
x86-64 code generation. They covered scalar transforms, all three
retention options, zero tails, Merkle groups, projected versus dense
rounds and a streaming-size case with six zero lanes. The actual
rebuild path was forced in the library tests. The
[worker checks](../../../../benches/crypto/lean-vm/fixture/check_worker.py)
passed both reply formats, duplicate and altered rows, recovery and
truncated input. The fixture also rejected a wrong guest and a false
deferred value and verified a two-child recursive proof.

The base was unified commit `8609de51f62194a95dd942ca7ee6b914d57503b6`,
leanVM benchmark tree `45e2ba627ba350f47a5e19a3757c42887cfee276` and
[leanVM 05d8a464](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f).
The private native build used the five experimental packages from a
disposable archive and left shared types and verifiers at their pinned
Git identities. The overlay builder reproduced the same staged lock.
Builds used rustc nightly `7df81381d`, `-C target-cpu=native`, thin LTO,
one codegen unit, Linux x86-64, glibc 2.42 and a shared Threadripper PRO
3975WX. Separate build directories can change executable hashes.

| Artifact | SHA-256 |
| --- | --- |
| Candidate patch | `9c057b9bca89b9b55b071b5b08749d92267c44e3765dec82f9d21f2fe0068e3a` |
| Diagnostic patch | `879a45bb05e7b3875b9def316fbfb90b1d733647ca43e73b2f5cf377f6555a8c` |
| Staged worker lock | `5dd92f0da4d02d5e8eab1e1ed8206d24df89ad0cbcb99b58c5b72435249611fe` |
| Guest transport | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| XMSS 1,500 records | `d6d55ca9fe36f221caf75c21dc14edab4c986fa7ab96c040401a8cc20f73d140` |
| SPHINCS 1,500 records | `aaebd7d7b2134bca6b7cf1fa6bec8c7158690345b9fd2b5d369a55fc86637f05` |
| Round 4 control | `98932bc2e78af379e273586df0462e3a4d87b4d9dfb22fe2ea5e0950d0499d23` |
| Candidate | `1a472b0a864541868de2a228d1a5439a6c2c1503f2af8cf7f267ebcbcff4eb92` |
| Detailed control | `9773f3e6b135fd4759c3abb990b5bc07163c4b040f4685a395321b9c5902e82f` |
| Detailed candidate | `806b06c809d57d8ab52de9c52a942b37bc43ec5f9e343d33cb19fb87401c201e` |
| Smaller tile diagnostic | `4a759867d8e6b61afa40899e8e9e72814e113f2047e6f58bdec2d2780c08444c` |

The first N256, mixed XMSS, low-memory and SPHINCS screens also checked
roots using earlier diagnostic workers before adding the per-sweep
counters. Their SHA-256 digests were
`28206b3b992d2ed7be5d0424e87701a8e55da8fab2ffe8c97b6d7275f885bb9c`
and `fc5d5f9f942d610c3771fef4a4087300190c46824d86cefc20513916b4def576`.
All detailed phase numbers above use the final diagnostic patch.
