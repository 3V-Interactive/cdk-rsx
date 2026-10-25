# Streamed Map conversion and actor first-item progress

The selected `stream128` candidate has no slower rows in the matched payload gate:
60 ordinary-operation rows, repeated three times exactly, with baseline-identical
memory counters. Its largest payload upgrade prefix falls7.52% retained and9.61%
stable. Supporting scalar measurements also show zero slower rows and a63.26%/
67.28% lower100k prefix, but their candidate fixture attribution was corrected:
the measured V2 is payload-enabled, not the archived semantic-only source named
in the original build record. Those scalar figures are not a strict same-fixture
SDK-only attribution. Final fresh integrated controls are separate and
parent/IC-owned. All genuine bulk-target experiments were rejected; no sorted
target builder remains in production.

Component baseline: `28a1d8dcd7bceddf49a771ad3f322eb59994a35c`, format10.
Component source: `788e7bab6f7e5c21552ec64c6074b75e7ddd00e6` (after source-only
commits `ae4c0b2` and `e506a8a`). Source inventory SHA256:
`0cf910effbe4b5424274f7db8d59e3d1eea50133633824d0a6ef34ad0ac4e90b`.
Before/after canonical-build inventories are identical.

The parent integrated this as main `00fd490`, whose separate 356-input SDK
inventory SHA256 is
`19e0ccf8c9ed4ce1bb236b285556dd48193242bfeccc384121a7c94483279c34`.
Its broad native/static, canonical/lifecycle, full8820-sample ordinary suite and
final128MiB IC qualification are owned by the parent/IC lane. The component
numbers below are not presented as measurements of that combined source.

## Implementation

`CollectionConversion` owns a bounded transient `Session` and source-entry
capability. Traversal produces a durable cursor and opaque located-entry
capability before decoding the value. Store charges the same checked static
`Cursor::MAX_SIZE + Old::MAX_SIZE + New::MAX_SIZE` work bound, then the adapter
reads it. Active nested work replays through its saved cursor without a transient
capability. `finish` flushes adapter-owned transient work before Store saves its
continuation or validates completion. Store knows no concrete collection types.
The previous adapter interface is removed rather than duplicated.

Map keeps one frozen forward cursor per bounded turn and reads the already
located payload. This removes repeated key seeking and a separate source `get`.
Frozen source order supplies each preserved key exactly once. The target calls
existing ordinary `Map::put` without a redundant membership lookup; completion
still checks source/target cardinality. It preserves the existing split,
payload-reserve, reference and allocation behavior. This is **source streaming
plus ordinary target insertion, not a bulk target build**. No ordinary Map check,
metadata field, descriptor change or format change was added.

Store saves completed scalar cursors once per bounded return instead of after
every entry. Existing nested operation/value records and active-child indices
preserve replay. Errors trap the execution; IC rollback supplies recovery, with
native snapshot simulation confined to tests. Sources stay intact until cutover,
including staged preactivation abort. Alias reuse, child pins, reference retains,
placement, post-cutover disposal and ownership remain on existing Store paths.

Actor installation groups up to128 items with a64KiB logical allowance. One
statically admitted first item may exceed that grouping allowance and consumes
the remaining bytes. An entered parent resumes without a second charge, so
nested work can receive the next turn's first-item allowance. Public
`WorkBudget::new` stays strict. Charges bound logical codec work; they are neither
measured heap allocation nor IC instruction/page limits. The valid custom Stack
item charges80,052 bytes and now progresses. There is no arbitrary admission cap,
journal, destructive consumption or new multi-message access policy.

## Actual IC component results

The existing Rust `pocket-ic=16.0.0` client drives canonical wasm64 artifacts.
The scalar fixture converts `Map<u64,u64>` to `Map<u64,u128>`, checks exact keys,
values, IDs and adoption, and measures each mutation from an independent restored
snapshot. Scalar populations are100/10k/100k in both placements. The payload
fixture converts `[u8;2048]` to `(u64,[u8;2048])`, checks every transformed byte,
and measures lookup, scan, overwrite, immediate gap/max insert, remove, prepared
31-to32 growth, complete16-gap fill and split boundaries at100/4096/49152 entries.
Its largest changed source payload is96MiB.

The counter boundary is post_upgrade entry through root binding after conversion
and cleanup; it excludes pre_upgrade, installation compilation/management and
the post-binding tail. Management cycles are recorded separately. Runner config
explicitly disables install-code rate limiting for repeated snapshot upgrades;
production instruction/page limits remain unchanged. Live allocation and backing
extents do not establish replica/node peak RAM or disk. Raw costs are retained.

Supporting scalar artifact comparison (source-attribution caveat below):

| Placement | Entries | Baseline prefix | Selected prefix | Change |
|---|---:|---:|---:|---:|
| Retained | 100 | 68,965,350 | 63,825,124 | -7.45% |
| Retained | 10,000 | 909,528,742 | 368,484,533 | -59.49% |
| Retained | 100,000 | 8,657,623,219 | 3,180,436,024 | -63.26% |
| Stable | 100 | 70,710,766 | 64,174,426 | -9.24% |
| Stable | 10,000 | 1,228,030,039 | 435,732,298 | -64.52% |
| Stable | 100,000 | 11,974,560,761 | 3,918,301,770 | -67.28% |

All42 scalar rows are equal or lower:36 lower and6 equal. Final live allocation
and both backing extents are exactly baseline. `comparison-stream128.{json,csv}`
contains every raw operation and management-cycle comparison.

Payload prefix and repeated ordinary-operation gate:

| Placement | Entries | Baseline prefix | Selected prefix | Change |
|---|---:|---:|---:|---:|
| Retained | 100 | 129,342,390 | 119,853,982 | -7.34% |
| Retained | 4,096 | 2,652,754,899 | 2,455,625,961 | -7.43% |
| Retained | 49,152 | 31,315,762,318 | 28,961,809,473 | -7.52% |
| Stable | 100 | 132,317,522 | 120,633,206 | -8.83% |
| Stable | 4,096 | 2,780,076,768 | 2,520,118,280 | -9.35% |
| Stable | 49,152 | 32,983,950,138 | 29,814,881,603 | -9.61% |

All60 payload rows are equal or lower:12 lower and48 equal. All three restored
instruction/memory samples match exactly in both baseline and candidate. Every
post-operation Store memory counter is baseline-identical, including the known
growth/fill boundary. `comparison-payload-stream128-repeat3.{json,csv}` and
`payload-stream128-payload-repeat3-results.json` retain the evidence.

Artifact attribution correction: the scalar comparison's candidate V2 hashes
exactly equal the independently secured payload-enabled pair, and its published
DID includes payload endpoints absent from the declared43-line semantic source.
The raw `stream128-build.json` remains unchanged; `artifact-attribution.json`
corrects it to the physically archived `fixture-payload/` source. Scalar checks
ran against the pinned binaries, but baseline semantic-only/candidate
payload-enabled fixtures are not identical. The matched repeated payload gate is
unaffected. The research snapshot caller preserves mtimes while merging files;
the IC lane forces fresh app compilation and checks endpoint inventory for final
integrated controls. No production-builder defect is asserted.

The scalar baseline/candidate use the same frozen runner binary SHA256
`8fb90fa1dd5bb63a77c7c3e536feb7a8e755f1d1fd874656c8b865dad5c5129a`;
the repeated payload gate uses
`b45098c564d45791b2abcae635f3f80bb31e5e6965d7ec483089eba96eb33c6c`
on both sides. V1 reuse lineage and artifact hashes are recorded in `stream128-build.json` and
`payload-stream128-build.json`, with the source correction sidecar above. The complete frozen
fixture sources, baseline artifacts and server receipts reside in the adjacent
IC lane; own secured V2/build metadata is under `evidence/stream128-payload/`.

## Correctness and static work admission

`stream128-replay-tests.log` passes31 focused tests: dynamic10, module-reference6,
new-collections2 and typed13. They cover nested reopens, aliases, replay drift,
exact keys, abort, placement, reference pins and disposal. The final fallback
changes only collection access/target insertion and adapter documentation;
Store's actor/budget/continuation implementation is unchanged from the earlier
passing controls.

`actor-large-tests.log` passes the two native actor/staged controls. A64KiB staged
budget still traps with no committed progress;128KiB charges exactly80,052 bytes
even for a short actual value, then completes. `topology128-actor-tests.log` adds
the independent nested adapter test. Actual IC Stack controls passed all four
cases: three distinct strings of actual length1 or40,000, retained/stable, every
converted value checked. Baseline rejects all four with `BudgetExceeded` and
complete V1 restoration. These Store/Stack component receipts are
`stack-{baseline,topology128}-stack-results.json`; the final integrated rerun is
owned by the IC lane.

`codec-contracts.log` records a passing complete compile-time adapter/cursor
contract checker, and `doctests.log` records all10 passing documentation tests.
Commands use the pinned `ver1/tools/env.sh`, explicit native target
`x86_64-unknown-linux-gnu`, cleared Rust flags, jobs6, incremental0 and dev/test
debug0. The warm shared `target/codec-contracts` cache was reused for focused
qualification. Parent owns final broad integrated checks.

Earlier failed commands are preserved rather than counted: a broad run hit
rustdoc E0463 (complete stdout was not archived); a queued broad rerun was
cancelled before compile (`native-tests.log`); the first builder test passed a
function item where a higher-ranked closure was needed (`sorted-build-first.log`);
one actor command used the wrong package name (`topology128-actor-first.log`). A
fixed-slot-only reservation draft failed the new tuple assertion before any
artifact build (`reserved128-build-first.log`, `reserved128-payload-debug.log`).
Subsequent passing receipts are separate. The six builder tests and31 replay
checks for reserved128 passed, but belong to a rejected policy, not current
production qualification.

## Rejected bulk experiments

Every policy used genuine bounded sorted construction with a cached target leaf
and right branch spine. The tests exercised empty/threshold/tail/branch occupancy,
fixed and variable keys/values, references, reopens, arbitrary mutations and root
collapse. Those correctness results did not waive the measured operation gate.

| Policy | Result and rejection |
|---|---|
| dense8 | Migration prefix100k improved51–63%, but13/42 ordinary rows rose; stable10k interior insert+246.2%. |
| headroom8 | Native boundaries passed and the dense split spike disappeared;15/42 rows rose, including retained10k get/overwrite/gap+160k/240k instructions. |
| topology8 / topology128 compact payload | Exact ordinary sorted-put leaf/branch partitions passed scalar gates (topology128100k improved85.5–89.8%). Added payload gate rejected all six31-to32 growth probes by49.4–96.8%, and complete fills regressed. |
| reserved128 | Proportional actual-byte reserve fixed growth/fill and passed source-safety review; repeated gate still had4/60 rows3.09–8.01% slower. Rejected. |

For the compact predecessor, the full128MiB semantic/failure oracle and a fresh
stable control passed, including all changed/adopted bytes, after-conversion
trap rollback and query/queued-update behavior. Those are predecessor semantic
receipts, not evidence accepting its slower operations. Final integrated128MiB
qualification uses the selected ordinary-target path separately.

The [payload-capacity trace](large-payload-capacity.md) explains the exact
allocation mechanism. The tuple canonical value is2064 bytes (two length
prefixes), while its object representation is2056 and `FIXED_SIZE` isNone. The
compact builder's3070 completed16-entry left leaves each used a64KiB smaller buddy
block: live delta201,195,520 bytes exactly. That shifted a real allocation to
31-to32 growth. The reserve revision instead used actual encoded payload plus
reference-ledger bytes, scaled by leaf_cap/left_count with ceiling rounding for
odd fanout. Heterogeneous values were given headroom, not promised universal
historical-capacity equality. Neither policy is retained in production.

All exact deleted builders are physically archived under `variants/`, with
common compiled adapter/actor glue and byte checks against full SDK inventories.
They travel with the evidence rather than relying on an unmerged branch ref.
`selection.json` identifies selected/rejected sources, artifact hashes, scope and
comparisons. A future bulk specialization may be researched for already-reserved
profiles, but no dead implementation or runtime/app policy knob remains now.

## Consuming reuse research

The separate [consuming design review](consuming-design.md) finds that legal
root/ancestor replay can reread its own source; pure entry conversion alone does
not permit destroying it. Generic aliases, surviving adopted edges, physical
allocation-group handoff and private-pool ownership require explicit proofs.
The narrow future probe is one atomic installation, a flat reference-free
sole-inbound Map, FnOnce root completion, restricted pure entry access and
whole-leaf/group reuse. No public consuming API was added. Store backing reuse
would not reset cumulative IC accessed-page limits or establish replica/node
peak-storage savings. The actual baseline128MiB copy-overlap pressure motivates
future measurement, not relaxing replay/abort semantics in this change.
