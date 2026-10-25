# Map sorted-writer experiment

Baseline: `1eadee26811bbee62521ae24abee52154adda695`. The isolated non-consuming
Map candidate `ad36f0c108c702f7d5b87b6d9dd633ccca4ac300` has passed its IC gate
with explicit tiny residuals below. The parent accepts it and the separate
ordered authoring follow-up `63959132aabb057df02aa9112d40dedf82a73b1b`, including
the latter's small-case setup costs. Both pass native and independent actual IC
gates. This is not a zero-regression result. Ordinary unordered
`from_iter`/`extend`/`filter_map` semantics remain unchanged. There is no new
public builder API.

## Primary research and local implications

[Raman, Sarkar, Olma and Athanassoulis, *Indexing for Near-Sorted Data*, ICDE
2023](https://cs-people.bu.edu/mathan/publications/icde23-raman.pdf) treats input
order as an ingestion resource. Its buffering, append and bulk-loading techniques
avoid repeated searches, while its read-performance work also shows that faster
ingestion does not by itself establish a good resulting index. We use the frozen
Map scan's exact order, rather than adopting near-sorted buffers, filters or new
ordinary-read metadata. Their reported speedups are not predictions for this
Store or the IC.

[PostgreSQL's official `nbtsort.c`
implementation](https://doxygen.postgresql.org/nbtsort_8c_source.html) builds
successive levels from sorted input and holds a pending page at each level. Its
comments explicitly account for later insertion splits when choosing page fill.
This supports a bounded leaf/right-spine workspace. PostgreSQL's page-fill
policy does not establish our payload-slab capacity or IC instruction cost.

These sources were read before implementation on 2026-10-17. Neither requires
collecting the already sorted source into a whole-map buffer.

## Previous failures and the next distinction

The previous experiments are preserved under
`research/experiments/2026-10-17-store-next/upgrade/variants/`. Dense and balanced
headroom policies failed later-operation gates. Matching ordinary sorted-put key
topology then passed the scalar gate but did not preserve payload growth history.
The uniform `(u64, [u8; 2048])` value has **2064 canonical bytes**, despite a
2056-byte object representation. With a 32-entry leaf, a completed 16-entry left
leaf needs 33,024 bytes. Ordinary insertion first reached 32 entries (66,048
bytes), then split 33 entries into 16/17. Its left slab retained 131,008 usable
bytes; the direct half-leaf builder retained only 65,472. The later 31-to-32
growth therefore allocated an additional 64 KiB only on the builder path. This
mechanism is evidenced, including the exact aggregate allocation difference.

The proportional half-leaf reservation follow-up fixed that boundary but still
regressed four of 60 repeated payload operations by 3–8%. That residual remains
unattributed. Equal occupancy, equal capacity, or a cost increment near an IC
tracking charge does not prove a cause. We will preserve raw costs and use native
allocation addresses only as partial attribution; they do not expose all runtime
tracked regions.

The new candidate advances an actual current leaf through its ordinary full
capacity `c` before splitting `c+1`, preserving the preceding records' actual
payload extent, including heterogeneous values and reference ledgers. It follows
compact-root promotion and every actual slab-capacity transition too. Thus the
candidate does not skip ordinary allocate-before-free events merely because its
final capacity would match. Pending data is published before a staged cursor is
saved. An empty session does not allocate persistent storage. Workspace is one
compiled leaf plus the right branch spine, with bounded gather/reload buffers;
source destruction belongs to a separate driver contract.

## Implemented candidate

`map/sorted_writer.rs` contains the private writer. `MapConversion` retains the
existing frozen source scan and replaces its target `put` calls with buffered
append calls. `CollectionConversion` and Store are unchanged. No persisted field,
format, feature flag or ordinary Map operation is added or changed.

The trusted Map adapter preserves each frozen key exactly once in order. This is
the proof for its private append capability; no unchecked sorted-input method is
exposed to applications. Existing arbitrary-order Map/Set constructors retain
their duplicate-last-wins semantics. `Map<K, ()>` exercises the same writer's
key-only representation without introducing a Set migration API for an unchanged
schema. The isolated `ad36f0c` source changes migration only; its independent IC
measurements below do not qualify the later authoring follow-up.

On resume, the writer reads the target's rightmost leaf and branch spine. It
encodes/retains each new entry once. It saves the leaf when actual payload bytes
exceed its slab capacity, on a full-leaf split, and at a bounded return. Compact
promotion uses the same allocation/copy/free helpers as normal insertion. On a
split, it first saves the preceding `c` records, allocates/writes the right half,
and then saves the left half while retaining the preceding full-leaf capacity.
Branches use the existing separator insertion/split methods. Pending branch
writes and metadata publication finish before the engine saves a continuation.

After a save/promotion/split, the writer reloads its current leaf. This discards
all `Stored` locations that might address a freed or repacked slab. New references
are retained before publication; copying existing entries during split/promotion
does not retain them a second time. The source remains intact for root/ancestor
replay, abort, alias detection and later source reads allowed by the current
contract. No consuming authority is inferred from input order.

The logical work charge is not a bound on total transient memory: encoded values,
reference ledgers, gather buffers, and the cached branch spine also use space.
Their extents stay bounded by compiled Map geometry. Direct Map item static
charge is at most `512 + 4096 + 4096 = 8704` bytes, so a fresh installation
allowance of 64 KiB admits at least seven direct Map entries. Nested remaining
allowances and explicit staged budgets can produce smaller batches.

## Native receipts and independent review

- [Writer controls](evidence/history-writer-native.log): six passed, including
  empty-session nonallocation, exact ordinary topology/slot/block-address and
  slab-capacity equality in matched independent stores, uniform canonical2064
  and fixed2048 payloads, heterogeneous values, odd seven-entry wide-key leaves,
  both placements, real `Store::open` after bounded finishes, later growth/split,
  removal, clear/refill, and shared reference ledgers. Small scalar populations
  reopen after every entry. Larger scalar cases include a multilevel branch
  split at 5,000 entries. Shared-child inbound counts equal the exact completed
  prefix after every reopen and return to zero after clear.
- [Existing migration controls](evidence/history-writer-replay.log): 31 passed
  (dynamic upgrade10, module reference upgrade6, new collections2, upgrade13),
  including nested replay, aliases, abort and strict budgets.
- `rustfmt --check` and `git diff --check` passed. The first test compile used a
  generic constructor function item where a higher-ranked closure was required;
  [its failure](evidence/initial-test-closure-compile-failure.log) is retained.
  The closure fix precedes the passing receipts and source freeze.
- Allocator lane's independent read-only review is source-pinned in commit
  `5a43d18`; it found no physical allocation, stale-slab, reference-retention or
  publication-order blocker. This is source-safety review, not an IC performance
  acceptance.

Native matching allocation addresses do not establish identical IC tracked
regions or transient heap state, and do not attribute the earlier reservation
residual. The independent IC lane will decide performance acceptance from raw
matched measurements.

## Isolated actual IC qualification

The IC lane built the candidate V2 pair against source inventory
`9e9cc98fcbea2d5c747735617fd7ef77e8ac284c40a6037d69b36f39ba48d430` with
unchanged before/after inventories. Its recorded Git head is research-only
descendant `f43fd03`; SDK implementation is exactly `ad36f0c`. Exact source
endpoint/native Candid/final Wasm export checks and forced root compilations
guard artifact attribution. Baseline V1 artifacts are reused byte-for-byte. The
same Rust PocketIC16 runner SHA256
`985c119ac0aff07599fc73e753f3e875b9b0d2bc76a15bdeb980092795ec29f8` executes
both sides. Installation rate limiting alone is disabled; instruction/page
limits remain unchanged.

The measured prefix starts at `post_upgrade` entry and ends in startup binding
after conversion and cleanup. It excludes the tail, compilation and
`pre_upgrade`; it is not total upgrade instructions. Complete charged-cycle
differences are recorded separately. Full source/artifact/fixture hashes and
exact per-cohort values are retained in [isolated-qualification.json](isolated-qualification.json),
linking the IC lane's raw comparisons.

| Profile | Entries | Retained prefix change | Stable prefix change |
|---|---:|---:|---:|
| Scalar | 100 | −1.80% | −2.25% |
| Scalar | 10,000 | −36.48% | −46.90% |
| Scalar | 100,000 | −44.08% | −55.26% |
| Framed payload | 100 | −16.61% | −17.25% |
| Framed payload | 4,096 | −36.02% | −37.07% |
| Framed payload | 49,152 | −36.94% | −38.04% |

The payload gate has 42 lower, 18 equal and zero higher ordinary-operation rows.
All three snapshot-restored instruction/memory samples repeat exactly. All 2,262
memory comparisons match. The scalar gate has 38 equal and four higher rows:
maximum insertion at 10,000/100,000 in both placements costs **exactly one extra
instruction**, at most 0.000108%. All 156 scalar memory comparisons match. The
parent explicitly accepts this negligible constant; this is not a claim of zero
regression. No cause for that single instruction is inferred.

Complete charged cycles for the 100-entry scalar upgrade rise 0.3575% retained
and 0.3528% stable; the 100-entry payload upgrade rises 0.0595% and 0.0454%.
These real residuals remain visible despite the lower prefixes. Larger cohorts
have lower charged cycles too. Final live allocation and backing extents match
baseline, as intended: this writer preserves payload reserve rather than claiming
the rejected compact builder's live-memory reduction.

The repeated payload gate verifies the known 31-to-32, 32-to-33 and full-gap-fill
boundaries. The broader heterogeneous/reference/rollback installation oracle and
final integrated source remain separate qualifications owned by the IC lane.

## Separate existing-API authoring follow-up

After the isolated gate, the parent authorized `6395913` to use the writer in
existing `Map::copied`, `Set::copied`, and Set union/intersection/difference.
Those operations already produce strict ordered output into a fresh independent
target. Equal Set keys still choose the left representative once. The arbitrary
input constructors and key-changing transforms do not acquire an ordering
assumption. No application knob, new public API, persisted mode or normal Map
operation check is added.

The writer's Store arguments become generic `S: StoreWrite + ?Sized`, preserving
existing public capability signatures; the write/allocation algorithm is
unchanged. `copied` consumes decoded source-owned entries before writing its
independent target. Source cursors remain admitted because only target resources
change. Empty Map copies skip writer setup. Each operation finishes its target
before returning a handle for attachment.

[ordered-authoring-native.log](evidence/ordered-authoring-native.log) passes nine
controls. Added public copies from descending source trees match ordinary identity
`filter_map` output allocation addresses/capacities/slot offsets/statistics for
heterogeneous values and wide keys after real reopen. Set copy/algebra matches
independent `BTreeSet` models and ordinary sorted construction through multilevel
branches. Shared payload references count 194 after copy, 97 after clearing the
source and zero after clearing the copy. Ordering-equivalent reference-bearing
Set keys retain the left representative; exact inbound counts 388/145 return to
zero after all sources/results clear.

[ordered-authoring-semantics.log](evidence/ordered-authoring-semantics.log) passes
48 existing tests: Map bulk14, scoped ordered3, and the previous 31 migration
controls. Independent source review found no ordering, borrow or reference
blocker. The preceding `ad36f0c` migration numbers must not be attributed to this
separately qualified follow-up.

The typed public-authoring fixture is frozen in research commit `9ef6be0` with
[exact source and API hashes](authoring-canister-freeze.json). Its retained and
stable native controls both pass: fresh copy/algebra results match independent
models and complete payload bytes, source identities remain unchanged after
target mutation, and replacing a result completes reclamation. Its counter
includes previous-result detachment and reclamation, full source traversal,
construction, same-scope attachment and final publication. The IC lane's
separately frozen derivative adds a timed scan endpoint and uses a unique app
package; both SDK sides must use that same derivative. These are research
endpoints, not public SDK API additions.

The [authoring qualification pin](ordered-authoring-qualification.json) links
the IC lane's exact raw, build, source, fixture, runner and comparison records.
The measured nine-endpoint derivative uses a distinct package identity; the
original eight-endpoint preparation artifacts are not the measured artifacts.
Candidate SDK inventory is
`84fd32bf1632eb8c858bff7321346fc0dfa0357da4720755139ee6957b5a5f2f`, against
unchanged baseline inventory
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
All 36 constructor and 36 replacement cases have three exact restored samples;
all 11,232 memory comparisons match, and full data/source identity checks pass.
Every one of the twelve 4,096-entry constructions improves 43.69–68.03%; complete
old-result cleanup plus replacement improves 40.90–68.03%.

The parent explicitly accepts the small-case tradeoff. Empty Set merges cost at
most 2,400 extra instructions (0.8475%). Maximum absolute singleton construction
increase is 6,204 instructions (stable, 1.3318%); maximum relative increase is
1.962526% (retained, 5,989 instructions). Replacement adds at most 6,314
instructions; its maximum relative increase is 1.5056%. These costs are kept
separate from the large-case wins. Later operations have 42 lower, 114 equal and
60 higher rows: at most 109 extra instructions in a single call, with maximum
relative increase 0.041456%. Sixteen separately scoped payload inserts together
add 1,728 instructions (0.007816%). No metering-sized 80k step occurs here. Equal
committed memory does not attribute the small residuals to compiler or runtime
regions; no precise cause is claimed. No small-case runtime policy was added.

## Acceptance work

Native controls compare topology, payload capacity and, where useful, allocation
addresses against ordinary sorted insertion in independent matched stores.
Cases include empty/compact/promotion/leaf/branch boundaries, odd wide-key leaf
capacity, heterogeneous canonical payloads, reference ledgers, reopen after every
bounded finish, later arbitrary mutations, clear and refill. Existing nested
conversion, replay, aliases, abort and strict-budget tests must continue to pass.

The IC lane owns identical-fixture baseline/candidate qualification in both
placements. It measures complete traversal/build/publication/cleanup as well as
later get, miss, scan, overwrite, gap and maximum insertion and removal,
including 31-to-32, 32-to-33 and full gap-fill boundaries in the migration
payload fixture. The public-authoring fixture additionally measures complete
replacement cleanup/reconstruction. Direct clear/refill is covered by native
exact-history controls and the parent's existing full-suite cases; it is not
claimed as a standalone endpoint in this IC authoring gate. Exact SDK, fixture,
Candid, Wasm and runner pins precede conclusions. The separate consuming probes
were rejected by their IC gate; no consuming engine is part of this candidate.
