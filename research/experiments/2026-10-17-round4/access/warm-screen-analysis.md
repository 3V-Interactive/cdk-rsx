# Warm binding screen: evidence and residuals — rejected candidate

The frozen candidate `189ebfb6…032c5` passed 158 native executions. The one-trial
ordinary screen `2026-10-17-035213` compares the unchanged fixtures against
`c2ae4fa` / three-trial `032600`. Its 1,252 measured body cases contain 1,026 wins
and 226 regressions; reported committed memory is unchanged. Read cases execute
updates, and population warms startup-bound services. This does not establish cold
query or dynamically constructed binding performance. The completed companion
subsequently measured those controls and led to rejection; see [OUTCOME.md](OUTCOME.md).

## Strong point-operation results

At 100k entries, stable Map `get_hit_single` falls from 205,018 to 120,536
instructions (41.21%); `put_new_single` falls from 624,706 to 543,026 (13.07%).
Stable HashMap single hit improves 45.27%. Map get32 improves only 0.95%, illustrating
that the large fixed point-operation benefit is amortized or displaced in a batch.
These are measured body intervals, not total billed call cost.

## Map population repeats service projection

The runner populates Map through `fill` (`bench/runner/src/bin/api.rs`), not through
its API batch method. `bench/common/endpoints.rs` calls `app.put` for each key;
`bench/common/map_service.rs` projects `self.memory.entries()` in each `put`.
There are 100,000 module projections across 196 messages.

The baseline `Write::object` returns its admitted `ObjectAccess` before reading
metadata when the scope-local object cache hits. The candidate always calls
`read.meta(child.resource())?.revision` before a binding-field cache hit. `meta`
projects/clones `ResourceMeta`; the candidate consumes only its revision. It also
obtains the Store epoch through the access capability. This establishes a real
extra repeated admission path; the regression must not be dismissed as pure
code generation. Current revision remains necessary for cross-scope reuse.

Stable population increases by 196,474,387 body instructions (2.542%) and
196,588,001 inner instructions. Full 512-key messages from the third message onward
usually add roughly one million instructions; the first two messages and the final
160-key message improve. Retained population instead improves by 26,565,667 body
instructions (0.385%). Source alone does not explain this threshold or attribute
the complete cross-backing difference.

The ordinary Map API batches project once before their loop. Stable 100k
`from_iter` improves by 78,650,252 instructions and single insertion saves roughly
81.8k. The observed regression is concentrated in the repeated service-method path,
not a uniform cost on all Map insertions.

## Small Radix scans have a different residual

`bench/radix-map/src/service/api.rs` projects the module `data` field once before
constructing its cursor. Cursor steps use `CollectionAccess`; they do not return
to the module-field cache.

At 100 entries, the `iter_full` versus `iter_prefix32` delta difference is exactly
15,300 instructions, or 225 per additional returned row, in both placements.
Retained `iter_full` adds 20,280 and stable adds 19,073. Yet retained cursor-key,
cursor-value and explicit key/value cursor variants save 2,212. At 100k entries,
full scans instead save about 2k despite processing many more rows.

This rules out direct field-cache lookup on every cursor step. Changed generated
code, tree-shape-specific paths or transient allocation state remain hypotheses;
no instruction profile establishes one as the cause. The measured regressions
remain part of the selection decision.

## Evidence

- `research/artifacts/2026-10-17-round4/bound-access/candidate.json`
- `research/artifacts/2026-10-17-round4/bound-access/comparison/instructions.csv`
- Baseline/candidate `bench/results/2026-10-17-{032600,035213}/merged/api.json.gz`
  and `steps.csv`

No production source, fixture or frozen patch was changed for this analysis.
The [actual-query companion](../../../archive/artifacts/2026-10-17-round4/access-control-retry/comparison.md)
passed correctness but measured cold/dynamic regressions. This candidate was
rejected for general production; its warm update results remain valid historical
evidence for the unchanged measured workloads.
