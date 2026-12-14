# What survives an ML-DSA-44 log update

13 December 2026 · [Standalone benchmark and reproduction](../../../../benches/crypto/ml-log/README.md)

**Borrowing both Wire byte columns from a restored input buffer removed most
changed heap pages.** With caller-owned log outputs as well, the median fell
from 54 to 8 pages for 32 packs and from 131 to 10 for 85 packs. Median
whole-call instructions fell by 3.28% and 2.48%. The next one-pack call went
the other way. It changed two fewer heap pages but cost **465,575 more
instructions**. The detailed profiles put the difference in heap page fees.

Keep the bounded synchronous input path available for large messages. Test
small outputs sharing an existing grant, or select buffers by message size,
before making separate page-aligned workspaces the default. Keep the
verifier fixed in that comparison. Its 28,736-byte grant already returned
to zero on success and rejection.

## Matched work

The [fixture](../../../../benches/crypto/ml-log/canister/src/lib.rs) uses a
single installed wasm32 SIMD image. One load has 32 packs interleaved over
13 keys, prepared once each per call. The other has 85 distinct keys, 42
pair checks and one prepared tail. Each pack signs a hash of a synthetic
350-byte envelope with four actions. The log preserves the key slot, hash
and intent in input order. The generator checked all 353 signatures against
the upstream verifier and computed the expected digest from the original
values independently of the canister's parser and log code.

Each installation configured the keys and output mode once, then appended
A/B/C four times, starting cold. Every update had a separate replay query.
It read the last stable block, checked the physical hash and lengths,
decompressed LZ4, decoded and re-encoded ICWire, and returned the canonical
digest, row count and cursor. These matched on all routes, including the
short append and recovery. Each run covered 24 fresh installations, 204
captured updates and 204 untraced updates. Of those 408 calls, 336 appended
and 72 refused. All 19,680 scheduled signature checks ran, including checks
after a failed lane. Setup and replay queries are outside update timings.

## Long requests

Medians include all twelve consecutive appends. Heap and stable count
distinct changed 4 KiB pages per call after cleanup. Heap fee is the
heap-only instruction counter. Whole includes **both heap and stable fees**.
The generated `owned` route drops its raw frame before the method body.
`copied` exposes the frame address and separate counters using the same two
owned fields. `scoped` copies the IC argument once into restoring scratch,
then decodes two borrowed slices. Vec uses fresh ICWire and LZ4 buffers.
Grant uses a one-pass projected Wire encoder and two restored destinations.

| Packs/keys | Input | Output | Whole instructions | Heap fee | Heap | Stable | Warm allocations | Warm bytes |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 32/13 | owned | Vec | 21,453,050 | 1,360,000 | 54 | 1.5 | 6 | 191,228 |
| 32/13 | owned | Grant | 21,278,013 | 1,680,000 | 51 | 1.5 | 4 | 182,662 |
| 32/13 | copied | Vec | 21,464,077 | 1,360,000 | 55 | 1.5 | 6 | 191,228 |
| 32/13 | copied | Grant | 21,289,028.5 | 1,680,000 | 52 | 1.5 | 4 | 182,662 |
| 32/13 | scoped | Vec | 20,923,390 | 880,000 | 11 | 1.5 | 3 | 13,942 |
| 32/13 | scoped | Grant | 20,748,491 | 1,200,000 | 8 | 1.5 | 1 | 5,376 |
| 85/85 | owned | Vec | 84,260,252 | 2,240,000 | 131 | 2 | 6 | 507,888 |
| 85/85 | owned | Grant | 83,271,816 | 2,560,000 | 126 | 2 | 4 | 485,187 |
| 85/85 | copied | Vec | 84,271,245 | 2,240,000 | 132 | 2 | 6 | 507,888 |
| 85/85 | copied | Grant | 83,282,802 | 2,560,000 | 127 | 2 | 4 | 485,187 |
| 85/85 | scoped | Vec | 83,158,065 | 1,280,000 | 15 | 2 | 3 | 36,981 |
| 85/85 | scoped | Grant | 82,169,622 | 1,600,000 | 10 | 2 | 1 | 14,280 |

The IC copied 88,646 or 235,457 bytes once per long request. Owned decoding
copied a further 88,640 or 235,450 field bytes. All routes materialized
one vector of 168-byte entries. Wire wrote 4,066 or 10,797 bytes. LZ4 and
the two u32 lengths produced 2,130 / 2,133 / 2,137 bytes for A/B/C at
32 packs and 5,523 / 5,516 / 5,505 at 85. Stable received exactly these
prefixes. The cursors after twelve appends were 25,600 and 66,176 bytes.
Stable memory grew to 65,536 and 131,072 bytes respectively. No mode changed
that work.

Warm allocations count explicit payload requests after first use. A
[native counting allocator](../../../../benches/crypto/ml-log/canister/src/allocations.rs)
checked the decoder, row, verifier, encoder and compressor paths separately
at 85 keys. This ledger omits runtime and reply allocations, compiler
moves, allocator metadata and internal algorithm traffic. First-use owned
Vec made seven requests for 256,764 or 573,424 bytes. Scoped Grant made five
for 464,128 or 473,032 bytes. Its four workspaces retained seven 64 KiB
regions including the verifier, up from one for owned Vec. Reported Wasm
linear memory stayed at its initial 31,522,816 bytes in both cases. This
size does not measure allocator peak or host RSS. Grant cleanup cleared
127,002 or 289,697 bytes per long call including input and verifier, versus
28,736 verifier bytes for owned Vec.

## Where instructions went

The split counters use the copied control for a separate IC copy interval.
The generated method's first counter combined entry, copy and decode at
1,303,432 or 2,236,962 instructions. Interval medians include counter
overhead, acquisition and any page charges incurred there. Independent
medians need not sum to the whole. Append includes growth where needed,
the stable write, physical hash and cursor update.

| Phase | 32 copied Vec | 32 scoped Grant | 85 copied Vec | 85 scoped Grant |
| --- | ---: | ---: | ---: | ---: |
| Frame and IC copy | 570,418 | 409,509 | 1,037,374 | 876,320 |
| Wire field decode | 571,569 | 1,341 | 1,038,143 | 1,367 |
| Open, hash and build rows | 795,280 | 875,280 | 2,190,089 | 2,190,089 |
| Group and verify | 18,069,080 | 18,069,080 | 76,711,775 | 76,711,775 |
| Verifier exit | 10,858 | 10,858 | 10,858 | 10,858 |
| Wire encode | 826,597 | 494,909 | 2,191,862 | 1,048,229 |
| LZ4 and header | 219,763 | 374,260 | 562,051 | 709,225 |
| Append | 207,747 | 207,747 | 255,320 | 255,320 |
| Output exit | 1,830 | 4,017 | 1,658 | 9,751 |
| Input exit | 2,062 | 33,015 | 1,871 | 86,919 |
| Other including dispatch and reply | 188,784 | 268,386 | 269,114 | 268,639 |

With scoped input fixed, changing both outputs saved 174,899 or 988,443
whole instructions. Encoding took fewer passes and compression got more
expensive. The two separate grants added 320,000 heap fee instructions.
This experiment cannot isolate allocator savings from the encoder change.

## What changed after cleanup

The [snapshot reader](../../../../benches/crypto/ml-log/pages.mjs) compared
committed memory before and after each captured update. It decoded byte
classes in every dirty 64 KiB region and reconciled distinct 4 KiB pages
with the Wasm tracker and isolated scheduler slice. A page counts once
even when several buffers reuse its addresses. Addresses were recorded
while buffers were live. They locate differences without identifying the
last writer of each byte.

On call 12 the copied Vec control exposed these changed heap page counts.

| Packs | IC frame | Envelopes | Signatures | Entries | Wire | LZ4 | Stack | Other | Total |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | 22 | 3 | 19 | 2 | 2 | 1 | 4 | 2 | 55 |
| 85 | 58 | 8 | 51 | 4 | 3 | 2 | 4 | 2 | 132 |

Owned Vec had one fewer page in each case. Its unlabelled pages included
the same ranges as the copied frame, 4176–4197 or 4208–4265. The generated
method cannot report that address, so those pages stay unassigned there.
Scoped Grant left stack pages 259, 260, 261 and 263, other pages 264 and
4128, and entry pages 4130–4131 or 4132–4135. Stable changed pages 5–6
or 14–16 across all routes. These IDs are zero-based for this build only.

Every actual workspace grant ended zero. A first grant can still change
bytes by clearing a reused range. On the first append, 5 or 8 changed
pages fell within the verifier grant. None remained there on call 12.
Cold totals were 63 and 143 heap pages for owned Vec, 17 and 26 for
scoped Grant. Summed over all twelve appends, heap page counts were 657
versus 105 at 32 packs and 1,584 versus 136 at 85 packs. Stable sums
stayed at 18 and 28. These sums count the same page again in a later call.

## The next short update

A 2,775-byte one-pack request followed each large sequence. It wrote 129
Wire bytes and appended 86 bytes on one stable page. The following numbers
were identical after either load. Accessed and dirty count 64 KiB **heap**
regions. Changed counts 4 KiB heap pages after cleanup.

| Input and output | Accessed | Dirty | Changed | Heap fee | Stable fee | Whole |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| owned Vec | 4 | 3 | 8 | 560,000 | 160,000 | 1,815,642 |
| owned Grant | 6 | 5 | 8 | 880,000 | 160,000 | 2,117,920 |
| scoped Vec | 5 | 4 | 6 | 720,000 | 160,000 | 1,978,916 |
| scoped Grant | 7 | 6 | 6 | 1,040,000 | 160,000 | 2,281,217 |

The raw trace's `turn.page_access_instructions` counts **heap fees only**
in this profiler. Whole includes both heap and stable fees. The separate
stable fees here come from the detailed instruction ledger, which also
showed 160,000 for call 12 at 32 packs and 320,000 for call 12 at 85 packs,
where the append crossed the 64 KiB boundary. All 24 ledgers reconciled.
Their stack detail was truncated, so these results make no instruction
claims about individual stack frames.

Scoped Grant used one 168-byte allocation instead of six totaling 6,011
bytes. Its three additional dirty heap regions raised the heap fee by
480,000 instructions. Subtracting both page fees leaves 1,095,642 for
owned Vec and 1,081,217 for scoped Grant. The saving of 14,425 elsewhere
was too small to cover the fee increase. Unchanged bytes after cleanup
can still incur charges during execution.

## Refusals and recovery

After the short update the runner truncated A's signature column by one
byte, supplied an invalid first key slot, corrupted the second signature,
then resubmitted valid A. Each refusal left the cursor, latest decoded
digest and physical block unchanged. All captured refusals changed zero
stable pages. Invalid signatures still exercised the entire verifier.
Recovery advanced the cursor to 27,816 or 71,785. The table gives whole
instructions and changed heap pages for these individual calls. Repeated
A bytes can match memory left by earlier calls, so these page counts
depend on the sequence.

| Packs | Route | Truncated | Bad slot | Bad signature | Recovery |
| --- | --- | ---: | ---: | ---: | ---: |
| 32 | owned Vec | 1,316,122 / 46 | 1,335,226 / 6 | 20,191,165 / 8 | 21,449,527 / 12 |
| 32 | scoped Grant | 785,379 / 3 | 804,562 / 3 | 19,660,937 / 5 | 20,744,968 / 8 |
| 85 | owned Vec | 2,329,596 / 119 | 2,428,685 / 7 | 81,243,002 / 10 | 84,256,522 / 16 |
| 85 | scoped Grant | 1,306,104 / 3 | 1,325,375 / 3 | 80,140,135 / 7 | 82,165,892 / 10 |

## Repeatability and scope

A second canonical build with the native allocator test produced byte-identical
Wasm. The first run used the delta profiler. The repeat added detailed
instruction profiles on calls 12 and 13 of every captured sequence. Both
runs used one physical attempt per captured call. Comparing all 408 rows
gave identical work, digests, instructions, memory sizes, changed bytes
and page IDs. Only elapsed time and the added profile records differed.

Untraced median local submit-to-reply times for owned Vec and scoped Grant
were 21.073 and 21.687 ms at 32 packs, 39.513 and 31.900 ms at 85. The
repeat gave 17.921 and 17.738 ms, 32.038 and 27.976 ms respectively.
The host was shared and a build overlapped part of the first run. These
short fixed-order samples do not establish a latency improvement.

The motivating read-only sources were Showtime
`535fb5b9127a49fe4931a78ba20c70f82b75fa23`, section 2 of
`research/nano/pq-next.md`, `research/nano/pq-log-only.md` and the
`tests/integration/ic/pq-nano` probe. This benchmark uses clear synthetic
envelopes, a fixed installed key table and a simple single-owner stable log.
It omits encryption, the exchange, cross-update nonce checks, Rechain and
upgrades. It does not explain the earlier Schnorr page increase on Nano
or predict application capacity. The scoped method uses the experimental
synchronous Tripwire source with the owned method's exact bounded Wire bytes.
No SDK API or verifier implementation changed.

## Source and execution identities

Both builds used unified base `3bdf9caa6a47a7574bb1a965a0674ec2239ff3d5`
with frozen SDK tree `c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a`.
The [workspace](../../../../benches/crypto/ml-log/Cargo.toml) used thin LTO,
one codegen unit, `wasm32-unknown-unknown`, SIMD128 and `simd128-ntt`.
The pinned `nightly-2026-10-15` compiler was
`7df81381d027710708209f36b98d11b1c88f8d2e`. Both captures used Node 24.22.3,
`@dfinity/pic` 0.16.1 and the local PocketIC 16.1.0 delta profiler, an
application subnet, deterministic time slicing and ordinary instruction
limits. CPU affinity was 6–12 and 38–44. The profiler binary hash identifies
what ran independently of IC source review.

| Build or runner | First run | Repeat |
| --- | --- | --- |
| Build commit | `f357100a40132b2b00252cb148e7951034588af8` | `8023e302d89667e847b29c62b3856326d3efbad0` |
| Runner source commit | `71e1f45dc389e7ea7f9ae6a5e399d1227e412175` | `fb9b1f3081834773ff4a7f719a6b7e76d79c458d` |
| Source files checked | 22,371 | 22,372 |
| Source inventory SHA-256 | `94873e7c43201608cb6cf9b27012bd7c26def2ccd3c1ee14322a0bbe531f87d3` | `786862e4b898e727e3fb31217805051c4d17c9403bdb54e3a84c2ff28e88a6ac` |
| Source archive SHA-256 | `dec606e6b2a0a7111581d7318f3c102f24da35ca71129e6ede674de206336db8` | `52fabf31ab20995681f5f69bddc96d91b8d1eb02c244bff4aa4cb45df6292149` |
| Manifest SHA-256 | `3696a7e9319841babeed74f392210471e64dbcc97b84b93c2cd67e7db156e4f5` | `29ac55587aef823e8948e75b2b1aec3bdb784749a5aadc9e171835d9713f4ce2` |

| Shared identity | SHA-256 |
| --- | --- |
| Fixture lock | `a02350b01eed434f702b1a3ae6a8c73da836bf83ca5018af1bd45c5210b81a38` |
| Raw Wasm | `4a058a8e076f5128741d3d528fb692c60e36863acad248b0a9a83670b6fc0f44` |
| Installed Wasm, 310,201 bytes | `f70f7b18c28307027f87d2db1f4a4abb6ff6255daaf9c2007e868f3e841e3623` |
| Wire interface | `9f17b155938a3c44e83f5c7a16495d860c6b4ecf753e51ef37277e05d2db266d` |
| Origin map | `0577d1ce3bd43b78ee9377d0c386d1d3b2d3168ae16f4d4ebd9c809834dd8ea2` |
| PocketIC server | `1569d807f0b34915d9cc881d3b73fe67e86738da858deb02328b58512d8036a5` |
| Ordered request hashes joined with LF | `36488c39e716723dcf29ebd454b067980b64f3c50c843a1d7d38cb07f0215518` |
