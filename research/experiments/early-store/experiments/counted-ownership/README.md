# Counted ownership publication prototype

This isolated SDK prototype starts at exact main `dadc33aa`, without descriptor
cache, newer terminal layouts, Candid or compiler changes. It replaces repeated
per-occurrence Store graph publications with one checked nonzero-count operation.
It is not selected, IC-lifecycle/RRT-qualified or a throughput claim.

The subsequent [canonical short IC pair](ic-short/README.md) rejects this runtime
for now: complete returning-entry instructions rise 0.1887%, drain rounds 18→19
and maximum completion latency 9.0→10.2 seconds, with exact work/settings and zero
tails. The measured composite also contains separately qualified const-SHA build
changes; this is not isolated function attribution. No full/lifecycle gate follows.

`StoreWrite::retain_count/release_count` take `NonZeroU64`. One-occurrence helpers
use the same implementation with count one. Native ReferenceChanges and encoded
Object deltas use counted calls; MigrationWrite and BirthWrite forward them with
unchanged constructor-source authority. Logical counts are visible immediately,
positive changes precede negative changes, and explicit operation revisions
advance by amount. Reclamation still removes an entire counted edge with its
existing one-unit revision effect. No lifetime boundary or reclaim budget changes.

An existing pair changes only leaf count, source revision, target inbound count
and target revision. These are coherently published as fixed fields; both
Store control copies and scope descriptor/object admissions follow the existing
full-save invalidation rules. The full pair/allocation/reverse-neighborhood
checks remain. No allocator or user callback intervenes between admitted facts
and these narrow writes. New-edge and last-edge structural paths still allocate,
refresh descriptors after allocation, maintain reverse links for unrestricted
graphs, and free the same nodes. Per-source edge evidence and rank/cycle guards
remain. No per-owner total substitutes for source ownership.

The focused tests compare counted publication with repeated one-occurrence
operations across counts 1/2/7/32, ranked/unrestricted resources and retained/stable
arenas. An independent pair-count model checks immediate inbound values; resource
metadata, revisions and allocator statistics agree after every operation. Before
any unlink, complete images also agree. After freeing a leaf, its unreachable
payload retains its former count: repeated releases leave one, counted removal
leaves the old multiplicity. Free bytes have no historical-value or zeroing
contract, so no extra writes are added to erase that difference. Tests also cover
last detach/reattach, finalization, exact budget-one cleanup, late simulated host
abort, over-release, overflow, wrong Store/owner, rank/cycles and stale serial
reuse. Constructor tests verify multiplicities and reject both counted operations
from an adopted source.

The first Store/Collections gate passes 888 tests across 125 result groups.
The final constructor case and stale-reuse focused rerun pass separately. Native
snapshot restoration is a test-host simulation, not a substitute for actual IC
rollback/KEEP qualification. A first test preflight used an unsupported array of
Option<Object>; it was replaced by the ordinary supported tuple before passing.
An earlier full-image assertion was corrected to distinguish unreachable free
payloads from live state; both failed development receipts are retained.

The matched raw-Store host probe includes one module root, population in an
earlier committed scope, per-update eight-unit maintenance, final detachment and
complete budget-one drain. Cases keep pair counts alive with two common anchors
or repeatedly create/remove the last pair; multiplicities include one. Whole
logical sequences and per-phase times/backend requested traffic are reported.
The unchanged-reference case preserves the compiled same-reference fast path.
Backend byte counts exclude direct native arena traffic and are not IC memory
tracking charges.

The frozen runtime is `a88936bb`; the exact control is `dadc33aa`. Five alternating
pairs per case (90 fresh processes, 8,192 updates each) passed the same outputs,
immediate inbound counts, final live-resource counts and complete cleanup. The
following ratios divide candidate native time by control time; complete sequences
include population, all updates and cleanup. These are host mechanism results,
not IC instructions, simulated throughput or application frequency estimates.

| Pair state | Multiplicity | Update median paired ratio | Complete sequence ratio |
| --- | ---: | ---: | ---: |
| New / last edge | 1 | 0.9854 | 0.9852 |
| New / last edge | 3 | 0.6044 | 0.6046 |
| New / last edge | 8 | 0.3155 | 0.3160 |
| New / last edge | 32 | 0.1074 | 0.1075 |
| Common existing edges | 1 | 0.9469 | 0.9466 |
| Common existing edges | 3 | 0.4724 | 0.4728 |
| Common existing edges | 8 | 0.2250 | 0.2254 |
| Common existing edges | 32 | 0.0809 | 0.0811 |
| Unchanged references | 32 | 0.9906 | 0.9876 |

Count-one new/last-edge requested read and write traffic is exactly unchanged;
its paired update ratios span 0.9791–1.0126. The unchanged-reference control spans
0.9864–1.0081 with identical traffic. Those small elapsed differences do not
establish a gain. Existing-edge count one keeps the same requested read bytes but
reduces update writes from 8,978,432 to 589,824 bytes over the 8,192 updates;
its five ratios span 0.9186–0.9638. Larger multiplicities benefit from both fewer
publications and narrower writes, but cannot be assumed common in RRT. Cleanup
remains exactly seven explicit units for new/unchanged cases and eight for common
existing edges at every multiplicity.

The initial 512-update pilot used the same two immutable binaries and completed
in 0.710 seconds; it was too short to assess small elapsed effects. The longer
screen took 6.491 seconds. Initial baseline build took 20.072 seconds; candidate
preflight rebuild took 15.11 seconds. Both long-screen Cargo invocations were
Fresh (0.031 seconds each), used both content-freshness settings and had zero
cache-lock waits. Build and execution time are not combined.

`run-native.py` records source closure, immutable binary hashes, raw phase rows
and all paired calculations. `rrt-deltas.py` temporarily instruments the exact
control's netted native `ReferenceChanges` in three existing RRT domain fixtures,
then restores its source bytes. That diagnostic excludes direct Store/Object
publications and does not establish Fourcans heavy-workload frequencies. Its
instrumented elapsed fields must not be used as performance results.

The RRT diagnostic passed all domain outputs, immutable input/result checks and
complete cleanup. Across the three native fixtures it observes 2,292 nonzero net
entries, of which 2,284 are magnitude one and eight are magnitude two (all negative
in Reactor). Workflows have 1,792 nonzero entries with none above one; parallel
has 328 with none above one; Reactor has 172 with eight above one. These fixtures
therefore do not support treating repeated alias publication as the dominant
RRT opportunity. They do not distinguish the count-one new/last versus existing
pair mix. The narrow existing-pair write improvement remains the relevant native
hypothesis to test on IC.

The first diagnostic build failed because these old fixtures directly referenced
their optional graph observer. The retry replaces only those diagnostic calls
with local labels/no-op checkpoints; all domain operations, existing statistics
reads and assertions remain. The final three-bin build took 61.017 seconds. The
baseline runtime and fixture source bytes were restored after both attempts;
the failed build, exact observer-only adaptation, instrumented source and passing
raw histograms are archived. No diagnostic hook is part of the candidate runtime.

To reproduce the native mechanism screen, source the pinned environment and use
one checkout-exclusive target. The control needs the byte-identical probe source
at this relative path; its Store source remains exact `dadc33aa`.

```sh
source ver1/tools/env.sh
python3 ver1/research/experiments/counted-ownership/run-native.py \
  --baseline /path/to/dadc33aa-control \
  --target /path/to/exclusive-native-target \
  --out /path/to/new-native-results --updates 8192
python3 ver1/research/experiments/counted-ownership/rrt-deltas.py \
  --root /path/to/dadc33aa-control \
  --target /path/to/exclusive-native-target \
  --out /path/to/new-RRT-diagnostic
```

`audit.py` verifies the indexed archive and recomputes the recorded comparisons
without building or running any workload. The receipt preserves preflight
failures alongside the passing artifacts. The separate
[populated SDK gate](sdk-app/README.md) passes all 96 rows with exact complete
endpoint instructions and memory/state against the selected control. Actual IC
ownership lifecycle and matched RRT performance remain pending; no broader
qualification follows from these screens. A future merge
with c124's descriptor cache must use its coherent cache helper rather than
copying this base's older BTreeMap cache as a second implementation.

After independent source review, the selected next-screen source removes one
unreachable partial-release disposal check. `validate_incoming` already proves
old inbound count is at least the old pair count; partial release removes strictly
less than that pair count, leaving inbound positive. The last-edge path retains
ordinary disposal. The five focused native cases pass after this cleanup; a889's
mechanism and SDK evidence above remains immutable. No broad gate is repeated
for this dead-branch removal. See `cleanup/receipt.json` for its exact source diff
and focused output.
