# Whitepaper conformance to the independent IC rechecks

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed commit `e25aacaf30ab986d62a5d0fc99718fd612b870e8`, read-only.
Basis: [heap recheck](../../page-profiling/heap-charge-recheck.md),
[stable recheck](../../page-profiling/stable-charge-recheck.md) and
[source/calibration overview](../../page-profiling/README.md).
Compared [whitepaper](../whitepaper.md), [trace contract](../trace-spec.md),
[model notes](../simulator-notes.md) and [audit summary](../audit-summary.md).
Also checked exact `fc21803c` Git objects for conversions, counter subtraction
and API modification-tracking selection; sibling working files were not used.

**Verdict: PASS for the recorded heap-only logical projection; CONDITIONAL for
unambiguous documentation scope.** No finding requires repricing the preserved
rows, changing the binary pin or rerunning the 46-test/15-row correction packet.
The small wording corrections below do not establish a production layout winner.

| Subject | Finding and disposition |
| --- | --- |
| Linux `80000*(A64+D64)` | Correct for the checked Linux path/configuration, with actual accesses and dirty tracking enabled. The paper's formula is pinned but does not explicitly say Linux. Add that qualifier; do not present 80,000 as a host-portable constant. |
| “Absolute” address geometry | Model arithmetic is correct: `offset//65536` uses the canister's Wasm-linear-memory offsets, including its managed-arena prefix. Define this explicitly. It is neither host virtual-address alignment nor alignment relative to each allocator arena. No address/model correction is needed. |
| “Each backing has its own region space” | Ambiguous in whitepaper §4: separate allocator backings do **not** get separate fee sets. Replace with “heap and stable are separate memory spaces; all heap subarenas/backings in one canister share the heap's linear-offset region system.” |
| Queries | Current whitepaper correctly distinguishes ordinary query API executions from stateful/composite executions and excludes both. Classification follows execution API, not endpoint name; an ordinary query export can run statefully inside a composite graph. No heap-result change follows. |
| Tracking reset and unions | Correct: new physical entries have fresh sets; ordinary calls, future polls and DTS continuations do not. Writes imply access, and metadata/payload share each execution's union. Category unions must not be added as fees. |
| Budget exhaustion | No current text explicitly claims immediate trapping, but the model is not a budget simulator. Add one sentence that tracker subtraction itself does not trap/yield; actual metering checkpoints and reporting caps govern exhaustion. A future feedback model must not invent a trap/reset at each touch. |
| Stable exception | Correctly excluded from simulated fees. Tighten the paper's “wholly new first-read” to “every requested 4 KiB logical page is unaccessed, neither read nor written, in this execution.” Helper, native stable mapping and heap-destination tracking are distinct. Repeated stable reads are not automatically fee-free. |
| Maintenance | Conformant as a proposal: ordinary charged scheduling, valid references between batches, rollback of the current message, paid scans/copies/repairs/progress, old/new coexistence and a finite payback horizon. The current model implements no mover or heat-grouping collector. |
| 2–4 GiB ledger B+trees | Correctly a future aggregate per-canister target. Existing fixed tables and small traces do not qualify it; 512 summary rows cover only 32 MiB of small-subslab backing. No extrapolated throughput, upgrade or universal-layout claim is made. |

## Minimal consolidated correction

Add near the first formula:

> For the checked Linux IC/PocketIC configuration, addresses here are byte
> offsets from the start of the relevant Wasm memory. Region `r` is offsets
> `[r*65536,(r+1)*65536)`, independently of allocator/subarena boundaries.
> The heap projection is `80000*(A64+D64)` for dirty-tracked executions.
> It is logical transition accounting, not complete instructions or a budget
> stopping rule: the tracker debits the counter without immediately trapping;
> metering checkpoints and execution accounting handle exhaustion.

Use the same offset definition once in the trace/model notes, and replace the
ambiguous backing-space sentence in §4. Existing query and self-copy caveats can
remain. No generic new CPU constants or stable fee implementation is warranted.

## PASS / CONDITIONAL / FAIL boundaries

- **PASS:** existing successful replicated heap traces under the pinned Linux
  projection; per-execution region unions; same-source logical/cost comparisons.
- **CONDITIONAL:** interpreting every modeled logical write as an actual dirty
  fault, or translating projections into Counter0, cycles, budget packing or
  latency. Self-copy optimization and overshoot/reporting behavior prevent that
  inference; these are already separate from the recorded objective.
- **FAIL if claimed:** stable fees from heap-style logical sets; dirty-free
  treatment of every query; fresh sets per DTS slice; host-address/arena-relative
  fee regions; free moving maintenance; or qualification of the 2–4 GiB target.
  These are rejection boundaries, not claims the current results do those things.

Reviewed-master stable64 zero-length/bounds debit ordering differs from the
PocketIC/deployed pins; nonzero helper/tracker behavior remains the checked basis.
Because this simulation excludes stable calls and failures, that difference
requires neither new prices nor silent substitution of a newer runtime.

The current trace contract's heap-only scope should also say explicitly that
`begin` denotes a successful replicated execution attempt. Unsupported API/memory
annotations must not silently imply supported query/stable semantics; separate
[scope review](scope-review.md) and model review cover the input guards.
No new simulation was run here.

Only this report was authored. No shared documents/model, sibling files, builds,
IC runs or commits changed.
