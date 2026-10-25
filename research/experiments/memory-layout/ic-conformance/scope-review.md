IC scope review of the placement simulator

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

=========================================

Reviewed repository snapshot `e25aacaf`, 2026-10-19. **Pass for the declared
heap-only, successful-execution geometric experiment.** No existing result was
found to apply the heap update formula to stable memory, ordinary queries or
failed attempts. Direct trace ingestion has a scope-enforcement gap, described
below; this is not evidence of a wrong published charge or ranking.

| Question | Finding at the reviewed snapshot |
| --- | --- |
| What does the official runner accept? | `sim/run.py:107–127` obtains traces only from `workloads.events`. `workloads._config:87–90` rejects unknown settings. Adding a query/stable configuration knob does not silently enable such a workload. |
| What does that generator emit? | Helpers at `workloads.py:181–200` emit allocation/read/write/free/work dictionaries. `run:607–634` puts setup or each queued synthetic ingress/turn/send/receive/ACK/cleanup into one contiguous begin/end. There are no stable APIs, query modes, traps, restarts or DTS-slice events. These are declared synthetic successful heap executions, not captured IC execution logs. |
| Is a normal callback compatible? | Yes. A successful replicated reply/reject callback uses native `Track` mode and starts a fresh execution. A distinct begin/end models that reset correctly. The ACK phase is a synthetic callback envelope; it does not qualify actual callback delivery/recovery. |
| Are queries supported? | No. `Execution.record:146–154` always prices access plus dirty. Ordinary query mode needs access-only native charging; composite query paths use `Track`, but neither query mode nor query-state discard is implemented. The descriptive `phase` string selects no mode. |
| Is stable memory supported? | No. `Execution` has one heap's sets and each canister has one allocator. Stable's helper eligibility, 4 KiB quotas, native stable mapping and heap-buffer effects are absent. Stable collection names or role strings cannot create another address space. |
| Are failed attempts supported? | No. An explicit unknown event kind such as `trap` fails replay. Every accepted `end` aggregates the execution and retains its logical changes. There is no attempt outcome, rollback snapshot or failed-attempt cost ledger. A capacity/bounds error raises rather than yielding a successful partial result. |
| Are DTS slices supported as new executions? | No. Every `begin` creates fresh sets. The generator emits physical execution envelopes, and docs correctly require all slices of one attempt to remain inside one envelope. Adding slice boundaries would be an invalid trace, not an implemented DTS simulation. |

Source: [model.py](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py), [run.py](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/run.py),
[workloads.py](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/workloads.py). The semantic basis is independently traced
in [heap charging](../../page-profiling/heap-charge-recheck.md) and
[stable charging](../../page-profiling/stable-charge-recheck.md), with exact IC
commits and existing actual PocketIC evidence there.

**Direct-dictionary scope enforcement needs a small guardrail.** At `e25aacaf`,
`Execution.__init__:117–124` reads only canister, execution, phase and measure;
the payload branches at `model.py:812–833` read object/range fields. Extra
annotations are hashed but otherwise ignored. Consequently, a caller could add
`memory:"stable"` to a read, `api:"query"` to begin, or `status:"trap"` to end and
still receive a heap/update interpretation. This is an unsupported annotation
being ignored, not demonstrated stable/query/failure support. Unknown event
**kinds** are rejected. Physical-conformance acceptance probes are maintained
by the independent heap lane; this scope review adds no duplicate replay run.

Minimal correction: expose a fixed `model_scope` in new result objects stating
heap-only, successful `Track` executions, whole-attempt boundaries, logical-range
projection and pinned default charge. Reject explicitly declared incompatible
memory/API/outcome/slice semantics at trace ingestion. Keep `phase`, `time` and
business labels descriptive; do not infer execution mode from arbitrary names.
This needs no query interpreter, stable emulation or change to existing valid
events, their digest, addresses or page totals.

| Documentation claim | Assessment and minimum correction |
| --- | --- |
| [Trace contract](../trace-spec.md) says heap-only and zero ranges touch nothing. | Correct, but this entry point omits the explicit successful `Track` and whole-attempt requirement. Add that sentence and state phase is descriptive. The detailed simulator notes already exclude queries, retries, rollback and upgrades. |
| [Whitepaper §2](../whitepaper.md) gives a pinned logical heap model and excludes queries/stable. | Correct scope and query distinction. Replace “wholly new first-read” with “every requested 4 KiB page unaccessed in this execution, neither read nor written” to remove ambiguity. Stable native mapping can remain cold after that helper read. |
| [Simulator notes](../simulator-notes.md#contract-and-execution-accounting) call the fee an explicit assumption, not complete instructions. | Correct. Joint unions and the identical-address copy limitation prevent claiming an exact fault oracle. No portable fee or complete Counter0 claim is established. |
| Generic zero-range behavior vs reviewed master stable64 change. | No conflict: a zero range touches no pages in every checked source. The simulator excludes API/copy instruction debits. Pinned/deployed stable64 explicitly debit 20 before returning; master returns before that debit. Do not introduce this API-version rule into heap page geometry. |
| [Audit summary](../audit-summary.md) warns a repeat stable read need not be native-charge-free. | Correct. No changed interpretation of existing heap results follows. |
| The architecture discusses retained and stable choices; target is several ledger B+trees totaling 2–4 GiB heap. | Deliberate heap-only scope is appropriate. The current fixed-index/metadata-capacity model does not qualify that population and makes no hybrid retained-versus-encoded-stable ranking. Preserve that limit when extending the large-map study. |

Pass conditions for the next revision: official traces remain unchanged; saved
valid-trace results retain their costs/digests; explicit incompatible annotations
fail before result publication; the result advertises its fixed scope. Stable,
query, failed-attempt or slice-aware claims remain unsupported until their
distinct state/cost semantics are implemented and separately qualified.

No shared implementation/documentation edits, Cargo/PocketIC jobs, additional
IC measurements or commits were performed by this lane.
