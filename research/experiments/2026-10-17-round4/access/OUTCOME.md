# Outcome: rejected for general production

The round-4 general binding-field cache is rejected. Source review and 158 native
executions passed. The actual IC companion passed all 120 query observations and
four trap/retry/KEEP lifecycle cases. The decision is about the performance and
complexity tradeoff, not a discovered stale-value or ownership bug.

| Measured workload | Retained change | Stable change |
| --- | ---: | ---: |
| Cold single scalar query | +1.58% | +1.57% |
| Cold single handle query | +1.67% | +1.48% |
| Dynamic single scalar query | +3.09% | +1.47% |
| Dynamic single handle query | +3.16% | +1.51% |
| Cold two-pass multi-field query | +5.32% | +2.53% |
| Dynamic two-pass child query | +4.50% | +2.16% |
| Update-warmed two-pass query | −0.99% | −0.80% |
| Map population, 100k entries in updates | −0.385% | +2.542% |

Positive changes cost more instructions. These are measured body intervals, not
end-to-end latency or total billed execution. The two-pass query reads three
scalar fields and one Cell value twice; single-field controls perform exactly one
scalar getter or one black-boxed Cell-handle projection. Query nonce values avoid
reusing replica query responses, and repeated query fills are discarded. See the
[exact companion observations](../../../archive/artifacts/2026-10-17-round4/access-control-retry/comparison.md)
and [warm update residual analysis](warm-screen-analysis.md).

Strong warmed update point wins remain valid: stable Map single get improved
41.21%, stable HashMap single get 45.27%, and stable Map single put 13.07% in the
ordinary screen. They do not establish similar real-query gains. The broad cold
and dynamic costs, repeated service-projection population regression, and added
per-service allocation/Store epoch machinery make this version unsuitable as the
general default.

The lazy cache also sizes its Vec to all compiled record fields, including
ineligible fields. The four/five-field actual-query fixture therefore does not
establish a maximum cost for wide records. No further variant was attempted in
this round.

`source.patch`, `tests.patch`, manifests and measured artifacts remain unchanged.
The source-reviewed `atomic-api/source.patch` is also unapplied research: its
`fetch_update`→`try_update` change belongs only to the rejected epoch machinery.
No compatibility implementation or optional production cache is retained.

A future hypothesis is a generated, typed startup binding for collection handles,
combined with the existing scope-local admission/invalidation proof, rather than
lazy copied-byte slots for every small field. It would need to avoid cold-query
allocation and repeated service-call metadata work while preserving replacement,
retirement and ownership. This is an unimplemented direction, not a new variant
or an accepted design.
