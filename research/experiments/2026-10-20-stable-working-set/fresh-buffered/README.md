# Fresh buffered stable arena

The candidate was developed at branch `stable-round4/fresh-buffered`, based on
`55f4f103`, and its qualified warm implementation is now merged into main.
It replaces the preceding Arena implementation; it does not add a
production compatibility path, upgrade adapter or journal. The measured RRts application
uses existing codecs/collections as an adapter to the new arena.
The separate native-layout proof below is not that application's representation.

The prototype has one exclusive stable provider, new `RSXBUF01` anchor, class-local
slabs, and offset+generation identities. Each size-class bin stores a free head,
allocation cursor and limit. Small allocations share a class-local segment, so
header+payload stay within one buffer. The selected segment geometry is saved
and checked on reopen; changing only the maximum cache size is harmless.

A bounded hash table and FIFO hold aligned `Vec<u64>` segment buffers. The first
read fills one initialized segment from stable; repeated header/row accesses use
its current heap bytes. `read_with` lends that buffer directly. An Rc pin keeps
outer bytes valid during nested immutable comparisons; FIFO skips pinned entries
and uses a scoped uncached fallback if every entry is pinned. The cache budget
bounds retained segments; nested operations may add their own scoped scratch.
Writes require exclusive Arena access, update coherent buffer bytes and merge a
minimum/maximum dirty span. Dirty eviction and finalization publish that span;
newly initialized headers and ordinary rows share this same path. Sparse edits
can amplify the flushed range. No native pointer is stored in stable bytes.

`Storage` frame hooks are required, including wrappers. Store completes pending
owner retirement and module record publication inside the active frame before
the final segment flush. Ordinary returned errors still finalize; panics discard
buffers and production rollback belongs to the IC. Read-only frames never flush.
The cold control discards payload, hash-table backing and FIFO backing after
every frame. The warm variant retains bounded clean buffers across frames and
messages, while each write frame flushes all current dirty spans before return.
Unscoped raw writes, edits and growth invalidate clean aliases; extracting the
provider discards the cache. Queries can reuse clean update buffers but always
discard on exit and never flush. Provider/root teardown drops every Global
buffer before KEEP; the warm artifact passes the five application lifecycle checks
described below.

`plain.rs` is a distinct typed native-record proof. Its unsafe `Plain` certificate
requires every bit pattern valid, no padding, no native pointers and a frozen
physical/endianness contract. It supports nonzero records fitting one segment
with alignment <=8. Public callback capabilities lend `&T` or `&mut T`; no guard
or reference can escape. Exclusive Arena access excludes byte/allocator/flush
activity while mutable native access is lent. The two-u64 test record reopens
cold using only its stable offset identity. This proof does not yet provide
module-owned typed application records, derived Plain validation, typed native
Map/Queue implementations, or qualified Plain version conversion/KEEP.

`working-set-profile` enables traffic counters only for diagnostics. Ordinary
RRts performance artifacts enable no diagnostic feature. `dirty_bytes` counts
cumulative edit request bytes, not unique dirty coverage. Provider calls/bytes
are distinct from metered instructions and from native page fees. The pinned
native trace exports only heap tracking; no stable page-fee estimate is claimed.

Native focused results and raw logs are under
`rrt/tmp/stable-round4/fresh-buffered/`, outside the sparse checkout. The initial
hot-row probe executes 1,000 write/read iterations with one 4 KiB provider read
and one 8-byte final write. Tests also cover nested pinned misses and fallback,
query eviction without writes, same-frame free/reuse/stale generations, ordinary
Err publication, panic discard, generation-exhaustion no-drift and cold native
record reopen. These establish correctness/traffic properties, not IC speed.

Qualification limits: the warm artifact passes the five application lifecycle
checks, including refused pending KEEP, completion without state loss, fresh work
and drained KEEP. This does not rerun every broader historical SDK rollback,
root-conversion or pending-local fixture against this arena. Stable allocations still use explicit ownership, and
retained kernel anchors remain accepted. The RRts adapter still encodes/decodes
collection keys/values; any speed from that run belongs to buffering and arena
layout, not to direct typed application state. The full warm Heavy16 result is recorded below. The final main integration subsequently passed its own matched performance and
lifecycle checks, recorded in [combined qualification](../integrated.md). The separate typed-working-record implementation was removed
because its standalone latency regressed.

## Screened variants

| Source / ordinary Wasm | Complete small instructions | Heap fees | Rounds |
| --- | ---: | ---: | ---: |
| Selected stable control / b230329b | 2,119,252,711 | 392,160,000 | 13 |
| Cold 4 KiB, 5c7a22ed / f9e92478 | 2,201,925,107 | 576,960,000 | 13 |
| Cold 4 KiB mixed hash, d1ee0fe4 / 6b277cf3 | 2,118,927,369 | 578,560,000 | 13 |

Both candidates pass the same 60 roots + 4 children, 1,980 visits, 676 attempts,
600 endpoints, 1,200 frames and 92 blocks with no traps, rejects or reoffers.
All seven graph inputs, public Wire, typed blocks, source/output hashes and raw
complete trace totals pass the shared small auditor. Final flushes are included;
there is no body-only or stable-fee claim. The hash-only change saves 82,997,738
instructions against the initial clustered prototype. Its complete cost is
0.01535% below the control; timer executor falls from 1.526749B to 1.329791B while
observed heap fees rise. This small screen cannot decide Heavy16 performance.
Raw evidence is `rrt/tmp/stable-round4/fresh-cold4k{,-hash}-{build,small}/`.

Warm retention's focused tests add cross-frame clean hits with per-frame stable
commit, raw write/allocate/resize/root invalidation, query hit/discard and bounded
dirty eviction with ordinary returned Err. It changes cache lifetime, not the
new slab format. Native-only Plain remains separate from the codec-backed app.

The warm clean-cache screen at source `2e1ce8f2` / ordinary Wasm `dcd19888`
completes **2,082,846,464 instructions /13 rounds**, **1.71788% below** the
selected small control and **1.70279% below** hash-correct cold buffering. Its
observed heap fees are 565,760,000, still 173,600,000 above control. Exact work,
source/output hashes, all 532 raw rows, Wire, blocks and draining pass. Capacities
remain 67,371,008 heap / 2,359,296 stable bytes. These capacities are not live
allocation or resident memory. The same exact source and artifact subsequently
passed full Heavy16 and the five application lifecycle checks below. See [small receipt](small-receipt.json).

Allocator-source correction for a future dense-pool hypothesis: a 4,096-byte
Vec payload uses class 58 / stride 4,096 with a 16 KiB span and 32-byte header, giving
three payload slots per span and at most nine buffers per native 64 KiB page.
An exact 65,536-byte backing request uses the large direct-run path with one
aligned 64 KiB page and no in-band header. A separate Rc/control object could
therefore pack sixteen 4 KiB slots per charged region. That pool is not implemented
or measured in any artifact above; no per-buffer 8 KiB or two-page-pool estimate
is used. Reused heap addresses still pay first-access/dirty fees per execution.

## Full warm workload and dirty-only follow-up

Frozen `2e1ce8f2` / `dcd19888` completes Heavy16 in
**705,221,613,346 instructions / 115 rounds**, **5.34704% below** selected stable
745,060,274,341 / 123. The unchanged 19,200 workflows, 594,000 visits, 180,000
endpoints, 360,000 frames and 27,600 blocks pass the full raw/source/work/resource
checks. All five same-artifact lifecycle checks pass. This is still far from the
105,264,735,031 / 49 retained control. Full evidence and independent verification
are under `rrt/tmp/stable-round4/fresh-warm4k-heavy16*` and
`fresh-warm4k-lifecycle/`.

The tradeoff is material: observed heap fees rise by 76.205B, and starts cost
54.417B more (53.984B of that increase is observed heap fees). The remainder after
observed heap fees falls 116.044B; it is not pure computation or stable API cost.
The complete reactor-turn maximum is 509,524,684, including finalization after
the unchanged 500M cooperative threshold. Stable capacity rises by 17,235,968
bytes while grown heap capacity is unchanged. These are measured layout/workload
tradeoffs, not evidence that every access improves.

The next isolated variant (`stable-round4/fresh-pool`, `e0f94465`, **dirty staging
only**) addresses an identified finalization cost. Its full measurement and
lifecycle checks passed; the implementation is integrated for final main checks. Warm finish used to iterate every
cached Rc and call `dirty.take()`, writing None even to clean metadata. A bounded
Vec now stores only dirty resident segment keys. The first edit registers its
key; repeated edits merge the span. Eviction removes the key by swap-removing
and updates the moved key's independent metadata Cell, including when its bytes
are pinned. Finalization visits only the dirty keys and clears them after stable
publication. The list holds no extra Rc and cannot exceed resident cache count.

Two new focused tests prove one flush visit after 1,000 edits with 150 resident
segments, and dirty eviction/reload while a moved key has a live pinned byte
view. The selected native SDK suite passes 157 tests/docs. Dense payload backing
is deliberately absent from this first staging variant; its unbuilt prototype
patch is preserved separately for the next comparison.

## Selection gate

Acceptance requires matched complete-workload instruction and latency results,
plus rounds, calls, grown memory and correctness accounting. The native retained
RRT control is 105,264,735,031 instructions /49 rounds; it is distinct from the
stable RRts results above. The main-checkout native retained artifact at source `ebcfd301`, Wasm `b90fd27f`,
passes Heavy16 at 105,264,785,076 instructions /49 rounds. This is +50,045
instructions (+0.00004754%), accepted by the user; all latency, rounds, calls,
memory and heap tracking match the prior control. Its five application lifecycle
checks and SDK native tests pass. The final main native artifact `6ac22a11` subsequently reproduced that exact
instruction, latency, memory and call result with its own five lifecycle checks. The typed-only stable candidate was removed from production after
its latency regression. Do not add isolated savings or transfer one artifact's
qualification to another binary.

## Qualified dirty-only result

At frozen `e0f94465`, ordinary Wasm `ecf29196`, Heavy16 completes in
**673,429,448,936 instructions /108 rounds**. This is **9.61410% below** the
745,060,274,341 /123 preceding stable control, and **4.50811% below** warm's
705,221,613,346 /115. Exact work, raw trace/source auditing and all five
same-artifact application lifecycle checks pass. The implementation replaces the
prior cache finalization scan; no dense buffer pool is present in this artifact.

| Complete workload metric | Preceding stable | Warm buffers | Dirty-only buffers |
| --- | ---: | ---: | ---: |
| Instructions | 745,060,274,341 | 705,221,613,346 | 673,429,448,936 |
| Rounds including maintenance | 123 | 115 | 108 |
| Admission latency p50 / p95 / max (s), 19,200 workflows | 53.4 / 67.2 / 69.6 | 51.6 / 62.4 / 64.8 | 47.4 / 57.0 / 60.0 |
| Receipt latency p50 / p95 / max (s), 18,000 roots | 55.2 / 67.8 / 70.2 | 53.4 / 63.0 / 66.6 | 49.2 / 58.2 / 60.6 |
| Included heap page fees | 49,298,000,000 | 125,503,280,000 | 89,799,520,000 |
| Physical peer calls | 3,900 | 2,961 | 3,226 |
| Fleet grown heap (B) | 269,484,032 | 269,484,032 | 269,484,032 |
| Fleet grown stable (B) | 288,620,544 | 305,856,512 | 298,909,696 |

Receipt latency excludes the IC ingress queue. Capacities are grown logical
memory, not live data or RSS. Heap page fees are included in total instructions;
the remainder includes stable fees, copying, codecs and computation. Dirty-only
reduces whole heap fees by 35.704B against warm; the remaining cost rises by
3.912B with the changed execution schedule. It is not a pure-computation saving.
Last-50-start mean accessed/dirty region counts fall from warm
32.315/28.968 to 17.700/13.713, supporting the scan-removal mechanism. Compared
with the preceding backend, heap fees and stable capacity are still higher.
The maximum complete reactor turn is 509,319,389 instructions, including the
flush tail after the unchanged soft 500M threshold.

Evidence: `rrt/tmp/stable-round4/fresh-dirty4k-heavy16-receipt.json`, its archived
47,428 raw trace rows and input/output hashes, and
`rrt/tmp/stable-round4/fresh-dirty4k-lifecycle/receipt.json`. Both owned benchmark
and lifecycle instances were deleted. The source remains frozen separately from
main. The actual main stable artifact `8f21ce75` reproduces these instructions,
latency, rounds, calls, page sets and capacities, with its own five lifecycle
checks and independent raw/source audit. Complete cycles differ by eight. See
[combined qualification](../integrated.md); worktree evidence alone was not
substituted for main qualification.
