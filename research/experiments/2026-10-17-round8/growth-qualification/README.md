# Demand-grown Hash allocation hints on the IC

This isolated companion compares runtime constructor estimates on the same two
wasm64 artifacts (retained and stable). It is source preparation, not measured
evidence. Measurement owns source changes, build targets and execution grants.
The ordinary root attaches one opaque Probe module; no allocator controls or
special lifecycle exports enter application code.

Configurations are `new()` (no estimate), `with_expected_len(100000)` and
`with_expected_len(1000000)`. The public getter/setter checks the saved policy; setting the same estimate is
a no-op, while a changed estimate invalidates existing cursors without allocation;
there is no duplicate application configuration. Estimates are neither a limit
nor a capacity reservation. The selected candidate requests larger private-pool
refills only when actual occupancy grows. Empty, one-entry and 100-entry states
are checked explicitly.

The Probe owns one ordinary `HashMap<u64,u64>`, one directed fixed-object map for
split qualification, and eight ordinary maps for interleaving. Each scenario
uses a fresh canister and populates only its participating map(s). Statistics
cover the whole Store, including the constant empty sibling maps. Ordinary
population and point timing retain the normal u64 hash distribution. Directed
hashing is never substituted for those workloads.

| Scenario | Work |
|---|---|
| Ordinary | Empty/1/100/257/4097/10k/100k memory; population body instructions; at 100/10k/100k three trials of query hit/miss, single insertion, overwrite and bounded clear |
| Directed split | Separate populations 100/10k/100k; 32 reserved-prefix keys prepared outside timing; inserting group 33 forces the selected 32-leaf split, three trials |
| Interleaved | Eight maps populated round-robin to 100k total (12,500 each); population cost and memory; per-map point and get32 queries across maps |
| Beyond estimate | Ordinary growth from 100k through 100001 to 101024; exact readback |
| Lifecycle | Policy change without allocation, late setter trap/retry, KEEP, clear/refill with the saved estimate; actual embedded refill plus directed split under late trap/retry/KEEP |
| Optional large stage | After its separate grant, ordinary 1m population, memory and selected point probes; no directed 1m or expanded operation matrix |

The core point/split matrix has 324 observations: three configurations × two
placements × three sizes × six operations × three trials. The small interleaved
control is separate. Instructions use performance counter 0 around exactly one
normal root scope, including scope finalization. Per-request selection in
`get_many` is included; other endpoint selection is outside. Input checks, nonce handling,
transport and independent readback are outside that interval. Query nonces vary
to prevent replica response caching from substituting a previous result.
Snapshots restore identical prepared states between mutating probes. Reported
memory is committed state, not peak execution memory.

The directed keys have identity hashes. Population keys are 0..N; reserved keys
are `0xffffffff | (rank << 32)`. The prepared 32 hashes share a prefix absent from
population N≤1m. Rank 32 forces a split; the number of shared-prefix levels depends
on N, so comparisons match the same N. For refill rollback, a successful bounded
insertion of ranks 32..4095 first verifies actual reserve growth, then the host
restores the prior snapshot and repeats the same request through a late-trap
endpoint before retrying. These checks use public collection operations. In this embedded candidate,
pool reserve counts materialized slabs and spare fragments exactly once; public
group reserve stays zero. At 100k actual entries, all hinted Hash allocations
request 64 KiB extents. A positive pool-reserve delta divisible by 64 KiB proves
a fresh hinted extent was allocated; consuming existing fragments is insufficient.

Readback is bounded to 512 values per query, and population batches to 4096 entries.
Clears and physical reclamation are bounded. Retained rollback compares logical
values, policy, counters and capacities; complete stable bytes are compared
separately. KEEP uses the same compiled contract. Typed collection rebuilding
starts with the constructor's default policy unless its upgrade author changes
it; this fixture does not invent automatic policy inheritance across conversion.

The existing build/archive/cleanup helpers are pinned in `tooling-parent.json`.
After a build grant, use `build.sh` with a fresh `RSX_GROWTH_QUALIFICATION_OUT`;
`run.py` runs the six core cases with at most two workers. `run.py --large` needs
a later execution grant and writes separate reports using the same artifacts.
No historical source, ordinary benchmark fixture or production knob is changed.
