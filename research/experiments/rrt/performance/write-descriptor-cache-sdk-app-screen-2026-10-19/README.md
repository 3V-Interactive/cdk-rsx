# Descriptor cache: populated SDK regression gate

Frozen descriptor candidate `5388e6d2` fails the overall SDK instruction
nonregression screen, although every business result passes. The candidate is
isolated on phase-four runtime; it contains no Cell value-root or NativeMap
change. Screen source `4ed5e585` adds only the reviewed canonical parallel-build
tooling to that runtime. All 297 SDK crate files match the frozen candidate.

All **2,568 calls across 96 aggregate rows**, N=100/N=100,000 and three trials,
match the qualified phase-four control's actions, results, populated counts and
inspected before/after state. Original/observed smoke checks, observer deltas,
all 349 source guards and canonical artifact hash checks pass. Each of the three
RSX builds freshly generates the same DID as the qualified control and performs
ordinary canonical checks; this is not a provisional-interface build. The exact
qualified runner and unchanged upstream artifacts are reused with hash checks.

| Control | Sum of row-mean endpoint instructions | Worst case |
| --- | ---: | ---: |
| Native retained | −0.54798% | −0.01056% |
| Stable | −0.26892% | −0.00076% |
| Ordinary heap | **+1.05840%** | **+21.05749%** |
| Upstream stable structures | Exactly unchanged | Exactly unchanged |

Every retained/stable case improves. Heap has ten regressions among its 24 rows,
all at N=100,000. Transfer success/rejection each add 240,000 instructions;
duplicates and fixed checkouts add 80,000. Mixed/distributed intervals also add
exact multiples of 80,000. Fixed previews and every N=100 heap case are unchanged.
All three trials reproduce each instruction total. The full rows and direct
counters remain in the packet; no no-op cost is subtracted.

Reported main/stable memory bytes match in every cohort and sampled before/after
state. These report memory capacity, not allocator placement or accessed/dirty
tracking regions. The source's lazy cache has an 18,432-byte boxed array and an
8-byte Store wrapper. The heap endpoint bodies bypass `root::with`, while their
ordinary actor initialization still attaches a marker-only Market module to the
root. Constructor allocation and tracking-region effects need investigation;
quantized deltas alone do not establish their cause. No corrective policy or
benchmark special case is included.

The parallel canonical build helper takes 14.220 s retained, 7.796 s stable and
4.767 s heap; the fresh small observer build takes 20.491 s. Native/Wasm stages
use separate exclusive warm targets and both Cargo content-freshness settings.
These elapsed times are not a sequential/parallel comparison. The PocketIC
runner takes 19.617 s and the report audit 0.108 s. PIC is the same pinned
16.0.0 binary. Targets were released after compilation.

[Comparison and receipt](receipt.json) include the per-case deltas, source and
artifact hashes, environment, commands and measured stage times.
[`packet.tar.gz`](packet.tar.gz) keeps raw compressed results, source guards,
Cargo/stage provenance, observer receipts, canonical metadata, runner scripts,
comparison script and logs. Prepared binaries remain in the ignored frozen run
directory named by the receipt. No extra baseline build, full SDK suite or heavy
RRT run was performed for this gate. Other lifecycle/heavy evidence is separate;
this result prevents claiming overall SDK nonregression for the current cache.
