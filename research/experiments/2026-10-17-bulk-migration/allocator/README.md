# Allocation-group reuse and trim experiment

Status: allocator component accepted after native and actual IC qualification.
Across the primary, ordinary-caller and zero-budget gates, 84 matched scopes
contain 78 lower instruction counts and six higher counts of exactly 30
instructions for zero-budget no-ops; all results/state/memory measures match.
Root explicitly accepted that constant residual without another runtime guard.
The consuming driver and collection builders are separate experiments. No
complete-conversion peak-memory claim is made by this allocator component gate.

Baseline: `1eadee26811bbee62521ae24abee52154adda695`.
Frozen source candidate: `2de2dea16735e58bab11b83f5da28dfdb8bbb27f`.
The production file `storage/placement.rs` has SHA-256
`81a361af6a13c1f263cf8ffdfb28cc97ed0c3fba69ab8fc05fe4777ea033f3fd`.
This digest is not a Git revision. Source has remained frozen since the candidate
was sent to the IC peer. Root owns the final design-document reconciliation.

## Research and existing capability

Store already implements binary buddy allocation with resource-owned groups.
The author describes Knowlton's original allocator as binary splitting and
recombination. This is the appropriate model for address-space reuse here:
return a fragment to the shared domain, then split/coalesce for the target.
[Knowlton, selected technical papers](https://www.kenknowlton.com/pages/29papers.htm)

Hanson's lifetime-based allocator groups objects in arenas and frees whole lists
when their common lifetime ends. A partially consumed Map has live allocations
left in each group, so freeing its entire group would violate that condition.
Returning completed free fragments preserves the live suffix without inventing
another lifetime metadata structure. The university's indexed report abstract
was available; direct PDF/page fetch returned HTTP 403.
[Hanson, TR-191-88](https://www.cs.princeton.edu/research/techreps/719)

Brodal, Demaine and Munro distinguish buddy-list search, splitting and coalescing
costs and discuss the fragmentation consequences of retaining small free blocks.
Their constant-time schemes add machinery or trade fragmentation; neither is
needed to remove repeated searches through a fixed set of already empty group
classes. This candidate adds no bitmap or persistent metadata.
[Fast Allocation and Deallocation with an Improved Buddy System](https://cs.au.dk/~gerth/papers/actainformatica05.pdf)

The existing public interface is sufficient:

```rust,ignore
// The collection has finished reading and detached these structural links.
store.free(source, old_payload)?;
store.free(source, old_index)?;
store.trim_group(source, payload_group, fragment_budget)?;
store.trim_group(source, index_group, fragment_budget)?;
// Ordinary target allocations may now reuse compatible shared extents.
```

`StoreWrite::free` already sends coalesced extents of at least 64 KiB directly to
the shared allocator. Smaller fragments remain group-local while other members
are live. Existing `trim_group` transfers at most its explicit fragment budget;
it leaves the group identity and every live allocation intact. It does not know
Map, traverse a tree or rebalance per entry. Hash private slots/pool slabs have
their separate allocation/release protocol and are not passed to this API.

There is no new Store capability, format, field, journal or legacy path. All
ordinary allocation/free call sites remain unchanged. The existing automatic
last-member/retirement trim calls also use the revised helper.

## Candidate and safety argument

Baseline trim restarts a descending search through all 13 orders for each
fragment. Group refills create only siblings below `GROUP_RETURN_ORDER`, and
group release immediately returns any coalesced result at or above that order.
Thus group-local free fragments are always below 64 KiB, in both placements.

The candidate drains orders 7 through 0 once, largest first. Trimming only removes
group fragments; shared coalescing cannot add a fragment back into the same group.
An emptied class therefore stays empty within this call. Release order and all
writes are unchanged. Zero budget still validates the resource/group and returns
zero without inspecting a head. No runtime check was added to ordinary access.

The existing checked descriptor, group ownership, block incarnation, placement,
control flags and group header establish allocator authority. `free_member`
unlinks the exact live allocation, publishes its resource revision, invalidates
its block/object admission and clears independent live-start authority before
reuse. Reallocation mints a new incarnation under the target resource and zeroes
the requested payload. Disjoint live admissions survive; no trim cache shortcut
or authority transfer was introduced.

Live/block byte counters decrease once in `free`. Group live/allocated counters
decrease there too; reserved counters decrease when free extents return to shared
space. Trimming does not free another live block or decrement allocated counters
again. A control remains pinned while live members or reserved fragments exist.

The collection adapter remains responsible for saving its next structural link
and any required value/ref bytes before detaching/freeing a node, and for having
consuming authority over the source. These tests do not authorize consuming an
aliased collection or prove a partially destroyed Map is an ordinary readable Map.

## Native evidence

The same counting fixture ran baseline trim and candidate trim for nine cases,
two placements, three fresh trials: 18 cohorts / 54 matched scopes per variant.
Only each complete `trim_group` write scope was inside the counters. Formatting,
resource construction, frees creating the fixture, diagnostics, stats and later
correctness reads were excluded. Every repetition was exact.

| Case | Fragments trimmed | Backing reads, baseline → candidate |
| --- | ---: | ---: |
| Empty | 0 | 18 → 13 |
| One minimum fragment | 1 | 27 → 22 |
| All minimum fragments | 16 | 370 → 173 |
| One index fragment | 1 | 23 → 18 |
| Eight index fragments | 8 | 149 → 88 |
| All index fragments | 16 | 306 → 173 |
| All payload fragments | 16 | 258 → 173 |
| Mixed classes | 83 | 1,528 → 843 retained; 1,538 → 853 stable |
| Every retained class | 129 | 2,403 → 1,303 |

Except the explicit mixed row, the totals across backing memories are equal
between placements. All backing writes/write bytes, lends/lent bytes, growth
calls/bytes, trim counts and reservation deltas are baseline-exact. No read count
or read-byte count increases. These are native backing calls/bytes, not IC meter
instructions, latency, faults or tracking-region charges.

The semantic handoff fixture uses separate source and target resources, two
groups each, 4,032-byte index and 32,704-byte payload allocations, plus live
64-byte source sentinels. It proves exact destination address reuse, distinct
incarnations, zeroed replacement payloads, rejection of warmed stale admissions,
unchanged live sentinels/root and correct reopened data in both placements.
Allocated block/byte totals, group counts/reservations and physical capacity are
unchanged after the handoff. Wrong-resource trim rejects with `WrongOwner`.

Early/middle/late traps after successive handoffs restore both full backing images
and all stats through the test-only snapshot host, including writes to the other
placement before trapping. A unit test covers all eight group-local classes,
largest-first behavior and budgets 0, 1, 2, 8, 1, 16 and `usize::MAX`, reopening
after each bounded trim and checking every live sentinel. Existing ownership,
stale-control, corruption, retirement and cache tests also pass.

Candidate validation: 34 storage unit tests plus 63 integration tests (group 7,
placement 13, read admission 1, reclamation 8, shared access 7, invariants 27).
Baseline's identical integration probe passes all seven group tests.
The baseline Cargo test completed successfully; its original login-shell wrapper
subsequently returned 127 from an unrelated `set -u` `/etc/bash_logout` teardown.
The restored candidate and final validation commands completed with exit 0.

## Limits and follow-up gate

Reusing space requires the same placement and buddy-compatible target sizes;
returning fragmented capacity cannot guarantee that an arbitrary larger target
request fits. Aggressive trimming also gives up source-local reuse, appropriate
for consumed prefixes but not a reason to trim normal growing maps eagerly.
Already grown IC backing does not shrink, and freeing/reuse does not reset a
message's memory-access budget. Complete conversion/cleanup and instrumented
peaks belong to the driver/IC gate. Actual metered release/trim/reuse scopes and
ordinary-path controls remain separate from the primary IC gate below.

## Primary actual IC gate and independent audit

The IC peer built the same six-endpoint fixture against the exact baseline and
frozen candidate, with a fresh artifact in each placement. On PocketIC 16,
54 matched trim scopes and 12 complete fixture-handoff scopes all use fewer
metered instructions. Trim gains range from 0.12776% to 20.13561%; fixture handoff
gains range from 0.07254% to 0.86126%. Each placement/case has three fresh exact
repetitions. Returned results, source/final observations and all 13 recorded
before/after resource/memory counters are baseline-exact.

The trim counter boundary surrounds the complete Store write scope after fixture
snapshot loading. The handoff counter surrounds `root.update`, including its
correctness checks and write to an opposite-placement cell. Neither measures a
complete collection conversion or installation. These actual IC results, rather
than the larger native backing-call reductions, support the cost finding.

Per artifact, 18 first/middle/last release traps preserve callable source state,
13 stats, module hash and both physical capacities. All 66 WrongOwner traps
preserve callable state and the same stats/capacities. No raw whole-backing byte
hash is claimed for this IC probe; whole-image equality is a native host test.
The exact-address case checks both index/payload reuse, fresh incarnations,
zeroed target bytes, live source sentinels and the source metadata root.

The independent audit checks all 66 raw keys are unique and exactly cover
2 placements × 3 trials × 11 cases; checks all repetitions; recomputes every
instruction delta and state/stat comparison; verifies all four actual Wasm hashes
and both source-inventory hashes; and confirms runner/server, compiler flags,
Wasm tool and published interfaces match between controls. The 356 shared inputs
differ only in the two allocator source/test files. Fixture Rust source matches;
the fixture Cargo path differs to select the corresponding SDK.

The IC candidate build's Git HEAD is research-only descendant `5a43d18`, whose
SDK bytes are unchanged from source commit `2de2dea`. Its shared-input inventory
is `51241a0db5d58e43f9e7e6685b9dffe530ab376c99e07c872322784664213696`;
baseline is `19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
Primary audit details and exact peer input hashes are preserved in
[ic-primary-independent-review.json](evidence/ic-primary-independent-review.json).
The IC lane owns the raw comparison/results, build reports and artifacts.

Root integrated the candidate as `57075f6` with the comment clarified to
“Group-local free fragments”, avoiding confusion with `Storage::Retained`.
The measured candidate SDK remained untouched.
The exact original candidate is independently reconstructible from baseline
`1eadee2` using [allocator-source.patch](evidence/allocator-source.patch).
A temporary-index application matches the candidate's entire `ver1` tree;
[allocator-source-reconstruction.json](evidence/allocator-source-reconstruction.json)
records that proof. This preserves the measured comment/test bytes even after
experiment worktree cleanup.

## Ordinary callers and zero budget: final audit

A separate matched four-artifact gate covers automatic trim through the last
group member's free and through retirement plus complete reclamation. Its
12 scopes are two placements × two cases × three fresh trials. All use fewer
instructions, with identical returned values, source/final observations and all
13 before/after stats. Each repetition is exact:

| Caller | Retained | Stable |
| --- | ---: | ---: |
| Free last member | 415,817 → 414,845 | 91,699 → 91,142 |
| Retire and reclaim | 523,546 → 520,885 | 194,613 → 193,197 |

The first two frees preparing the last-member case are outside its counter;
the measured final free includes its full root write scope. The retirement case
includes detachment/finalization and complete cleanup. This is an ordinary
caller control, not a complete migration measurement.

The requested zero-budget diagnostic uses the **same frozen primary Wasms**:
fresh empty case setup, then a complete trim write scope with budget zero.
Three fresh trials per placement repeat exactly: retained 5,320 → 5,350 and
stable 84,996 → 85,026. All results/state/13 stats remain identical. This six-row
increase of 30 instructions is preserved as a real no-op cost, attributable to
the candidate's loop setup; root accepted it as negligible and requested no
extra zero-budget runtime branch. Do not describe the complete gate as all lower.

The independent follow-up audit recounts all 18 raw rows, checks exact state,
13 stats and repetitions, recomputes the published deltas, verifies all actual
artifact hashes and the ordinary-control SDK inventories, and matches the
client/server/runner/configuration controls. Its input hashes and findings are
in [ic-followup-independent-review.json](evidence/ic-followup-independent-review.json).
Raw follow-ups are owned by the IC lane:
[ordinary caller comparison](../ic/comparison-allocator-controls.json) and
[zero-budget comparison](../ic/comparison-allocator-zero.json).
The primary 66 plus these 18 yield **84 scopes: 78 lower, six higher, zero equal**.
The strict audit script also checks actual Wasm bytes; rebuild the pinned
artifacts into the IC lane's `artifacts/<mode>/` folders before rerunning it
after ignored build output has been removed. Published hashes remain preserved.

## Related independent reviews

[Map writer review](map-writer-review.md) covers the original history-preserving
writer and the later existing public copy/Set-algebra integration. The latter's
final actual IC gate remains separate from its native/source review.
[Consuming driver review](consuming-driver-review.md) covers physical safety of
the original explicit flat-root probe, not its performance acceptance.
[Persistent-range diagnosis](persistent-range-review.md) preserves the exact
original frozen SDK and native address traces supporting the rejected consuming
candidate's placement diagnosis. Both P0 and the later hold-Index P1 remain
rejected; no P2 implementation is proposed by this allocator report.
[Hash source review](hash-final-source-review.md) preserves the subsequently
rejected `0a702c8` grouping candidate and independently checks its simpler
`1c4f90a` fallback: sequential public arrays, frozen located source reads and
ordinary target insertion have no blocking source finding. Its actual IC gate
remains separate. [Documentation review](documentation-review.md) records the research
link snapshot and final reconciliation points owned by root.

[Final combined review](final-qualification-review.md) verifies selected SDK
`08c42ef5…`: all five phases, thirty actual correctness Wasms, fourteen unchanged
interfaces, the scoped eleven-family old comparison and disjoint complete
current API evidence. It preserves every positive aggregate/message-step result
and keeps the isolated Hash gate and complete installation-cycle limits separate.
All added final audits are read-only Python scripts; no SDK build or edit was
performed for that review.

## Reproduction and preserved files

Use the pinned `ver1/tools/env.sh`, an isolated native target, and:

```sh
source ver1/tools/env.sh
export CARGO_TARGET_DIR=/absolute/path/to/allocator-native-target
export CARGO_BUILD_JOBS=6 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-store --lib storage:: -- --nocapture
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-store --test group_allocation --test placement --test storage_access --test storage_invariants --test read_admission --test reclamation -- --nocapture
python3 research/experiments/2026-10-17-bulk-migration/allocator/analyze.py
```

Compiler: `rustc 1.101.0-nightly (7df81381d 2026-10-14)`, LLVM 23.1.3,
native target `x86_64-unknown-linux-gnu`; Cargo nightly `3960fa69b`.
Baseline probing substitutes only the `trim_allocation_group` method/comment span
from `1eadee2` into the candidate source; all probe tests are identical. The exact
probe source reconstruction and hashes are in
[source-inputs.json](evidence/source-inputs.json).

Preserved receipts:
[baseline group tests](evidence/baseline-group-tests.log),
[candidate storage unit tests](evidence/candidate-storage-unit.log),
[candidate focused tests](evidence/candidate-focused-tests.log), and
[strict native comparison](evidence/native-comparison.json), reproduced by
[analyze.py](analyze.py). The earlier candidate-only group and placement logs are
duplicates of these final receipts and are deliberately omitted, as are native
target/dependency caches and worktree setup files.
