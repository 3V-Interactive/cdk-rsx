# Independent review: operations on a populated 100k Map

16 October 2026. Read-only implementation and benchmark audit. This review owns
only this document; it does not run concurrent builds or alter prior evidence.

## Status

**Diagnostic cohort: Entries timings do not measure matched payload consumption.**
Motoko can return existing tuple references without loading both scalar fields;
RSX decodes those fields during cursor advancement. Validating the returned pairs
after the call establishes output correctness but does not establish equal timed
work. The original Entries comparison therefore cannot support a consumed-entry
speed ratio. This limitation was found after the first source equivalence audit.
The corrected cohort adds an observable payload checksum inside both intervals;
its independent review is [here](../2026-10-16-map-100k-consumed/review.md).

| Evidence | Status |
|---|---|
| RSX search endpoint and bound cursor APIs | Source review passed; original Map algorithm is unchanged. |
| Motoko comparator | Output semantics and exact binary provenance passed; Entries timing fairness failed as explained above. |
| Runner protocol | Frozen build, snapshot isolation, output checks and complete execution passed. |
| Final raw observations | 552 calls, 184 groups, three trials each and 15 fresh installations independently verified. |
| Final report comparisons | Use the corrected cohort for the final report; retain this cohort as diagnostic evidence. |

The raw result hash is
`bec8dea711d0a4e438bf772c7a65787b2897275f2d8717eb44465267150abcb6`.
Point, Keys and predicate results remain valid for their recorded semantics;
this does not repair the Entries timing asymmetry.

## Dataset and operation meaning

The fixture contains 100,000 committed entries before any measured operation.
It preserves the prior deterministic shuffled insertion order but doubles each
key's offset within its unsigned half. Stored keys therefore have even offsets,
leaving odd gaps for absent-key insertion and misses. Both halves are populated.
Values are `ordinal(transformed_key)`, not the original shuffle index. This is a
new workload, so old benchmark absolute counts must not be substituted for it.

Every exact-key lookup and insertion is one operation in one message. Eight
deterministic sorted-key positions are sampled for hits and eight for insertion;
four absent keys are sampled for exact misses. Insertions include interior gaps
and the upper frontier of each unsigned half. Each starts from the same
100,000-entry snapshot and ends at 100,001 entries. These are not bulk population
costs, replacements, or successive additions to a growing map.

The runner fully verifies the 100,000 starting pairs once per installation. After
each insertion it verifies the new pair, final length and eight distinct original
neighbor/sample keys. It does not rescan every unchanged pair after every insert.
The snapshot is restored before every measured call, with no intervening warmup
query; returned results and state are checked afterward.

Per-key trial medians/minima/maxima describe repeated measurement of the same
operation. The separate point distributions aggregate those per-key medians
across probe positions. Their minimum and maximum are key-position variation,
not noise or a 32-operation batch; an across-eight-position median does not claim
to represent every application key distribution.

## Search and iterator semantics

Entries and Keys use an inclusive lower bound, then consume up to 32 or 128
items. Both implementations time cursor construction, the first advance,
subsequent advances and output collection, but the original Motoko Entries
collection does not force scalar payload consumption. This includes Motoko's lazy first
seek and RSX's eager first-leaf load. A terminal end probe is included when the
requested bound cannot be filled; no extra terminal probe is required when the
limit is reached. Near-end cases return 17 rows for either limit; past-end cases
return zero. Other selected bounds return the requested count.

Returned entry pairs and keys are checked in full against the same sorted
reference. Per-returned-item costs must use the actual result count; empty results
have no per-item denominator. Total measured body deltas remain the primary measure for
seek startup and single insertion.

Find means ascending predicate search from the beginning, using actual key
equality for first, middle, last and absent targets. The measured miss target is
`Some(1)`, which is absent from this dataset. The middle case examines 50,001
entries; last and miss examine all 100,000. This is a predicate traversal, not an
indexed lookup and not a checksum-consuming full-value scan. The always-false
`None` case remains only a native correctness fixture.

The comparison preserves each library's actual implementation. Motoko uses its
native recursive `Map.find` and `entriesFrom`; its key stream projects keys from
stored tuples because there is no `keysFrom` API. RSX uses its existing B+tree
cursor and `next_key`, with revision checks on each advance. Output construction
also differs (Motoko staging-array conversion versus Rust Vec). These differences
are explicitly part of the measured stacks, not hidden algorithm equivalence.

## Counter and memory boundaries

All measured endpoints execute as updates. RSX reads use the immutable scoped
root capability. Body counters include root/Store scope acquisition and
finalization; inner counters include the actual service operation and result
collection. Request bounds checks, Candid decoding and reply encoding are outside
the intervals. Lookup comparison against its expected scalar is inside timing;
assertions over returned flags and runner correctness checks are outside.

Neither counter measures whole-message billing. Snapshot restoration and lack of
explicit warmup do not prove physical disk coldness, because runtime work can
touch regions before the first source-level counter.

Management-canister Wasm/stable capacities differ from allocated block bytes,
live heap, peak transient allocations and physical resident pages. Per-insertion
memory deltas compare against the restored populated state. Missing allocator
counters remain unavailable rather than zero. Archived upstream stable-structures
controls expose point operations only; skipping their search rows describes that
comparator ABI, not the library's general range capabilities. Their wasm32 target
must remain explicit alongside the wasm64 RSX and Motoko artifacts.

All sampled RSX insertions have zero net change in allocated block bytes, block
count and capacities. Those counters do not measure cumulative allocation calls.
The sampled inserts do not establish split-inducing or memory-growth worst cases.

## Provenance gates

The final script fingerprints sources before and after building and after
execution, archives compiler/toolchain/source inputs, and records exact Wasm,
runner and PocketIC hashes. All three source manifests are identical. The source
archive contains exactly the 249 recorded files, and all 76 archived input hashes
match. All five installed Wasms, the runner and PocketIC 16 executable are pinned.
The initial build was rejected by the source fingerprint before any measurement;
the subsequent frozen build supplied the complete cohort.

Motoko's exact compiler, RTS and mutable-map plugin hashes are recorded. The
plugin build metadata reports a dirty source tree; exact binary provenance is
available, but it should not be described as a pristine release build. Final
source archives, installed module hashes, all trial groups, outputs, memory
records, 184 case summaries and 15 point distributions were independently checked.
All three repeated observations have identical body and inner instruction counts
for every case. The runner hash is
`91983cf498fd07fdea41510b2e065c067732883ec9c70cce485a238d66a9603f`.

The upstream Wasms are byte-identical reused controls, pinned to their original
build report and source evidence. The new broad source archive includes added
protocol code and must not be described as the exact original upstream build
snapshot; see `upstream-original-provenance.json` for that provenance.
