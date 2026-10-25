# Pool placement and cold sequence operations

The first actual-IC candidate improved broad sequence reads but regressed some
single reads and prefix removals. A native ordered-address trace isolates two
different causes: an avoidable remote free-list write, and placement-dependent
read mapping. Production stayed unchanged during this investigation.

## Trace qualification

The fixture reproduces the collection benchmark's one root and directly bound
Deque/AppendLog/HistoryRing, ascending `0..n` construction in 512-entry scopes,
Store reopening between messages, and an unchanged populated snapshot before
each operation. Single reads target `n / 2`; Deque removes its first 32 values;
Log calls `prune_before(32, 32)`. Both 10,000 and 100,000 entries and both storage
placements are recorded. All 16 Deque/Log before/after allocation-block counts
and allocated-byte totals exactly match the corresponding actual-IC pilot.
Four Ring traces are additional native evidence; Ring was absent from the pilot.

Each CSV preserves request order, phase, backing, offset, length, and crossed
4-KiB/64-KiB regions. Phase 1 opens Store and enters the root scope, phase 2 is
the collection operation, and phase 3 completes its scope. Retained physical
offsets include the actual SDK's 16-MiB plus 64-byte base. Stable offsets start
at zero. These are **requested backing ranges, not observed IC page faults**;
native VecMemory does not reproduce IC mapping behavior or scratch writes.

Evidence lives in [the region probe](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/region-probe).
`baseline-*` is the qualified prior Store. `pre-active-*` is the candidate before
the subsequent active-slab fix. The original 40-case native access cohort is
preserved separately under [pre-active](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/pre-active),
including its original names and hashes.

## Prefix removal: a remote list-head write

When freeing the first slot of a previously full slab, the candidate prepends
that slab to the class's available list. The old list head is the partially
filled allocation slab at the tail of the collection. `add_available` writes
its `prev` field at `head + BLOCK_HEADER(96) + S_PREV(48)`, or `head + 0x90`.
That tail can be far away from the prefix being removed.

| Fixture | Baseline extra write region | Candidate extra write | Candidate Store offset |
|---|---|---|---|
| Retained, 100k, Deque remove32 / Log prune32 | None | Retained 64-KiB region 271 | `0xf2090`, 8 bytes |
| Stable, 10k, Deque remove32 / Log prune32 | None | Stable 64-KiB region 1 | `0x1f090`, 8 bytes |
| Retained, 10k | Retained region 259 | Retained region 258 | `0x23090`, 8 bytes |
| Stable, 100k | Stable region 25 | Stable region 14 | `0xee090`, 8 bytes |

“Extra” excludes regions already accessed while opening and entering the scope.
At retained 100k the baseline reads one extra region, 261, without an extra
write. The candidate instead reads region 258 and writes region 271. The actual
pilot's Deque remove32 rises from 414,416 to 566,434 body instructions; Log
prune32 rises from 285,091 to 438,831. Stable 10k Deque remove32 rises from
492,962 to 644,656. The previously measured IC regional charges make the new
remote write a strong explanation for those increases; the native trace itself
does not measure the charge.

The implemented shared allocator fix keeps its current allocation slab separately from
the list of reusable slabs. Freeing an old full slab then does not have to update
the far-away active tail's `prev` field. This addresses the allocator's mutation
pattern without changing collection algorithms, delaying frees, or hiding work
outside the measured scope. Actual-IC evidence must establish its instruction
effect before reporting a performance win.

The post-fix trace is now recorded as `final-*`. All eight Deque/Log removal
cases have **zero additional write regions** beyond those touched while opening
and entering the scope: all four remote writes in the table disappear. Deque
operation-body writes decrease from 76 to 75; Log writes decrease from 14 to 13.
The complete request lists, baseline/pre-active/final comparison and source/binary
hashes are in the region-probe artifact directory. All 12 ordered single-read
traces are byte-identical before and after this mutation fix, so it does not
change the read-placement mechanism below.

## Single reads: access order and region placement

At retained 100k both versions issue the same six collection-body read requests.
The baseline's additional 64-KiB regions are 261 and 269. The candidate's are
258, 262 and 263: one more region, despite fewer total allocated bytes. The
actual Deque single read changes from 259,788 to 340,071 body instructions,
an increase of 80,283. This supports a cold-region placement explanation rather
than added traversal steps.

Stable 10k is subtler: the 64-KiB union is unchanged. The ordered stable requests
show which 4-KiB pages repeat:

| Version | Stable Store offsets in request order | 4-KiB pages |
|---|---|---|
| Baseline | `0`, `0x7060`, `0x9700`, `0x1a0c0`, `0x1b930` | 0, 7, 9, 26, 27 |
| Candidate | `0`, `0x7060`, `0x9240`, `0x9700`, `0x14390` | 0, 7, 9, 9, 20 |

The first request opens stable metadata; the remaining four access the sequence.
Only the candidate repeats page 9. The IC probe previously established that a
first small stable read can copy without mapping, while another read of that
same OS page triggers mapping. Combined with that evidence, this repeated page
explains the observed approximately 80k increase as an inference. Merely counting
the distinct 64-KiB regions would miss it.

At retained 10k the same layout instead removes one additional read region,
and the pilot's single read improves by approximately 80k. Consequently one
midpoint cannot establish whether pooled placement improves typical point reads.
The appropriate next check is a distribution of independent positions under
the same snapshot policy. Do not pad layouts to make only the midpoint win.

## HistoryRing overwrite: a separated radix leaf

The broader actual-IC collection matrix exposed another placement issue after
the active-slab correction. At capacity 100,000, overwriting 32 entries costs
approximately 164k more body instructions in either placement. The ordered
[Ring overwrite trace](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/ring-overwrite)
reproduces the exact capacity, ascending construction and pushes
`100000..100032`. It labels each push separately. All four 10k/100k native
before/after physical allocation totals match the actual-IC fixtures; inserted
and evicted values are verified.

At push 16 the old head chunk becomes empty. Push 17 needs a new tail chunk and
inserts its link into the radix directory. The baseline's last index leaf and
tail payload happen to share a dirty 64-KiB region. Separate 256-byte index and
272-byte chunk pools place the candidate's leaf and payload in different regions:

| Placement, 100k | Baseline radix write / tail region | Candidate radix write / tail region |
|---|---|---|
| Retained | Index `0x1a1c90`, both region 282 | Index `0xd4dd0`, region 269; tail region 271 |
| Stable | Both region 25 | Index `0xd0dd0`, region 13; tail region 14 |

These offsets are Store-relative; retained region numbers include the platform
base. The candidate's index write is eight bytes at push 17. It is an ordinary
`index_insert`/`index_set` write, **not** another remote available-list pointer.
Net allocated blocks and bytes remain unchanged across overwrite32 in both
versions. The candidate's retained body requests decrease from 64 reads and
125 writes to 63 reads and 117 writes; stable requests decrease from 66/127 to
65/117. Nevertheless it needs two extra write regions instead of one. This
supports the additional dirty-region charge as the main cause of the measured
regression; native counts do not themselves measure that charge.

The appropriate experiment is a shared placement class for a sequence's index
and chunks, keeping the logical radix node width at 256 bytes. It should be
evaluated across value sizes, growth, reclamation, point positions and other
sequences before adoption. Merely improving a single Ring fixture is insufficient.

The [isolated native affinity experiment](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/sequence-affinity)
now reproduces 24 exact operations with only this allocation-class change. It
removes the extra Ring write region in both tiers, reduces Ring overwrite body
reads by four, and removes the extra midpoint read region at retained 100k and
the repeated stable page at 10k. u64 Ring allocation falls by one 256-byte pool
control. These native findings support the placement mechanism, but do not
justify applying the policy to every element layout.

The [wide-type qualification](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/affinity-footprint)
rejects universal padding. At 32,000 entries, fixed 64-byte objects and inline
values bounded to 64 bytes use one chunk per 4-KiB slab. Enlarging their radix
allocations to the chunk class raises physical allocation by 130,816 bytes
(3.166%). More seriously, 32 distributed indexed reads keep exactly the same
request count and byte count, but touch 37 versus 67 distinct 4-KiB regions.
Retained 64-KiB read regions rise from 34 to 58; stable regions rise from 35 to 60.
The 90 eight-byte radix reads alone spread from three 4-KiB regions to 33 and
from three 64-KiB regions to 30. This is a working-set penalty, even when the
total space overhead looks modest. These are requested regions, not native
measurements of IC mapping or instruction charges.

The bounded isolated candidate therefore shares an allocation class only when the
chunk size is between 256 and 512 bytes, inclusive. Otherwise it keeps compact
256-byte radix nodes. This bounds index padding to twice its logical width and
avoids assigning wide-value indexes to one-slot slabs. Qualification covers both
eligibility boundaries (7/8-byte and 15/16-byte objects), plus restoration of
compact wide-value footprints and distributed reads. The universal experiment
and its evidence remain preserved; the bounded policy is a separate candidate.

The [bounded native qualification](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/affinity-bounded)
uses the same 32,000-entry fixture in both tiers, verifies every drained value,
and records 32 distributed indexed reads after reopening Store:

| Element profile | Chunk bytes | Full physical allocation, compact → bounded | Read-body distinct 4-KiB regions | Read-body distinct 64-KiB regions, retained / stable |
|---|---:|---:|---:|---:|
| Fixed object 7 | 240, excluded | 290,304 → 290,304 | 37 → 37 | 5 / 6, unchanged |
| Fixed object 8 | 272, eligible | 327,168 → 322,816 | 37 → 61 | 6 / 7, unchanged |
| Fixed object 15 | 496, eligible | 617,984 → 625,920 | 37 → 64 | 10 / 11, unchanged |
| Fixed object 16 | 528, excluded | Identical | Identical | Identical |
| Fixed object 64 / variable inline 64 | 2,064 / 2,320, excluded | Identical | 37 → 37 | 34 / 35, unchanged |

All excluded profiles reproduce the compact implementation's **exact ordered
request lists** and empty/full/drained statistics. Wide profiles also match the
earlier independently recorded compact fixture. Eligible profiles retain the
same read count and bytes and improve drained pool capacity, but spread their
directory requests across more 4-KiB regions. For both eligible boundary types,
the 90 radix-pointer requests spread from three to 30 distinct 4-KiB regions;
consecutive same-page pairs across the complete read body decrease from 37 to
16. Their unchanged combined 64-KiB union does not make that tradeoff free:
stable-memory mapping depends on order and repeated page access as well.
Actual IC measurements qualify the common u64 profile;
these native boundary cases establish layout bounds and correctness, not
instruction improvements for every eligible element type.

The bounded policy is now integrated into production. A fresh
[accepted native cohort](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/accepted-affinity)
reruns all 40 access cases with unchanged harnesses and checksums. Its 50 compiled
inputs remain identical before and after execution; all 42 Store/derive Rust
source files are byte-identical to the bounded experiment, explicitly linking
the six-profile evidence to production. The first u64 chunk rollover now uses
the existing class: compared with the post-active-slab candidate, requests fall
from 59 to 27 reads and 47 to 20 writes, written bytes from 1,500 to 776, and net
new physical allocation from 4,352 bytes to zero. Earlier cohorts remain
preserved. These are logical native counters; actual IC qualification and its
broader workload distributions remain the source of performance conclusions.
