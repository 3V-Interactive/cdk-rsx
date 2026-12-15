# Keccak reduction in the native leanVM prover

13 December 2026 · Round 5, experiment B

**The Keccak changes alone saved 2.2% of worker CPU at 256 leanXMSS
signatures.** Mean CPU fell from 2.956 to 2.892 seconds per complete
proof, or from 11.55 to 11.30 CPU-ms per signature. This remains above
the proposed 7.31 CPU-ms budget. Both verifiers accepted all 124 replies
in the changing-size run, with byte-identical claims and proofs for each
input. These short single-worker comparisons measure service cost.
They cannot establish sustained capacity or ordered latency at 875/s.

## What changed

The [patch](../../../../benches/crypto/lean-vm/tuning/keccak5/candidate.patch)
changes two files inside the experimental Keccak prover. On AVX2, each
position's 192-byte product payload starts on a 64-byte boundary. Visiting
a position in bucket order touches three cache lines. The first 24 products
occupy the low 48 bits of separate words. The remaining eight split into
three 16-bit pieces each, in the high bits of those words. The bucket,
transpose and field sums preserve this permutation. The final coefficient
lookup undoes it once per layer. A test checks all 1,536 bit positions for
collisions and round trips. Skip now embeds adjacent slices together and
borrows the staged vectors for each half of a block.

The existing reduction pool gives each participating thread one scratch
area per dispatch. It reuses that area across blocks. The tail table and
padding buffers already survive across layers of a proof. Position weights
and the power basis change each layer. We kept the short-lived buffers local
to the dispatch and retained no new state across requests.

## Kernel screen

The [isolated probe](../../../../benches/crypto/lean-vm/tuning/keccak5/probe.rs)
used a seeded synthetic layer of 29,867 permutations, depth 12, with two
segments of 59 written blocks each. Product included each segment's single
representative of the five padding blocks, giving 120 tasks. Skip used
118 tasks, since identical padding packs have zero mixed extensions.
Every layout and task size gave identical full Product and Skip vectors.
The probe ran the five variants in order and in reverse, discarding the
first pass per run. Each entry is the median of ten elapsed observations
in milliseconds, each averaging two calls. We disabled LTO for this
diagnostic test binary. The complete workers used thin LTO.

| Variant | Product, 1 thread | Skip, 1 thread | Product, 4 threads | Skip, 4 threads |
| --- | ---: | ---: | ---: | ---: |
| Original | 27.07 | 42.37 | 8.72 | 14.39 |
| Candidate, 32 packs, one block per task | 23.70 | 38.69 | 7.11 | 11.36 |
| Candidate with two 16-pack parts, same payload bytes | 24.93 | 38.80 | 8.39 | 13.45 |
| Candidate with two blocks per task | 23.42 | 38.37 | 8.24 | 13.28 |
| Candidate with four blocks per task | 23.52 | 38.25 | 7.84 | 13.08 |

The single-thread probe measured the weight groups and block weights at
97 / 99 µs per layer and zeroed Product scratch at 4.1 / 4.4 µs per
allocation set. Bucket grouping and row accumulation on prebuilt payloads
took 104 / 85 µs per block. Skip scratch setup including weight conversion
took 1.4 µs in both arms. One Skip block took 355 / 327 µs.
These are separate calls on warm data. The complete reductions above
include setup, thread scheduling, merging and final evaluation. Do not
sum the isolated measurements. With four threads the original one-block
task size performed best among the patched variants. Shared-host noise
limits the precision of small differences.

## Complete worker results

Each cell gives **control / candidate**. CPU is the mean across warm jobs.
Elapsed time is the median, including the pipe exchange and the client's
claim reconstruction. Proof sizes cover the three different signed windows.

| Scheme | N | Jobs per arm | CPU ms | Elapsed ms | Proof bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| leanXMSS | 32 | 12 | 777 / 769 | 257 / 263 | 169,040–170,416 |
| leanXMSS | 100 | 6 | 1,798 / 1,779 | 507 / 505 | 163,080–164,584 |
| leanXMSS | 256 | 6 | 2,956 / 2,892 | 808 / 788 | 186,512–187,760 |
| leanXMSS | 281 | 6 | 3,114 / 3,006 | 859 / 823 | 190,632–191,688 |
| leanXMSS | 282 | 6 | 4,206 / 4,092 | 1,218 / 1,081 | 192,512–193,280 |
| leanXMSS | 400 | 6 | 5,273 / 5,079 | 1,392 / 1,342 | 202,496–203,360 |
| leanXMSS | 500 | 6 | 5,627 / 5,494 | 1,473 / 1,501 | 202,592–203,584 |
| leanSPHINCS | 32 | 6 | 2,802 / 2,732 | 757 / 734 | 181,280–181,920 |
| leanSPHINCS | 100 | 6 | 8,657 / 8,477 | 2,245 / 2,240 | 197,624–197,944 |

The 60 warm jobs per arm checked 12,090 signature instances, counting
repeated prefixes, in 215.913 / 210.529 CPU-s. The maximum process RSS
high-water mark across the two runs per arm was 1,599 / 1,616 MiB.
Median elapsed time regressed for XMSS at N32 and N500. Host contention
was visible, including a 1,581 ms control observation at N256. In a separate
N256-only screen with the same order and signed windows, mean CPU was
2.972 / 2.897 seconds over six warm proofs per arm.

We ran one four-thread process at a time in control, candidate, candidate,
control order on CPUs 6–9, without reserving them. Each used the retained
glibc profile and a 16 GiB address-space limit. Each process first produced
a checked N256 proof outside the warm measurements. It then used three
disjoint 500-record windows per scheme, with 13 repeating keys and
1,500 distinct key-message pairs per scheme. Within each XMSS window
it proved 32, 100, 256, 281, 282, 400, 500, then 32 again. Within each
SPHINCS window it proved 32 then 100. The process CPU clock covered all
worker threads across each request, including source checks, serialization,
both full proof checks and the final deferred evaluation. The client read
each reply in full. All processes shut down cleanly.

## Correctness

The [layer check](../../../../benches/crypto/lean-vm/tuning/keccak5/layers.rs)
compared 100 layer claims with the upstream bit-by-bit witness evaluator
over 0, 1, 511, 512, 513, 1,025, 1,535, 2,049 and 4,700 permutations.
It also compared every claim field and each layer sequence's transcript
between the unmodified native, patched native and patched generic x86-64
builds. All three produced the same 2,755,896 bytes. Release library tests
passed in all three builds, including the extra layer check and, in the
patched builds, the coefficient permutation check.

The [worker checks](../../../../benches/crypto/lean-vm/fixture/check_worker.py)
passed on both schemes, including altered and duplicate records, legacy
and indexed rejection, malformed frames, recovery and fatal short input.
Stable and experimental diagnostics matched on both schemes at N1 and
N32, including recursive output and the negative fixture that fails the
deferred check. A damaged guest was rejected before serving requests. A separate
default-heap low-memory check matched both workers to the retained
reference on XMSS 256, 32, 500, 32 followed by SPHINCS 32 and 100.

## Source and rerun

Use the [experiment instructions](../../../../benches/crypto/lean-vm/tuning/keccak5/README.md).
The native release workers used Linux 6.12.119 x86-64, Threadripper PRO
3975WX, glibc 2.42, Python 3.12.16 and rustc nightly
`7df81381d027710708209f36b98d11b1c88f8d2e`, with `-C target-cpu=native`,
thin LTO and one codegen unit. This host selected AVX2 digit buckets and
PCLMULQDQ Skip. GFNI was absent. The Zen 4 configuration passed
`cargo check` only. No GFNI timing, IC run or deployment is claimed.

| Input | Identity |
| --- | --- |
| Harness | `8609de51f62194a95dd942ca7ee6b914d57503b6` |
| SDK tree | `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a` |
| lean-vm benchmark tree | `45e2ba627ba350f47a5e19a3757c42887cfee276` |
| Native overlay builder | `c853dd595f1202d80db6f4853e9d067dd3010a74` |
| [leanVM](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f) | `05d8a464e96ee79132fdfc3ca9323ea6b427f76f`, protocol 7, inverse-rate log 2 |
| B change | `9b6bf1f7ab730df99d23be56d1d9d2fc92aa6243` |
| Patch SHA-256 | `7545a31662a7590483b48c055403024cc9b333ffb7a2a6ce8ba08bf1664a3910` |
| Native overlay lock SHA-256 | `5dd92f0da4d02d5e8eab1e1ed8206d24df89ad0cbcb99b58c5b72435249611fe` |
| Control SHA-256 | `feb96b90d8fdd6aabc8ef9fb2a09f7ee28d9ad305b1f78e0f5db39abd0428a5f` |
| Candidate SHA-256 | `e7f036062e3e8e506c55081bd7b60190263a5632fc85ae785a765cbbf133ff8e` |
| Guest SHA-256 | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| XMSS screen file SHA-256, first 1,500 of 16,000 records used | `1d762f7d37a1d5b5dc470a3568d48a9aecb1e70dcbf7c216e772eafb6134a1bc` |
| SPHINCS screen file SHA-256, 1,500 records | `aaebd7d7b2134bca6b7cf1fa6bec8c7158690345b9fd2b5d369a55fc86637f05` |
