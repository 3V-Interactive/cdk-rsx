# Global Takt Node slots: native screen held, 19 October 2026

**Hold this aggregate storage policy; no IC build follows.** Reusing one Node
map across an engine removes resource churn and improves serial native work,
but the concurrent twelve-branch case regresses. After checking the actual
Fourcans graph, the same immutable binaries also regress with one fork per
execution. No global result map, forest collection or shared Store allocator
was implemented. Selected main remains unchanged.

This implements the nodes-only experiment from the
[source audit](takt-node-pool-aggregation-2026-10-19.md), not its larger options.
All measurements below are native; they are not IC instructions or simulated
throughput predictions. The
[receipt and raw evidence](experiments/native-head-engine/evidence/global-nodes/receipt.json)
pin exact sources, commands, nine frozen binary hashes and the paired rows.

## Source and unchanged behavior

Control runtime is selected `8b239b71`. Research-only commits `2fc6f95d`
(standalone lock refresh), `c7387f6f` (parallel CLI restoration) and `d799f986`
(concurrent fixture) give baseline source `d799f986`; no production delta is
included. The lock selects the already-adopted const-SHA crate, and both arms
use the same lock and fixture bytes. The original fixed-four parallel artifact
was never used as a parameterized control. Every measured CSV explicitly checks
requested versus observed executions, steps, trial count and branch count.

Runtime `ec0a5649` changes three Takt files and adds two focused tests. One
`Memory.nodes: NativeMap<NodeKey,Node<D,E>>` uses a 16-byte logical
`{execution:u64,node:u32}` key. `Execution.nodes` is removed. Read, retry,
recovery, inspection and typed migration select the exact inclusive execution
prefix. Fork admission counts existing keys only at forks, with the existing
`max_nodes+1` limit; no new cap, stored count or field-projection API is added.
All configured bounds, branch payload checks, child/result order and physical
handler accounting remain. The large Data/Error fallback and complete owning
visitors are unchanged.

Runtime follow-up `a7bb672a` changes only engine access code: `node_entry` carries
the existing scoped NativeMapView and key through publication, avoiding a whole
module-envelope decode to retrieve the global map handle. This view contains a
scope capability and handle, not a borrowed arena pointer or cached slot address.
Current-index lookup still occurs after lowering. It adds no SDK API, persisted
field, ownership shortcut or changed publication boundary.

The first source passes 61 focused native tests. The scoped-view follow-up passes
the 50 relevant engine, node-scope, partial-join and addressed-result tests. New
tests cover three concurrent execution prefixes, rejected forget while Running
or DefinitionChanged, reopen/recovery, repeated joins, one-unit cleanup, the
full configured 128-node bound, and a failed fork leaving another execution's
128 live nodes intact. Existing migration and large partial joins pass.

Normal structured completion removes all child Nodes before the root. The
prototype checks this in debug builds and tests; it adds no production terminal
scan/rejection. Public forget still rejects live/DefinitionChanged work. Typed
migration retains its explicit nonempty-terminal preflight rejection. Unsupported
internally inconsistent terminal prefixes no longer have an independent owner
to dispose on forget; that invariant boundary would need review before adoption.
The saved private contract changes. There is no old-layout KEEP reader, new IC
lifecycle qualification or claim that an old memory image can be reused.

## Matched native results

Each comparison uses five rotating fresh-process pairs and immutable controls.
The two three-round screens each run 70 processes / 1,370 rows. All command,
payload/output/order, scheduling-tail and expiry checks pass; bounded cleanup
returns to the initial live-resource count. The fixture's three engines explain
the candidate's three extra initial map resources; storage is compared separately
from logical work. Ratios below divide candidate by control elapsed time.

| Native profile | First global map: work / total | Scoped view: work / total |
| --- | ---: | ---: |
| Serial, one execution, 16 trials | 0.8287 / 0.8096 | 0.8487 / 0.8291 |
| Serial, 128 executions completed sequentially | 0.6879 / 0.6809 | 0.6723 / 0.6702 |
| Four branches, 64 executions completed sequentially | 0.9352 / 0.9277 | 0.9503 / 0.9411 |
| Two branches, one execution, 16 trials | 0.9635 / 0.9547 | 0.9878 / 0.9835 |
| Two branches, 128 concurrent executions | 1.0202 / 1.0057 | 1.0293 / 1.0141 |
| Twelve branches, one execution, 16 trials | 1.0384 / 1.0320 | 1.0001 / 0.9941 |
| Twelve branches, 128 concurrent executions | 1.0647 / 1.0490 | 1.0477 / 1.0393 |

Total includes bounded expiry/reclamation. The concurrent fixture admits all
executions, then processes each first fork before children run. Its single active
storage sample is included in both work timings; there is no per-command probe.
Children succeed synchronously, and each execution repeats its graph three times.
Serial profiles cover scalar, 304-byte owning and 1-KiB fallback slots in both
Control and Local paths. Timing variability and every individual pair remain in
the raw packet; comparisons between the two candidate runs are not an isolated
measurement of the scoped-view change.

The fork-only bounded prefix traversal and its temporary key materialization
are included in these work timings. No isolated time or percentage is attributed
to that traversal, global-key comparison, envelope access or owning-graph work.
The source audit's maintained-count alternative would require extra whole
Execution publications with the selected API; it was not substituted here.

## Actual Fourcans mix and the one-fork check

The unchanged heavy mix is twelve Fanout roots plus one Relay, Scheduled and
Child per fifteen roots. A full run has 14,400 Fanout roots. Fanout has exactly
one twelve-branch fork, twelve Prepare→Remote→Done paths, then Close→Done: 39
visits per successful execution. Thus 561,600 of the observed 594,000 full visits
(94.55%) belong to Fanout, a source-derived count. Other workflows including
the 1,200 child executions are 25% of executions but only 5.45% of visits.
These are work counts, not instruction weights.

The three-round native fixture amortizes map construction across three forks;
real Fanout forks once. A relevant existing-binary rerun changes only the
requested round count to one: five rotating pairs, 20 processes, 170 rows, no
rebuild. Scoped-view singleton work/total ratios are **0.99589 / 0.98426**;
128 concurrent executions are **1.02702 / 1.00786**. Both remain exact logical
matches. Real Fanout also has remote task/reply phases absent from this native
fixture, so no weighted timing or inferred IC saving is computed. The negative
concurrent one-fork result supports holding the policy rather than selecting it
from the strong serial result alone.

## Packing and retained-index tradeoff

Both global variants have identical recorded Store counters. At 128 concurrent
executions with thirteen live Nodes each:

| Active sample | Per-execution maps | Global map |
| --- | ---: | ---: |
| Live resources | 2,079 | 1,954 |
| Allocated blocks | 7,731 | 7,178 |
| Allocated extent bytes | 6,150,144 | 5,876,736 |
| Live private slots | 1,792 | 1,792 |
| Pool-reserved bytes | 3,801,088 | 3,538,944 |
| Allocated bytes after full cleanup | 1,036,800 | 1,160,960 |
| Backing capacity, active and after cleanup | 8,668,160 | 8,668,160 |

Node slabs pack more densely across executions, saving 64 slabs / 262,144
reserved bytes in this active sample. Removing the Execution handle reduces its
slot from 968 to 936 bytes, but both still fit four per slab; fewer live slot
bytes do not imply fewer reserved Execution slabs. The global map's B-tree and
one warm Node slab survive terminal result expiry. A singleton can use more
space: twelve-branch active allocated bytes rise 90,368→92,160; final allocated
bytes rise 49,920→57,088.

Source geometry also predicts a larger compact index: 128 thirteen-entry local
`u32` indexes reserve 65,536 bytes including directories, versus 150,528 bytes
for one 1,664-entry 16-byte-key index at the same reservation high-water mark.
This follows the existing degree-eight split bounds, geometric segment reserve
and buddy rounding, rather than an allocator trace or isolated cost attribution.
The index stays warm, helping explain why active pool savings do not guarantee
smaller idle allocation. All counters describe the named sample, not cumulative
allocation traffic or measured IC memory tracking regions.

## Evidence and next decision

Initial release compilation takes 55.00 s; the successful new concurrent-bin
build takes 26.37 s after a retained missing-type-path compile failure. The first
candidate build takes 44.64 s and scoped-view build 41.42 s. The separate parallel
CLI build shares the failed multi-bin invocation; no aggregate build-wall claim
is made for that attempt. Initial focused test compilation takes 64 s. Runtime
execution is recorded separately in the receipts. Both content-freshness flags
are active, targets exclusive, and all compiler/process workers have exited.

`run-global-nodes.py` replays the three-round profiles from a runtime checkout
and external output directory. The packet contains its exact source, the
one-fork launcher, all raw CSV/stderr rows, source manifests, build/test logs,
geometry/mix calculations and decisions; compiled controls are reused by hash.
No broad SDK rerun, canonical IC build, full benchmark or lifecycle gate was
launched for this unselected representation. Keep forest/shared-slab ideas as
research until a smaller mechanism can address the demonstrated index and
concurrency costs without losing ownership or bounded cleanup.
