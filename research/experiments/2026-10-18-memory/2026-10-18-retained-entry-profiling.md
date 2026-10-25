# Retained versus heap: work outside the lookup timer

2026-10-18. Diagnostic evidence for the near-heap performance campaign, not a
replacement for ordinary public-endpoint benchmarks. SDK code on main is unchanged.

The primary workload is one lookup per update across widely separated keys in
a 100,000-entry map. Earlier body-only results (heap 14.6k versus retained 444.2k)
excluded work before the endpoint's timer. The current matched no-op protocol
still shows a large body gap: 47.1k versus 401.6k. We investigated the excluded
work before interpreting this as the cost of accessing heap versus retained data.

## Population and measurement boundaries

Each control has its own freshly installed canister using the same canonical
wasm64 artifact. Populate all 100,000 entries beforehand in 98 update calls of
at most 1,024 entries. **No measured lookup populates, reconstructs or clones the
map.** Every population reply and measured value is checked. A successful untimed
no-op update precedes each diagnostic call or each 32-call sequence. Cycle balances
are sampled after that no-op. These pilots do not restore snapshots; they remain
separate from the snapshot-based normal benchmark. Pinned PocketIC16 and the
candidate FORMAT3/A+B/platform contracts are used.

## Executed entry prefix

A fixture-only raw export follows the normal SDK's synchronous executor context,
argument decoding, operation, reply encoding, reply and context teardown. It
records instruction counters at those boundaries, then saves six scalars for a
subsequent query. The final marker excludes saving those scalars and the function
tail; each marker also has an observer cost. It is an executed prefix, not an
exact whole-call instruction count. No SDK implementation was altered.

Middle-key lookup, three identical lookup trials:

| Control | Counter after arguments | Lookup body | Counter after reply/context teardown | Observed whole-call cycles |
|---|---:|---:|---:|---:|
| Retained Map | 811,393 | 256,313 | 1,165,190 | 9,142,380 |
| Same-core heap Map | 809,298 | 162,387 | 1,070,223 | 8,952,446 |
| std heap BTreeMap | 7,504,843 | 82,000 | 7,677,022 | 22,166,044 |
| Stable Map | 810,027 | 111,714 | 1,019,225 | 8,850,450 |

The std control's large extra cost is actual instruction-counter work before the
body timer, not merely a cycle-accounting discrepancy. The preceding interval
includes context setup and argument decoding; this experiment does not separately
attribute it to decoder computation, allocation or individual tracking faults.
Empty no-op prefix counts also depend on the populated control and vary across
the std control's trials. All raw trials, including this variation, are retained.

## Direct lookup without argument-allocation effects

A second fixture exposes one diagnostic export per control. It copies and checks
one canonical Nat64 request into a 15-byte stack array, performs a direct lookup,
and constructs a three-Nat64 Candid reply in a fixed stack array. There is no
Request/Vec allocation, general Candid decoder or executor setup before lookup.
Retained and stable still use normal `root::read`, bound module field access and
the public collection lookup. Heap controls use their direct typed lookup. This
transport bypass is diagnostic only, not a proposed application API.

After one normal no-op, make 32 actual updates with alternating low/high ranks
spread across the map. No canister queries or snapshots intervene. Three sequences
per control produce 96 calls each, 384 total; replies are checked individually.

| Control | Mean lookup interval | Lookup min–max | Mean executed prefix through lookup | Mean observed whole-call cycles |
|---|---:|---:|---:|---:|
| Retained Map | 800,789 | 735,252–895,997 | 962,109 | 8,437,517 |
| Same-core heap Map | 631,868 | 561,331–722,076 | 793,188 | 8,103,675 |
| std heap BTreeMap | 551,295 | 400,643–641,448 | 712,615 | 8,094,530 |
| Stable Map | 513,808 | 511,141–591,195 | 675,128 | 7,863,556 |

The counter immediately before lookup is 161,320 in every raw call. Prefix and
lookup columns are instruction counts; cycle debits remain a separate measure.
The retained lookup interval is about 45% above std in this diagnostic, versus
the 8.5× body gap in the normal endpoint. Removing setup increases lookup intervals
for every control while reducing complete-call debits. This is consistent with
normal setup paying first-access charges before the lookup timer, particularly
for the ordinary heap's physical layout. Exact allocator/region attribution is
still open; neither diagnostic establishes universal heap prices or a hardware
cache state. The IC resets accessed/dirty tracking for each execution.

## Consequence for optimization

Keep the ordinary endpoint table, but do not interpret its 14.6k/47.1k heap body
as a complete cold heap lookup cost. Optimize actual work, not the placement of
the timer. The Store control-cache experiment targets repeated admission metadata;
height-grouped tree allocation targets extra routing regions; Hash tiling targets
hash/key/value columns spread across regions. Retain tests for both normal public
calls and direct diagnostic access when selecting those improvements.

Evidence: [prefix raw](../2026-10-18-retained-upgrades/entry-profile/prefix.json),
[direct raw](../2026-10-18-retained-upgrades/entry-profile/raw.json), and
[source/artifact receipt](../2026-10-18-retained-upgrades/entry-profile/receipt.json).
All before/build/after-run source manifests matched. The exact diagnostic source
and original artifacts are in the isolated `entry` worktree under this campaign's
repository `tmp/` directory; the first source/receipt commits are `c24e971` and
`ff9838c`. Both freshly transformed artifacts passed typed Candid validation and
ran on PocketIC. The direct-lookup source and receipts are committed as `a5b5ae6`.
The independent IC reviewer verified the source boundaries, all 384 raw calls,
repeated traces, means and source guards. No candidate has been merged into main.

## Combined candidate repeat

Provisional SDK `25ebad6` combines the height-grouped Map, tiled HashMap/Vec
iteration changes, and range-filtered Store control copies. Diagnostic commit
`97e2f0f` applies that exact `ver1/` tree to the unchanged profiling fixture.
Fresh wasm64 preparation and Candid validation passed. All 384 direct calls and
the three before/build/after-run source manifests repeat or match as appropriate.
The counter before every direct lookup remains 161,320.

| Control | Previous mean direct lookup | Combined candidate | Combined whole-call cycles |
|---|---:|---:|---:|
| Retained Map | 800,789 | 643,629 | 8,123,197 |
| Same-core heap Map | 631,868 | 544,514 | 7,928,967 |
| std heap BTreeMap | 551,295 | 556,295 | 8,104,530 |
| Stable Map | 513,808 | 433,709 | 7,703,358 |

The retained direct interval improves by 19.6%, leaving a 15.7% gap to the
matched std control. Observed whole-call cycles differ by about 0.23%; fixed
message costs dilute operation differences, so that percentage does not mean
equal lookup instructions. Same-core heap also receives the Map algorithm and
pool changes; it is not an unchanged std control. Even std's diagnostic count
shifts slightly with the complete artifact, reinforcing the need for matched
controls. The normal endpoint's middle-key body becomes 176,647 for retained,
82,000 for std, and 32,065 for stable; these remain separate boundaries.

This range-filtered cache is an intermediate candidate result; the smaller
cache-index follow-up below is selected for final combined qualification. The
generic stable-write and full-HashMap-clear tradeoffs remain documented in the
campaign report.
Evidence: [combined raw](../2026-10-18-retained-upgrades/entry-profile/combined-range.json)
and [receipt](../2026-10-18-retained-upgrades/entry-profile/combined-range-receipt.json).

The selected corrected sorted-index SDK `83ef596`, diagnostic source `863e2bc`,
repeats the unchanged fixture with a fresh artifact. All guards and all 384
direct calls pass; each control's three traces are identical. Retained improves
slightly further to **643,035** mean direct instructions / **8,122,009** whole-call
cycles. Stable becomes **433,128** / **7,702,196**. Both heap controls remain
exactly equal to the preceding combined run. The resulting direct retained gap
to std is **15.6% in instructions**, or **0.216% in observed whole-call cycles**.
These are separate metrics; the latter includes fixed message overhead.
The corrected cache skips empty reads, preventing an empty copy from interfering
with an existing nonempty cached range. Final combined qualification passed:
791 native tests, ten actual Wasm variants, and the separate public-operation
suite with 600 isolated and 4,608 consecutive update measurements. These direct
diagnostic measurements remain a different artifact and timing boundary from
that normal public suite. Evidence: [selected raw](../2026-10-18-retained-upgrades/entry-profile/combined-index.json)
and [selected receipt](../2026-10-18-retained-upgrades/entry-profile/combined-index-receipt.json).
