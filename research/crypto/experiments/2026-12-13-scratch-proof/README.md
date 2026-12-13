# A reusable leanVM opening table on PocketIC

13 December 2026

**Clearing a 512 KiB table saved exactly 512 KiB of committed heap on all
324 paired warm valid updates.** That comparison holds the calculation
and reuse fixed. The original bulk fill cost about 1,025 extra instructions
per KiB saved. First use saved no bytes. An early rejection could cost
1.8 million extra instructions without saving any bytes.

Against the original allocating kernel, the complete change also saved
6.74% of whole-update instructions on wasm64 and 6.21% on wasm32 at
100 distinct leanSPHINCS claims. Those instruction savings came from the
[opening calculation](../../../../benches/crypto/lean-vm/execution/src/prepared.rs).
This experiment leaves the shared allocator, stack, Wire decoder, retained
program and other verifier allocations alone. Keep the table opt-in for
repeated proofs. Delay the loan until the opening is needed before
considering workloads dominated by malformed requests.

## Five changing N100 proofs

Each mode got a fresh install of the same prepared Wasm for its width,
one authenticated guest preparation, one configuration update and five
cycles through the same five proofs. The first call used an unallocated
workspace. These are medians and nearest-rank p95s of the remaining 24
updates, each with 100 independently reconstructed expected pairs. Page
charges are included in whole instructions. Times come from a separate
untraced replay of the same sequence. All body counters and verdicts matched
the corresponding captured calls. Shared-host PocketIC timings include
emulator overhead and have no network or finality component.

| Wasm | Mode | Whole median / p95 | Page charge | Heap KiB median / p95 | Dirty 64 KiB regions | Untraced ms median / p95 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 64 | Baseline | 385,269,766 / 385,569,356 | 20,400,000 | 1,952 / 1,972 | 53 | 80.58 / 84.25 |
| 64 | Allocate | 359,310,964 / 359,610,554 | 20,400,000 | 1,968 / 1,988 | 53 | 79.20 / 84.76 |
| 64 | Reuse | 358,785,652 / 359,085,242 | 20,400,000 | 1,968 / 1,988 | 53 | 78.69 / 82.42 |
| 64 | Clean | 359,310,418 / 359,610,008 | 20,400,000 | 1,456 / 1,476 | 53 | 75.70 / 79.46 |
| 32 | Baseline | 371,156,048 / 371,421,658 | 19,440,000 | 1,908 / 1,908 | 47 | 80.76 / 83.90 |
| 32 | Allocate | 348,105,658 / 348,371,413 | 19,600,000 | 1,912 / 1,920 | 48 | 76.10 / 80.45 |
| 32 | Reuse | 347,580,364 / 347,846,119 | 19,600,000 | 1,912 / 1,920 | 48 | 75.79 / 80.19 |
| 32 | Clean | 348,105,117 / 348,370,872 | 19,600,000 | 1,400 / 1,408 | 48 | 72.88 / 78.80 |

Baseline uses the prior allocating equality kernel. Allocate uses fresh
storage for the new kernel, which rebuilds the exact low-coordinate weights
in place and groups four position lookups per XOR accumulation. Reuse keeps
that vector between updates without clearing. Clean borrows the same
524,288 bytes from the platform and clears the entire loan once. The
prepared index contains only private block-local positions. A recursive
proof rebuilds the table for its distinct deferred opening. The checked
walk, exact claim order and membership, proof exhaustion and independent
deferred check still run. The [original trust assumptions](../2026-12-13-pq-leanvm/README.md#work-and-trust-boundary)
apply.

Both optimized Wasm modules contain a 524,288-byte `memory.fill` at scope
exit. The measured interval was 524,488 instructions in Clean and 200
in Reuse. Whole differences were 524,766 on wasm64 and 524,753 on wasm32.
Over the warm series, total extra instructions divided by total saved KiB
relative to Baseline were −52,058 and −45,857 respectively. An individual
paired comparison can differ from subtracting the two medians. Allocator
placement changes other pages. The precise 128-page saving holds against
Reuse, whose storage placement matches Clean.

Wire requests ranged from 203,855 to 205,359 bytes. Status and cost reports
used 16, 18, 19 and 22 reply bytes respectively due to variable-length
counter encoding. The two reuse modes held eight extra 64 KiB runtime
pages between calls. After verification, with the input buffers still
live, the runtime owned 170 pages versus 162. All modes stayed at the
post-preparation 1,505 pages of linear memory. Stable delta was zero.

### Preparation and first use

The separately charged update authenticated 1,506,117 compressed bytes,
inflated and validated the complete 64 MiB image, and checked the pinned
Fiat–Shamir IV. It took four slices on each width. No verification borrowed
the program's storage. The table shows whole instructions and committed
heap KiB for the first N100 request after configuration.

| Wasm | Prepare | Baseline | Allocate | Reuse | Clean |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64 | 7,025,113,844 / 42,432 | 384,991,755 / 2,452 | 359,032,953 / 2,456 | 359,033,205 / 2,468 | 359,557,913 / 2,468 |
| 32 | 6,871,531,511 / 42,400 | 370,898,175 / 2,192 | 347,847,785 / 2,188 | 347,847,943 / 2,200 | 348,372,642 / 2,200 |

First use establishes the zero baseline on recycled storage. In all ten
first-use pairs, Clean and Reuse committed the same number of bytes.

## History, sizes and failures

With a separate aligned history object, the N100 warm median in Clean was
359,474,822 instructions and 1,468 KiB on wasm64, against 385,433,894
and 1,964 KiB in Baseline. On wasm32 it was 348,269,519 and 1,396 KiB,
against 371,160,305 and 1,840 KiB. Every post-preparation verification
overwrote the full 4 KiB page. The host checked the counter, claim prefix
and fill bytes by query. The same query checked the next Clean loan was
zero. Reserving history changes the placement of subsequent allocations,
so subtracting the two installations does not isolate a 4 KiB charge.

The separate size sweeps ran in the order shown. For each size the
[runner](../../../../benches/crypto/lean-vm/run.mjs) cycled through three
distinct proofs three times. Each cell gives median whole instructions /
heap KiB over eight updates after the first at that size. The N100 proof
set here is a subset of the sustained series. The N500 requests fit
because the canister receives claims and proof, while raw signatures stay
with the native prover.

| Wasm | N | Baseline | Clean | Baseline + history | Clean + history |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64 | 1 | 356225142 / 1710 | 330265938 / 1216 | 356389830 / 1710 | 330430482 / 1216 |
| 64 | 32 | 371963421 / 1810 | 346164217 / 1350 | 372128109 / 1806 | 346328761 / 1346 |
| 64 | 33 | 371813111 / 1808 | 346013907 / 1348 | 371977799 / 1808 | 346178451 / 1348 |
| 64 | 100 | 385354800 / 1964 | 359395639 / 1466 | 385518928 / 1972 | 359559719 / 1474 |
| 64 | 256 | 391690042 / 1996 | 365731157 / 1496 | 391854446 / 2004 | 365895237 / 1516 |
| 64 | 500 | 398915973 / 2032 | 372957088 / 1516 | 399080377 / 2048 | 373121168 / 1536 |
| 32 | 1 | 343112328 / 1672 | 319901686 / 1160 | 343277020 / 1664 | 320066234 / 1152 |
| 32 | 32 | 358444131 / 1780 | 335233489 / 1268 | 358608823 / 1780 | 335398037 / 1268 |
| 32 | 33 | 358291750 / 1784 | 335081108 / 1272 | 358456442 / 1780 | 335245656 / 1268 |
| 32 | 100 | 371208206 / 1908 | 348157463 / 1310 | 371212463 / 1840 | 348321539 / 1396 |
| 32 | 256 | 377497041 / 1920 | 354446443 / 1404 | 377661443 / 1928 | 354610519 / 1440 |
| 32 | 500 | 384545496 / 1944 | 361494898 / 1388 | 384709898 / 1928 | 361658974 / 1448 |

One-key N100 used three disjoint sets of 100 signed messages. Over eight
warm calls, wasm64 went from 385,260,775 instructions and 1,972 KiB to
359,301,427 and 1,460 KiB. Wasm32 went from 371,141,402 and 1,908 KiB to
348,090,471 and 1,400 KiB.

The diagnostic sweeps rejected a damaged guest, verification before
preparation, wrong key or message, duplicate pairs, wrong scheme, subset,
bad limb, damaged proof and extra word. A valid execution with a false
deferred leaf reached the independent check and failed there. Valid N1
then recovered. A two-child recursive proof with a nonzero deferred point
passed. In the wasm64 sweep without history, that recursive call went from
541,615,586 instructions and 2,344 KiB to 489,331,107 and 1,856 KiB.

**Early failures lose.** With a warm table, duplicate claims on wasm64
cost 1,946,756 instructions in Baseline versus 3,752,496 in Clean, both
176 KiB. The benchmark lends the full table before parsing. On paths that
never evaluate bytecode, the closing fill alone incurs first access and
write charges for eight regions. Its measured interval rose to 1,804,488
instructions. Wasm32 also committed 176 KiB in both cases and rose from
2,025,292 to 3,831,010 instructions.

## Evidence and limits

The [reproduction guide](../../../../benches/crypto/lean-vm/README.md#changing-proofs-and-committed-delta)
describes the four modes, workloads and controls. The original matrix used
40 profiled and eight untraced fresh instances. All 1,664 measured updates
had one physical attempt, complete ranges and a scheduler delta matching
the two 4 KiB tracker counters. This includes 1,336 successful main-series
updates covering 179,968 claims. Another 224 untraced updates included
200 main-series calls covering 20,000 claims. Each request sequence matched
across widths and modes. The [comparison tool](../../../../benches/crypto/lean-vm/compare.mjs)
rechecked all saved measurements with the stricter accounting at
`cf3ca73d13abd4793252a3aec4319d7300423f4e`. The earlier profiler pin
reported unavailable delta on a separate smoke test.

The private workspace passed 28 release tests, including differential
evaluation on full and sparse blocks, repeated use on nonzero bytes,
alignment, wrong lengths and canaries. The freestanding wasm32 test
checked rejection of a false deferred value, malformed shape and recovery
with no IC imports. These measurements cover an experimental verifier and
local prototype installations. They do not qualify production upgrades,
the shared allocator or a general memory bound. There was no stack wipe
or general cleanup of freed storage.

### Identities

The unified base was `c065dfbfa508bdecedf2345ef0b2d395d426e13a`. The
platform source came from `10ce967458319e4561022f91fa36a6151c0dbbd5`.
The original canonical builds recorded local parent
`bdd2987a1c4b0bd35a33c2f29179d722b98f8e8a` plus the uncommitted benchmark.
Rebuilding local implementation commit
`bafbd8a5ab53f27b25ce709ceb642f4859b75d55` reproduced both installed
modules and their complete source lists byte for byte. The SDK closure
below hashes each of 1,736 canonical SDK input records in relative path
order as lowercase SHA-256, two spaces, repository-relative path and LF.
The complete closure adds the 18 local benchmark inputs.

The locked upstream leanVM revision was
`05d8a464e96ee79132fdfc3ca9323ea6b427f76f`, protocol 7. The stable native
prover used two workers. The original distinct prefixes, recursive and
false-deferred fixtures came from the [prior proof run](../2026-12-13-pq-leanvm/README.md).
The added proofs used the same pin and direct upstream signature checks.
Canonical release builds used rustc 1.101.0-nightly
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, the pinned
[Wasm flags](../../../../cdk-rsx/.cargo/config.toml), SIMD128, thin LTO,
one codegen unit, opt level 3, panic abort and archived sources. Node
24.22.3 used the generated Wire client and PocketIC 16.1.0, application
subnet with time slicing enabled and ordinary limits. Separate isolated
servers ran on a shared host.

| Input | SHA-256 |
| --- | --- |
| SDK source closure | `486d3f44e0c20591a3afce81cf483bb38a76f6a48ea5552e79dd751af557a8d3` |
| Complete local source closure | `410fe562275cebc798c4bed93166e47769b9ffbe2339ac88a40e269bc91d7478` |
| Installed wasm64, 488,441 bytes | `907c798917389c8b3224b9cf1047234653d9c40159a26ad29b5b6cede7338346` |
| Installed wasm32, 459,021 bytes | `13c92612d1dde0c31224f1f5f8cac3cee4ca1d019400dfaaf007de0fbaf92358` |
| PocketIC profiler | `1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5` |
| Compressed guest | `4590075d54413fe234086185771cad73976c53798abd22a913aec1053f0ed8c1` |
| Original 500 signed records | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |
| Sustained and recorded N100 requests | `3697601ff3f8e10868ff89b1bcc09bd80fba4cd70fd826bacba0898fde263b22` |
| Size sweep requests including diagnostics | `d797cb34e3336cda75afde1b16a4a75f3a5b2611a9dd6267a0a4c4cf4553ccb9` |
| Repeated-key requests | `a245980930910eef56863a30924d659e36d3d03c400ce1f33ce88da0803d27da` |

Request identities hash the ordered lowercase SHA-256 hex strings of the
complete Wire `verify` arguments, each followed by LF.

## Supplemental SIMD128 cleanup check

On a second pair of canonical builds the platform supplied a range API
and replaced large closing fills with SIMD128 stores. The proof still
uses the full dense `with_bytes` loan. The sole source difference in
the 1,754-input list was [scratch.rs](../../../../cdk-rsx/crates/cdk-rsx-platform/src/scratch.rs),
SHA-256 `965fec198ee57fb42ea1ec6ad65527e241d85fb4f6e3cd6b8287ff68b9c1c3b4`.
This patch was applied for local measurement on the implementation
commit above. The corresponding SDK closure is
`d2e7f5ea54502e73c6463367db56e3e5589903c212891f60a50e117331d20abf`.
The installed wasm64 hash is
`051b0d2f8c4808934504e17fecde6cd8cfb34a8d5370d15efe096373b6d90f2a`
and wasm32 is
`63367a25326c4644123479887eb5b4ce032ca7f0f2a2246131612f3c05c306aa`.

Only Reuse and Clean ran on this build. Each repeated the same sustained
N100 sequence, without history, on fresh installations with and without
capture. All 112 traced updates reconciled and their reports matched 112
untraced controls. The 24 warm deltas in each mode matched the bulk-fill
build call for call. Reuse cost four more whole instructions per warm
update on each width. In Clean, wasm64 saved 299,023 instructions per call
and wasm32 saved 331,793 relative to bulk fill.

| Wasm | Mode | Whole median / p95 | Exit interval | Heap KiB median / p95 | Untraced ms median / p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| 64 | Reuse | 358,785,656 / 359,085,246 | 200 | 1,968 / 1,988 | 79.69 / 84.14 |
| 64 | Clean | 359,011,395 / 359,310,985 | 225,558 | 1,456 / 1,476 | 75.46 / 83.18 |
| 32 | Reuse | 347,580,368 / 347,846,123 | 200 | 1,912 / 1,920 | 82.23 / 99.55 |
| 32 | Clean | 347,773,324 / 348,039,079 | 192,788 | 1,400 / 1,408 | 68.12 / 73.23 |

The incremental whole cost to clear was **440.9 instructions per KiB
saved on wasm64 and 376.9 on wasm32**. Page charges stayed at 20,400,000
and 19,600,000 respectively. The same 512 KiB capacity was held, the
post-run query saw zero, and first use again saved no delta. Timing
variation between runs exceeds the change in metered instructions.
