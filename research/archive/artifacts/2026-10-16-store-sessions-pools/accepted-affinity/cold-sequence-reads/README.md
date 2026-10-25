# Accepted bounded-affinity cold sequence reads

This fresh run compares baseline, pre-affinity and accepted bounded-affinity
Deque Wasms in retained/stable placement. The workload is unchanged from the
previous exploratory cold cohorts: two sizes (10k/100k), 16 prescribed indices,
512-element setup messages, full untimed Scan verification, and a restored
populated snapshot for each single-index Read. Completed: 192 verified calls from
12 fresh installs, one trial per index. No algorithm or timing change is made.

The unique `pool-accepted-cold-read-runner` reads an explicit immutable input
config rather than hardcoding candidate artifact paths. It records and checks
exact Wasm/source/runner/protocol/PocketIC hashes, installed module hashes,
returned values, cardinality and live allocations. Frozen source manifests are
compared before/after the corresponding Wasm build where available. All guarded
files are rehashed after execution; embedded runner source/manifest text rejects
a stale binary.

After accepted artifacts are archived, run `prepare-inputs.py`, then the archived
runner with `run-inputs.json ABS_POCKET_IC_SERVER NEW_RESULTS.json`. Original
source/binaries/reports remain immutable.

Cold means one point read per restored populated snapshot, not forced physical
page eviction. Distribution means/medians/ranges aggregate different positions;
they are not repeat-trial uncertainty. Candid and setup remain outside body/inner
counters, and committed capacity is not transient peak memory.

Fresh accepted measurements and all 21 source/artifact guards passed. See
[comparison.md](comparison.md) for means, medians, ranges and remaining
position-dependent regressions.
