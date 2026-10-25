# Benchmark scope and measurement

Current runtime selection uses matched complete Heavy16: 16 canisters, the same
seven workflow graphs and arrival/batch/instruction settings, exact workflow,
transport and block totals, certified tips, latency and drained maintenance.
Normal tooling lives in [rrt/tools](../../../../../rrt/tools). Native unit timings help
find costs; they do not replace complete actual-canister measurements.

Record complete replicated instructions including page fees, separating observer
queries, aborted DTS attempts and scheduler-only accounting. Report body counters
and cycles separately. Populate earlier, warm once before each measured sequence,
and preserve independent paths/keys rather than selecting a favorable lookup.
Each execution/callback starts fresh page tracking. Grown memory is capacity,
not live allocation or host RSS.

Historical collection-operation matrices and native byte-traffic screens remain
in dated reports and [benchmarks/results](../../../benchmarks/native-results). Their old
encoded-object canisters/runners were removed with that engine. The new native
carriers need a fresh operation matrix; old results must not be relabeled.
See [measurement details](../../../benchmarks/measurement.md),
[status](status.md) and [verification](verification.md).
