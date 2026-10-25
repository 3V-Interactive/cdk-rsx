# NativeMap: actual-IC head mechanism screen

The reviewed NativeMap primitive/domain adapter is promising for further
qualification. A matched 176-row actual-IC screen reduces complete endpoint plus
cleanup instructions substantially for populated heads, and the gains persist
across separate calls. Singleton scalar edits remain a regression. This is a
synthetic head-storage mechanism result, not Takt or RRT throughput, a production
selection, or lifecycle qualification.

## Exact paired workload

One small canonical executable contains two head widths and both alternatives:
`NativeMap<u32, Head>` versus `Map<u32, Cell<Head>>`. Each fresh canister populates
only its selected representation and width. Four empty/selected map fields are
present in both alternatives, adding common setup cost. No representation shares
its live population or allocator history with its comparator.

Native slots are statically checked at 1,632 and 968 bytes, matching current Takt
Node/Execution widths. They have scalar/padding words and three aliases to one
immutable 0-byte or 304-byte body. Populations are 1 and 128. This models head
width and repeated owning aliases, not every real Takt field or outgoing degree.

Population commits in an earlier update. Before every sequence, the harness
restores that canister's population snapshot, restarts it and issues one untimed
no-op update. Counter/cycle baselines follow that no-op. It measures either 32
operations in one call or 32 consecutive one-operation calls, with no warmups or
counter probes between those calls. Existing-entry replacement is checked; a
missing replacement must leave the original keys/counts unchanged.

The five sequences are head read, scalar edit, head lookup plus three body lifts,
clone-and-insert, and monotonic-key remove/create churn. Clone-and-insert reads
an existing head before inserting its cloned value; it is not isolated insert.
Baseline edits retain the Cell location from their original lookup. Both churn
paths remove and lift the old value once, while its source write scope remains
alive, then create a new head at a fresh monotonic key. A separate sequence removes
the last/all heads while the map owner stays attached.

Every returned checksum/length matches an independent host model. The final
query checks keys/counts/counters, every padding word and all bytes of all three
payload aliases, before and after bounded cleanup. All 176 rows/88 pairs pass;
there are 2,656 measured workload updates, 6,152 logical operations, 208 explicit
cleanup updates and 1,664 explicitly reported cleanup units. Automatic scope
finalization is also inside the complete-wrapper counters. Every cleanup
sequence ends with a zero-unit result. NativeMap's graph degree and independent
Cell retirement costs therefore remain part of the comparison.

## Complete sequence plus cleanup instructions

Primary percentages below compare sums over complete returning endpoint wrappers
and the following bounded cleanup, including its final empty check. Negative is
lower for NativeMap. Body and root-scope counters and cycle debits are archived
separately; no no-op cost is subtracted.

| 1,632-byte head, 304-byte body | N=1, 32 ops in one call | N=1, 32 calls | N=128, 32 ops in one call | N=128, 32 calls |
| --- | ---: | ---: | ---: | ---: |
| Head read | −2.52% | −0.57% | −40.60% | −22.04% |
| Scalar edit | **+4.11%** | +0.015% | −34.19% | −13.64% |
| Head and three body lifts | −2.24% | −0.68% | −33.32% | −21.82% |
| Clone-and-insert | −46.27% | −13.54% | −51.08% | −22.57% |
| Monotonic-key churn | −48.96% | −9.80% | −62.86% | −34.48% |

At N=128, the read sequence changes from 3,494,324 to 2,075,787 instructions;
scalar edit changes from 4,667,098 to 3,071,554. Across 32 separate returning calls,
read changes from 36,045,948 to 28,099,830 and scalar edit from 41,289,292 to
35,655,597. These per-call results show that the populated benefit is not solely
same-message scope amortization. They do not establish a full workflow gain.

Clearing all 128 owning heads while retaining their map owner changes total
complete-work-plus-cleanup instructions from 41,374,340 to 13,084,218 (−68.38%).
The baseline needs seven explicit cleanup calls with units
`64,64,64,64,64,16,0`; NativeMap's explicit check returns zero. At N=1, that clear
sequence improves only 1.84%. Automatic finalization work remains metered in both
cases; explicit cleanup units do not count all work already done there.

Across both widths/body sizes, head-read improvements range from 0.74–44.64% for
one batched call and 0.43–23.68% across separate calls. Batched scalar edits range
from 42.44% lower to 4.11% higher; separate-call edits range from 18.33% lower to
0.015% higher. All 88 percentages, raw costs, cleanup units, reply/body/scope sums
and per-call means are in the packet. There is no arbitrary matrix average
presented as Takt's operation mix.

Empty-owner management metrics are contextual logical memory/high-water and
snapshot accounting, not live private-pool occupancy. They cannot establish that
unused slabs are freed. The real Takt native investigation separately reports
higher retained allocation for many completed executions that still own empty
node maps. That lifetime/space issue remains relevant despite the metered clear
cost above; this fixture does not hide it behind a memory-saving claim.

## Source, ordinary artifact and observer boundary

The candidate composes the exact six Collections code/test files from reviewed
adapter `e757e488` and primitive `b0cf7ebd` on selected phase-four `e44b8efd`.
Store/Cell source matches phase four; the rejected direct Cell read change is
absent. The fixture's canonical Rust source is `091ba5f9`, using ordinary root,
opaque owner memory and bound views. The matrix harness is `464ecb9f`.

The canonical native/Wasm builder emits a fresh `root::candid()` DID and validates
the prepared artifact with its normal six-file completion marker. All 335 captured
source inputs stay byte-identical during compilation. The build uses the pinned
compiler, 16 jobs, both checksum/content freshness settings and an exclusive warm
target; verbose compiler/build provenance is retained. No handwritten business
interface or canonical CLI bypass is introduced.

Ordinary prepared Wasm SHA-256 is
`2c5590f63ad077c2f596e25924aabdef99f4d875db7cc6ac3fcab924ffe7052b`.
It stays untouched. The diagnostic module is
`bb902036895f85c4683d92581a0d7ef3a64bc2724c8caf67ea6da0fec41615d7`.
The unchanged shared `bench/four-way/instrument::instrument_methods` wraps exactly
`run`, `reclaim` and `clear`, with `noop` in separate counters. It preserves original
function bodies, imports, data, memory, table positions and custom sections, and
samples Counter0 after the original generated wrapper returns. Its small matched
observer overhead is included; later bookkeeping and replica-only work are not.
Workload and cleanup use separate observation intervals. No timer/callback work
is claimed, and trapped attempts would roll back these counters.

The helper deliberately keeps the original public Candid metadata byte-identical
and exposes its raw diagnostic query outside that metadata. SDK `check-candid`
therefore reports exactly that extra query on the diagnostic module. This
expected boundary is recorded, approved for this screen and not presented as a
canonical deployment artifact. The ordinary module and its fresh DID pass the
normal check. The existing pic-js client decodes the helper's six nat64 counters.
The earlier async-RRT observer attempt rejected this synchronous fixture for
missing its timer export; no custom observer variant or dummy timer was added.

An independent IC-agent audit recomputes all 88 pairs and verifies wrapper counts,
no measured no-op, body/scope reply sums, cleanup termination, paired final
states/checksums and 36 indexed source/artifact/harness/server records. The
[packet receipt](qualification/native-map-heads-ic-2026-10-19/receipt.json)
includes that audit, all raw rows, CSV/JSON comparisons, source/build proof,
ordinary and diagnostic Wasms, shared observer proof and fixture corrections.

## Motoko comparison and remaining qualification

Motoko Takt stores Nodes as ordinary record values in its Nat map, and
`Engine.advanceVia` assigns the checked new `node.data` directly (`src/Engine.mo`,
commit `b7d42910`, lines 318 onward). Rust's current map-to-Cell representation
adds a separate Store resource/descriptor per head. NativeMap explores removing
that private persistence identity while keeping the head's actual native graph,
exact alias multiplicity, checked current-entry replacement and ordinary bounded
reclamation under the map owner. Private addresses do not become logical workflow
identities. Motoko still has managed heap allocation/GC; this is not a claim that
its node operations allocate nothing or that this screen measures Motoko costs.

The evidence favors investigating a compact directory plus private wide heads,
rather than placing every wide value directly in each B-tree node. Pooling also
aggregates the owning graph and can retain empty per-execution slabs, so its
tradeoffs require real Takt lifetimes. No payload limit, immutability, admission,
workflow ordering, retry identity or delivery/recovery guarantee is relaxed.

The separate [actual IC lifecycle gate](native-map-lifecycle-ic-2026-10-19.md)
now passes 2 MB alias/fallback lifetime, late-trap rollback, changed-binary
KEEP/reset, incompatible-contract rejection and bounded reclamation on the same
primitive. It uses a new focused fixture layout and does not alter these metered
artifacts or results. Real Takt behavior/performance and final combined SDK
regressions remain required; the tiny mechanism result does not replace them.

Initial canonical build took 38.406 seconds; the fixture-only clear-live-owner
follow-up took 23.915 seconds. Cargo reports 10.00 seconds for the tiny observer
caller build. The entire matrix, including population, snapshots, queries and
management work outside measured intervals, took 35.588 host seconds. These build
and host times are separate from IC instructions/cycles and establish no isolated
host-speed or simulated workflow-throughput result. Prepared artifacts and the
assigned warm target remain retained.
