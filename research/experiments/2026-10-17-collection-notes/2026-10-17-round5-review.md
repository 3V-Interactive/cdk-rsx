# Independent review: round five

Baseline: `a86104512464a5c1f25e7bf1491f4347144469ce` and the accepted
[041451 comparison](../../archive/benchmarks/reports/bench-2026-10-17-041451-comparison.md).
**Final decision: ACCEPT** the exact four-change composition after independent
source, full repeated benchmark and all 27 actual-Wasm qualification reviews.
The source releases and standalone screens below retain their narrower scope.
Reviewers did not build or change production code.

The baseline still spends approximately 85,000 body instructions outside the
inner operation per call. This is material for small operations, but the interval
alone does not attribute that cost to removable Store checks. Large bounded
clears and individual mutations retain substantial inner costs. All 552 ordered
Map cases were unchanged in the preceding round. These observations support
examining shared publication and bounded deletion, without reviving the rejected
general field cache or weakening dynamic ownership checks.

## Source review

The cold stable Object read in a mutable scope passes independent review.
It reuses the existing immutable scope's bounded header/prefix read and existing
Write admission caches. Resource/layout, allocation authority and requested
bounds still precede decoder exposure. No cache borrow crosses the callback;
successful reads alone publish cached admission. The immutable Write loan
excludes mutation during the callback. Existing invalidation handles relocation,
free, retirement and reuse, while ordinary payload mutation remains visible.
No service cache, epoch, public API or cross-call lifetime is introduced.

Exact reviewed patches under [access/](../2026-10-17-round5/access):
source `0ff3563300564ee3ef73f4ed7d4bc12a810cf065d044e960b77db613afbdeb9a`;
tests `9a6b6cca970af68d253256d798f49c6dc52cdd75570bb3f65854b2488b50db61`.
The eight focused tests cover both scopes/backings, narrow warm and distant-field
fallbacks, failed admission, nested callbacks, mutation visibility and reopen.
Their execution remains the measurement owner's responsibility.

The allocator's direct coalesced-extent publication also passes source review.
It preserves buddy state, free-list unlinking, independent live authority and
reserved-byte accounting while avoiding temporary publication and rediscovery.
The same refill invariant proves that no completed group operation leaves a
free extent at order eight or above; allocation scans can stop before those
empty heads. The admitted live member also establishes its immutable group
control's lifetime. Conditional final-live-block trimming remains unchanged.
Boundary, stale-handle, root/free, isolation, reopen and bounded retirement tests
cover the changed paths.

Exact allocator patches: source
`bff3e78ba38fa0f4815e8afb340359559d04f5c7920e35566d68f5c606e390a3`;
tests `1e82058587474bf753ad7a618c5a5b577e7fc0a73607e0bf9d974d4623c37f3e`.
Independent reconstruction matches the immutable baseline and author manifests.

Ordered Map prefix clearing passes source/test review at patch
`73be14dff9afe461062b7cab41445882fbe60cafd226afe7b293f89d82f67924`.
Only the prefix-deletion profile borrows additional right-leaf entries, bounded
by donor surplus and remaining deletion budget plus the one required repair.
A successful deletion has removed at least one entry, so the expression remains
safe even for `usize::MAX`. Donor minimum and recipient capacity hold; default
point deletion and branch repair keep their original algorithm. Moved entries
retain ownership, and recipient publication precedes source-slab rewrite.
Both placements have exact-budget, odd-capacity/deep topology, leaf-chain,
cursor, repeated-reference and variable-payload survivor tests. All three source
outputs reconstruct exactly from the immutable baseline. Generic code generation
can still change ordinary operation costs, so matched controls remain necessary.

Hash structural clearing passes source/test review at patch
`7a6e5fb4f7ef271589744fe55076f0548bc780c78c6cc30e191c378959db4a86`.
Its bounded traversal preserves the existing cursor prefix: ascending branch
children, leaf groups from the end, then collision-chain heads. It reuses the
saved reference ledger and ordinary/private release operations, repairs partial
chain heads, and frees only drained structural nodes. No application decoder or
hash callback runs while parent links await publication. Root and logical length
are published once; ordinary frees and reference changes still maintain their
existing revision updates. Zero-budget and empty calls remain no-ops. Six focused
tests cover exact survivors, deep/collision shapes, disabled decoders/hash,
duplicate key/value references, rooted aliases, mixed payloads, reopen and host
rollback. Both files independently reconstruct from the baseline and match the
frozen manifest.

## Measurement boundary

The [round-five pin](../../archive/artifacts/2026-10-17-round5/baseline.json), SHA
`8003f39865cafd2ae2f45aeee2846f538bee6fc6f199a70e5b74e3dcec5a260f`,
matches thirteen frozen evidence inputs, 195 harness inputs, the runner and all
26 baseline Wasms. The reporting successor changes only its pin and round/control
labels; its suite reader is unchanged. Fourteen recorded offline checks pass.
Selected screens retain complete cohorts and nullable memory metrics; final
acceptance requires the combined repeated matrix and relevant lifecycle checks.

The separate Hash-clear diagnostic uses identical native source before and
after the change, fresh maps for each budget/backing, and resets counters before
the measured Write scope. Exact survivor checks run after counter snapshots.
Its hash/decode/equality and backing-call counts are causal diagnostics, not IC
instruction charges or physical page counts. Authoritative compressed baseline
evidence is reused by path and hash instead of copied into another full archive.

## Screen evidence

The [Write-fusion screen](../../archive/artifacts/2026-10-17-round5/access/comparison/summary.json)
passes independent numeric/provenance review. Its 1,492 cases show 494 improved,
910 unchanged and 88 regressed body intervals; inner intervals show 501 improved,
910 unchanged and 81 regressed. All observed memory metrics are unchanged;
216 operation and four population Bloom counts remain unavailable. This is one
candidate trial versus three control trials, not established candidate repetition.

Stable Radix existing-value updates improve about 17.2%, missing-key removal/take
36.4–43.3%, and Bloom clearing 31.1%. Those existing-value updates actually change
the value. Ordinary Map reads remain unchanged. The largest body regression is
stable NodeStore removal of 32 entries: 222,344 instructions, or 0.941682%.
The largest inner percentage is its `is-empty` case: 111 instructions, or
0.978922%. All 88 body-or-inner residuals remain in the linked evidence. These
workload-specific gains support provisional selection without claiming a general
scope-floor or point-operation improvement.

The exact 414-input source, eighteen Wasms and compiler closures, 36 shards,
complete sample union, unchanged harness/runtime, requests/outputs, every measured
snapshot, guards, cleanup and 126 native executions verify. The focused fixture
contains eight tests; an initial preparation message incorrectly said nine.
The final repeated and lifecycle gates below subsequently qualified this composition.

The [Hash-clear screen](../../archive/artifacts/2026-10-17-round5/hash-clear/comparison/summary.json)
also passes independent numeric/provenance review. All 348 cases yield sixteen
improvements, 320 ties and twelve regressions in both intervals. HashMap clearing
100,000 entries across 98 calls improves 37.72788% retained and 41.41303% stable.
All twelve losses are HashSet remove/take cases; the largest adds 140 instructions
(0.073285% body, 0.133004% inner). All 20,880 operation-memory and 160 population
metrics remain unchanged. Exact requests, outputs and snapshots match controls.
The 415-input archive contains precisely the two approved changes; four Wasms,
compiler closures, eight shards, guards, cleanup and 52 native executions verify.
The identical native diagnostic records zero key hash/decode/equality calls and
fewer successful backing calls/bytes; it does not attribute IC instruction fees.

The [Map-clear screen](../../archive/artifacts/2026-10-17-round5/map-clear/comparison/summary.json)
passes independent review: 608 cases show 84 improvements, 524 ties and no losses
in either interval. Clearing 100,000 entries across 98 calls improves Map by
49.16497% retained and 51.38107% stable, and Set by 55.59132% and 57.46104%.
All 36,480 operation-memory and 160 population metrics remain unchanged. Point,
insertion, population and scan controls tie; the report distinguishes sixteen
clear gains from 68 much smaller removal/take/pop/retain improvements. Exact
requests, outputs and snapshots, the 414-input source with three approved changes,
four Wasms, eight shards, cleanup and 54 native executions verify. Actual Wasm
size increases by 4,596–4,655 bytes (0.37–0.40%), consistent with the additional
statically selected repair path. The concise reports for all three completed
screens pass their displayed tables, links, input hashes and scope qualifications.

The [allocator screen](../../archive/artifacts/2026-10-17-round5/allocator/comparison/summary.json)
also passes independent numeric/provenance review: 1,960 cases show 132 gains,
1,796 ties and 32 losses in both intervals. All observed operation and population
memory metrics are unchanged, with 216 and four unavailable values respectively.
The largest relative body loss is 57 instructions for Cell replacement with an
empty value (0.031339%); the largest absolute loss is 412,161 instructions for
retained HashMap full clear across 98 calls (0.00377855%). The 414-input archive
contains exactly the three approved allocator changes; all 26 Wasms, compiler
closures, 52 shards, exact sample union, cleanup and 158 native executions verify.
These small shared-layer gains do not make the standalone improvements additive.

## Combined source release

The [six-patch composition](../../archive/artifacts/2026-10-17-round5/combined/composition.json),
SHA `0bd5d97a343f2576053611b36ad751c66d4038da0e566769b0933803f79bfd40`,
reconstructs independently from the immutable baseline: all 37 hunks produce
exactly the nine declared source/test files. The shared `storage.rs` changes
remain disjoint. All 335 live and archived qualification inputs match the
[source manifest](../../archive/artifacts/2026-10-17-round5/qualification-final/source.json),
SHA `c9ed59d3414de2354b20199f8c4448954ca2b9c2192c09c3ad4fe3fa73aebb34`.
These are the only baseline source differences. There is no new public API,
persisted layout, service cache or benchmark workload change. Source release
permits the final combined native, repeated full benchmark and IC qualification;
those outcomes still determine acceptance.

The final native/static receipts independently verify 731 all-feature executions,
four Shop V1 executions, 155 Store executions without derives and 275 Collections
executions without derives: 1,165 overlapping passes and three existing ignored
doctests. Recorded command exits, individual test counts and log hashes match.
These are fresh combined-source results, not the sum of standalone candidate tests.
The freeze helper is byte-identical to the preceding accepted round; the provenance
helper changes only the scope description. Actual IC execution remains separately
qualified by its final artifacts and receipts.

## Final performance review

The [045958 full comparison](../../archive/artifacts/2026-10-17-round5/final-comparison/summary.json)
passes independent reconstruction: all 2,940 medians, 8,820 samples, 78 shards,
exact sample union, source/artifact/compiler identities, unchanged harness and
cleanup verify. The 415-input benchmark archive contains exactly the nine reviewed
changes; all 26 measured Wasms match their frozen builds. Instructions, complete
step records and observed memory repeat exactly across all three trials. Requests,
outputs and committed snapshots match the accepted control.

Body intervals improve in 931 cases, tie in 1,887 and regress in 122; inner
intervals improve in 945, tie in 1,887 and regress in 108. All 126 body-or-inner
residuals are retained. Four inner-only stable NodeStore losses at 10,000 entries
add 3, 3, 93 and 37 instructions. Every observed operation-memory metric
(177,696) and population metric (1,584) ties; 324 and six respectively remain
unavailable. This does not measure allocation traffic or transient peaks.

The principal tradeoff is three stable NodeStore cases at 10,000 entries:
scan after removal adds 9,839 body instructions (1.949%), insertion of 32 entries
adds 49,149 (1.666%), and prefix scan adds 4,497 (1.329%). The greatest inner
percentage is scan after removal, 2.377545%. The largest absolute residual is
the 100,000-entry NodeStore 32-entry-page traversal, adding 628,170 body
instructions; the next is retained Radix full clear, adding 94,879. These measured
residuals do not establish a particular compiler or allocator cause.

The substantial bounded Map/Set and Hash clear improvements, unchanged common
lookup controls and unchanged observed memory justify these disclosed losses.
Each 100,000-entry full clear totals 98 bounded messages; it is not one ordinary
update with time slicing. Performance review supports acceptance of this exact
composition; actual IC qualification also passed as recorded below.

The [new-collection qualification](../../archive/artifacts/2026-10-17-round5/new-collection-qualification)
and [clear companion](../../archive/artifacts/2026-10-17-round5/clear-qualification) pass independent
actual-artifact review: twelve plus two Wasms, 439 plus 248 archived source
members, 62 plus thirteen artifacts, compiler closures and wasm64 profiles match.
All 219 shared inputs match the final qualified composition. Eight lifecycle
cases and two distinct V1-to-V2 conversion cases pass. Each clear placement passes
three late-trap rollback/retries, exact references/survivors, partial KEEP with
23/8/8 entries and 79 reference occurrences, zero/maximum budgets and drain/refill.
Final live private slots, bytes and retired count are zero; the 64 KiB pool reserve
remains. Owned processes and temporary state are removed. These probes do not
claim a separate ordered Set fixture, query-side clearing, old-format migration
or full retained-image comparison.

The [existing thirteen-Wasm qualification](../../archive/artifacts/2026-10-17-round5/qualification-final/qualification.md)
also passes independent review. All 335 live/archive inputs, both 324-input
before/after build guards, 51 canonical/archive artifacts and thirteen installed
Wasms match. Successful runner exits, runner/server hashes, owned cleanup and
actual SDK growth/query-discard/trap/retry, root installation, typed/nested
conversions and sparse high-address outcomes verify. Actor installation consumes
4,103,630,333 instructions over three rounds; its late failure restores both
backing images and the old binary. Same-geometry nested lookup costs 1,037,366
instructions with and without the 8,192-entry retirement backlog.

The first IC attempt failed only when publishing to an unsupported absolute
report path. Its failed receipt/log remain; the corrected unchanged runner
produced the audited successful report. The apps receipt is identical to the
already successful first attempt. No source or artifact rebuild occurred.

The [final matched report](../../archive/benchmarks/reports/bench-2026-10-17-045958-comparison.md) and
[accepted decision](2026-10-17-round5.md) preserve all 126 residuals, timing and
memory scope, and the bounded-message interpretation. **ACCEPT:** no correctness,
provenance or performance-selection blocker remains. The measured NodeStore
tradeoffs are explicit; this is not a universal speedup. Further optimization
requires its own evidence, not weaker authority checks or broader claims.

Final editorial closure passes: the accepted comparison preserves the previously
audited numerical tables exactly; all 35 links and eighteen evidence hashes match.
Current kernel, locality, collection/allocation guides, verification and latest
result pointers agree with the selected source and receipts. The decision is
`86e3ca90b88825a9eaae88e9bce7956efd3942ff531f69b79f6a6ce6558cad46`;
the final comparison is
`1e95e6f33368b5a9b30d3d82942316ebf56f7c392448b5dede980210a4913fc0`.
No unchanged runtime checks were repeated for these documentation edits.
