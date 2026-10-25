# Workload conformance review — 2026-10-19

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed base `e25aacaf30ab986d62a5d0fc99718fd612b870e8`, the current boundary clarifications, [heap recheck](../../page-profiling/heap-charge-recheck.md), [stable recheck](../../page-profiling/stable-charge-recheck.md), whitepaper, trace/model notes and recorded results. No builds, IC runs or placement-matrix reruns.

**Verdict:** no new supported heap A64/D64 pricing contradiction or merged modeled callback was found. The current recommendation to retain dense, shared sequential segments and compact-backed packing as controls is justified. None is qualified for the 2–4 GiB aggregate-per-canister ledger target.

## Every modeled physical entry starts fresh

[`_Simulation.run`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/workloads.py#L607) emits a complete `begin`/body/`end` for every noncancelled scheduled event. [`replay`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py) constructs a new `Execution` and its `PageSets` on every `begin`; allocator state survives, tracking state does not. A phase name never grants warm tracking from a prior entry.

| Real entry or operation | Generated phase/path | Tracking interpretation |
| --- | --- | --- |
| Public workflow admission | `ingress` → `_ingress`, line 356 | Fresh entry per admitted ingress message; default admits one root |
| Peer batch receiver | `receive` → `_receive`, line 430 | Fresh receiver entry; saves its own frame objects and ready work |
| Sender's successful reply/ACK callback | `ack` → `_ack`, line 453 | Fresh sender entry; retires sender frames/exchange only here |
| Timer or self-call receiver running scheduler work | `turn` → `_turn`, line 535 | Fresh entry for each synthetic turn; many ready items share this entry |
| Expiry/pruner maintenance | `cleanup` → `_cleanup`, line 596 | Fresh maintenance entry per modeled batch, not per logical retired record |
| Batch preparation/launch | `send` → `_send`, line 396 | Separate synthetic entry; real shared scheduler can prepare a batch inside another pump entry |
| Independent reducer-job admission | `reducer_admission` → `_reducer_admission`, line 602 | Explicit fresh synthetic admission entry |
| Internal helper, future poll, workflow step, DTS continuation | Within the current body | No reset; these are not new IC message entries |

A direct streaming check at seed 1, `cleanup_batch=32`, found mixed counts `ingress=64, turn=32, send=28, receive=28, ack=28, cleanup=20`, plus four unmeasured setup entries. All 28 exchanges had distinct sender-send, peer-receive and sender-ACK execution identities. Every incoming frame was consumed in a different later `turn`; none resumed in its receive entry. The `ack_delay=1, consume_delay=12` control passed the same checks for 32 exchanges. Reducer-only work had 2 admission, 12 turn and 12 cleanup entries.

The existing [workload tests](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/test_workloads.py#L137) cover delayed consume and ACK-before-consume. The explicit [reset tests](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/test_model.py#L42) now check ingress, timer, heartbeat, self-call, reply, reject and cleanup labels at 80,000 per first read or 160,000 per first write in each new entry. Internal work/DTS markers preserve one entry's sets. These labels test reset semantics; they do not simulate each API's full execution.

**Actual coverage omissions:** real [`Controller::pump`](../../../../rrt/crates/cdk-rsx-reactor/src/ic.rs#L174) has caller-side reply continuations for its `reactor_turn` self-calls, with bool decoding/controller work. The synthetic turn list does not enumerate those wrapper-only entries, all timer/executor plumbing, or native-operation callbacks. Those costs are excluded, not merged into a prior entry's page sets. Include a fresh entry if those paths are added. A remote response frame is another peer `receive`, followed by later consumption; it is distinct from the ACK callback for transporting that frame.

`cleanup` here means logical expiry pruning, **not** IC cleanup after a trapping callback. Rejects, traps, restart attempts and their cleanup callbacks are unsupported success-model paths. Their absence is not a reset bug or justification to invent zero-cost failure events. Keep the successful-trace qualification explicit. The known extra `send` and globally adjacent cleanup boundaries are conservative workload choices; changing them is a matched boundary sensitivity, not a placement win.

## Implications for ledger B+trees

Root/upper-route reuse is per physical entry, not lifetime-long and not per helper invocation. A payload-only check with the current `PageSets` at addresses above 3 GiB gives:

| Same useful accesses | One entry | 32 separate entries |
| --- | ---: | ---: |
| Thirty-two reads of one root region | 80,000 | 2,560,000 |
| One shared read-only root plus 32 distinct written leaf regions | 5,200,000 | 7,680,000 |

These omit allocator/runtime accesses deliberately and are arithmetic examples, not ledger predictions. Several maps have several roots, but roots and controls sharing a physical region still share its charge. Writes add D64 once per region per entry, even when multiple balances/steps mutate it. A 2–4 GiB resident population does not itself incur a full-population fee on a sparse transaction; construction in prior calls also does not keep the next call warm.

The current [whitepaper](../whitepaper.md), [trace contract](../trace-spec.md), [model notes](../simulator-notes.md) and [audit summary](../audit-summary.md) express this union/reset rule consistently. Their declared omissions should not be relabeled arithmetic defects.

## Recorded inferences checked

| Claim | Check and restriction |
| --- | --- |
| Large compact/dense reducer turns differ by 0.62% | Correct: `77.76M → 78.24M`, a 0.48M difference. The complete 3.36M gap also includes 2.56M cleanup and 0.32M admission. This is complete modeled **turn** surcharge, not isolated B+tree lookup cost or whole-call instructions. [Raw rows](../results/compact-large.json) |
| Shared segments beat compact on default mixed traffic | Correct: `114.08M < 117.44M` at 4 KiB offset. At offset 0 the relation reverses (`119.28M > 117.44M`), as it does at 32/60 KiB. The docs correctly retain both controls. No allocator-owned 64 KiB container is required for adjacent segments to share an IC region. [Offset evidence](../audit-experiment/offsets.json) |
| Compact metadata ablation remains causal | Correct for the matched packed pair: equal payload placements, probe order and work; changed paid metadata locations. It cannot select compact backing geometry over segmented/dense geometries. |
| More key seeds qualify population geometry | Not claimed by the current docs, correctly. Sorted bulk loading, incremental splits, holes and churn can change physical addresses and metadata occupancy even with identical final logical keys. |
| Current tables qualify multi-GiB metadata | Explicitly rejected by the docs, correctly. At 32 bytes per region summary, 2–4 GiB would need approximately 1–2 MiB of summaries, spanning 16–32 charge regions, before holes/other controls. Scaling must pay actual searches, growth and updates; metadata is not charged wholesale merely because resident. |

## Minimal next qualification

Freeze the three controls and a common memory constraint before these stages. Use Linux A64/D64 as the heap projection, preserving ordinary Wasm costs as unmeasured; do not infer step capacity from a page-count ratio.

| Stage | Smallest useful matched cases | Required distinction |
| --- | --- | --- |
| Sparse-model oracle | Materialized small multi-map tree versus implicit resident tree; one commit vs 32 commits in one entry | Exact routing addresses, search ranges, multi-key writes, split results, occupancy and final deltas; reset only at real entries |
| Target endpoints | 2 and 4 GiB aggregate, several maps; whole-map random vs 90% hot-key traffic, fixed 32-commit turns | Four logical traces per fixed geometry; shared routes, independent leaves and real paid authority/index/allocator paths |
| Held-out history | One bulk-loaded control versus incremental split/churn population at 4 GiB; fixed transaction stream | Preserve each policy's allocation history and holes; exercise inserts/deletes, replay/result overlap and metadata spill |
| RRT overlay and alignment | Reuse the held-out history with small workflow fanout, receive→later-consume→ACK, actual inline prefixes; offsets 0/4/60 KiB | Separate real message entries; restore hard arenas and branch/index multiplicities; count policy-specific absolute crossings |

Report phase-level and total A64/D64, peak entry footprint, useful commits/steps, reserved/live/high-water memory and capacity failures. Keep setup/conversion costs separate with an explicit horizon. Do not add per-map/per-phase category fees after the shared region union. A valid implicit population preserves cold occupancy, allocator controls and physical link changes without allocating every payload byte in Python. Moving maintenance and budget feedback remain separate experiments after this nonmoving target model passes.

No shared model, generator or documentation was changed by this review. The boundary stream check generated three traces only; it did not replay the earlier 69 placement rows.
