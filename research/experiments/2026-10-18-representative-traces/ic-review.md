# Independent IC review of representative traces

Reviewer: `/root/retained_ic_architecture`, 2026-10-18. SDK source was read-only.
Reviewed final source `7cc1582` and archive
`2026-10-18-142220/whole-instructions-2026-10-18-142318`.

The independent final audit passed. It verified all 311 before/build/run/current
source hashes, four actual instrumented artifacts and 1,215 original
body/hot/warmup/outcome identities. It checked 170 observer intervals, including
60 new traces containing 61,440 updates.

The reviewer independently regenerated all three shuffled seeds, checked ordered
little-endian-u64 digests and keys, every call outcome, unique and upper-edge key
counts, final cardinalities, aggregate instruction counters and positive cycle
debits. The summary means recomputed exactly. The runner's elapsed IC-time field
is simulator scheduling information, not a physical execution-time measurement.

The report correctly distinguishes aggregate-only whole-endpoint means from body
percentiles, labels same-value replacements, states the single population
history and does not claim a duplicate uninstrumented run of the new traces.
The normal `Sample.warmup` field measures a counter/conditional interval even
when no warmup reads occur; accepting that nonzero component is correct.
No correction or blocking issue remained.

The observer measures after the synchronous generated endpoint returns, so
decoding, reply and teardown are included. IC basic-block precharging can include
the small observer tail. The counter excludes scheduler-only round accounting;
it must not be described as cycle pricing or a full scheduler-cost metric.
Noop and observer queries are outside each uninterrupted 1,024-update trace.

The accompanying normal four-way report also contains the existing upgrade
diagnostics. Their compilation-price qualification comes from the earlier pinned
IC source review: scheduler checkpoints clear `expected_compiled_wasms`; extra
heap-repopulation calls can cross a checkpoint before the repeated upgrade.
That is a schedule-consistent explanation of observed debit, not direct cache
telemetry or storage-conversion cost. This representative-input review did not
introduce a new compilation instrument. See the
[instruction-accounting note](../2026-10-18-memory/2026-10-18-ic-instruction-accounting.md).

Evidence: [final audit](2026-10-18-142220/whole-instructions-2026-10-18-142318/audit.json),
[summary](2026-10-18-142220/whole-instructions-2026-10-18-142318/summary.json),
[raw samples](2026-10-18-142220/whole-instructions-2026-10-18-142318/results.json.gz).
