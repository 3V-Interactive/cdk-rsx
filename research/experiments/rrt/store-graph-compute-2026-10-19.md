# Store graph computation candidate

Base `71a40490`; production Store/Collections implementation equals `296f6309`.
This candidate changes computation and temporary allocation, without changing
Store format, collection ABI, physical execution boundaries or application work.
It is separate from the runtime allocator and generated native-writer experiments.

The ordinary Heavy16 trace reports 384,946,133,265 instructions in 771
`reactor_turn` executions, of which 35,708,720,000 (9.276%) are heap-page fees.
The remaining 349,237,413,265 includes ordinary Wasm, IC API and possible stable
fees; the heap tracer does not classify it as CPU or attribute it by Rust owner.
The same-server feature-off control is the measurement reference below; these
initial trace totals explain the target, not a prediction of this candidate.

Historical evidence identifies repeated work worth deleting. The post-Wire
8-canister diagnostic (`post-wire-heavy8-profile-2026-10-19.md`, source `669d1e77`)
counted 927,914 workflow commands with 207.759B inclusive instructions and 178,800
completion operations with 65.830B body instructions. Peer Batch+ACK codecs were
8.913B/1.62% of that diagnostic's whole cost, excluding other codecs. The older
selected coarse short diagnostic (`selected-coarse-profile-2026-10-19.md`)
attributed 20.330B/21.53% exclusively to native Map reads+writes,
12.685B/13.43% to retain+release, and 6.305B/6.68% to metadata reads. The latter
profiler added 14.88% whole-call overhead. These are measured historical clues,
not a current Heavy16 decomposition or additive percentages with inclusive rows.

## Removed work

- `storage/graph.rs` uses Write's existing coherent decoded descriptor authority,
  replacing raw Store re-decoding for source, target, ancestors and reverse links.
- Traversal admits each current graph allocation once. A fixed parent,
  grandparent and leaf replace heap-allocated paths. Existing multiplicity
  updates and removals require no path allocation. A new target alone rereads
  the already admitted branch payloads to locate its split bit before mutation.
- Admitted leaf/parent publication does not repeat allocator/descriptor admission.
  Only scalar identities and decoded facts survive allocation/growth; no raw loan
  crosses growth, callbacks, application lowering or an IC execution boundary.
- Source/target publications write their changed counts, roots and revisions
  instead of encoding and writing 240-byte descriptors repeatedly. Each helper
  resolves the descriptor address once and patches a surviving exact cache entry;
  a collision is left absent, rather than repopulated solely for bookkeeping.
- Reclamation consumes its already decoded edge instead of rereading it. The
  superseded Store `read_edge` admission helper is deleted.

The source descriptor is refreshed after allocations/frees change its backing
head/revision. Target snapshots cannot be mutated by those source-only operations.
Identity, owner, lifecycle, storage, incarnation, live-start and graph count checks
remain at their actual boundary. Ranked edges still use strict compiled descent;
unranked edges retain exact cycle/reverse-neighborhood checks. No FORMAT adapter,
second allocator or application API is added.

Unchanged native references already skip ReferenceChanges through the generated
`same_references` proof. Physical value moves already avoid edge mutation. Their
ledger work cannot be removed a second time. Removing outgoing metadata for real
changes requires a compiled collection-specific bounded cleanup plan replacing
type-opaque Store reclamation; that broader representation is not this candidate.

## Qualification

`cargo test --locked --offline -p cdk-rsx-store -p cdk-rsx-collections` passes:
917 tests across 127 targets, including doctests. The new 192-target regression
interleaves retained/stable children, descriptor-cache collisions, duplicate
counts, branch/root removal, private backing, reopen and budget-one cleanup in
both ranked and unrestricted graphs. Existing independent 1,500-operation counted
reachability probes, stale handles, foreign owners, reverse corruption, rank
rejection, rollback, collection mutation and loan compile failures also pass.
Logs: `rrt/tmp/perf-round9/store-graph-native-final.log`; full locked/offline
metadata resolves for both RRT and ver1 workspaces. IC reviewer found no source
blocker in the final constant-space path.

The ordinary artifact `f2dd358c…` passed matched Heavy16 and all work/state
checks on immutable PocketIC `1fc9e6f5…`: 528.370B→518.644B instructions
(−1.841%), heap fees131.531B→130.056B (−1.122%), residual396.839B→388.588B
(−2.079%). reactor_turn fell384.946B→376.576B (−2.174%). Primary+maintenance
rounds84+2→87+0 and p95 latency43.8→45.0s worsen, so the graph change alone
is held. SDK retained/stable screens pass at+0.001326%/+0.000493% instructions.
The complete comparison and hashed trace receipts are in the main checkout's
`research/experiments/2026-10-19-page-locality/store-graph-direct-comparison.json`.
Residual includes API/page interactions and changed batching; it is not pure CPU.

## Grouped follow-up for the combined gate

Delete general kind discovery/index/list writes and16 persisted descriptor bytes.
The owner record's direct root anchor plus vacant/raw/rooted mode replace catalog
search and preserve root-before-resources admission and disposal. Module/Migration
still check the exact saved catalog and compiled contracts. No public discovery
replacement API is added. Raw root-alias tests move inside Module to use its
private catalog rather than exposing identities solely for fixtures.

Delete copied root/object payloads and direct-writer refresh/repopulation. Native
roots lend their checked backing slice in the same region borrow; object fields
use bounded backend bytes with scratch only for copying backends. The remaining
32-entry metadata cache stores only descriptors/headers, making its additional
16-KiB byte budget obsolete. New FORMAT13 rejects11/12 before allocator reads;
there is no compatibility reader. These grouped edits are untested in isolation
by request: the root lane runs one combined Store/Collections/Takt/Reactor,
actual lifecycle and Heavy16 gate after all batch changes land.
