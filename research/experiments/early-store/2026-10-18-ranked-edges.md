# Omit reverse cycle indexes where compiled ranks already prove acyclicity

This isolated candidate starts at `d3aad515` (runtime same as `59e3bfa1`).
It changes fresh Store format 10 to 11, with no compatibility reader. It has not
yet passed an actual IC performance or lifecycle gate.

`create_ranked` persists an immutable reference depth. Publication rejects any
ranked source whose target is unranked or has equal/greater depth. Consequently
no ranked node can be an ancestor of an unranked node. Exact fallback cycle
searches start at unranked sources and therefore require reverse links only for
unranked targets. Keeping those links for ranked targets adds neighboring-edge
reads and writes without supplying a necessary proof.

The candidate keeps the exact outgoing multiset and incoming count for every
resource. Ranked targets omit reverse-list membership. Unranked graph mutation,
owner/identity checks, alias multiplicities, same-command moves and bounded
reclamation remain unchanged. It does not defer or combine ownership changes.

## Native screening evidence

The same [probe](ranked-edge-probe/src/main.rs) constructs 128 mixed-storage
parents and a shared child, adds four duplicate aliases per parent, releases
those aliases and disposes/reclaims the graph one unit at a time. The ranked
cohort also mixes ranked and unranked parents. Persistent counts and complete
cleanup are asserted. These are backing-memory API operations, **not IC
instructions, pages or timings**. Setup is outside the measured phases.

| Phase | Reads before → after | Fewer reads | Writes before → after |
| --- | ---: | ---: | ---: |
| attach | 2,186 → 1,551 | 29.05% | 2,338 → 2,211 |
| duplicate | 7,148 → 4,100 | 42.64% | 1,536 → 1,536 |
| release_alias | 7,148 → 4,100 | 42.64% | 1,536 → 1,536 |
| dispose_reclaim | 4,868 → 3,851 | 20.89% | 3,361 → 3,234 |

The unranked cohort has identical reads, writes and byte counts in every phase.
Both cohorts retain exactly 257 reclamation units before and after. Raw counters
include bytes: [before](ranked-edge-probe/ranked-edge-before.jsonl),
[after](ranked-edge-probe/ranked-edge-after.jsonl).

The focused graph gate passes 11 cases, including mixed-rank graphs checked
against an independent counted reachability model and aliases moved through a
zero-count interval before incremental reclamation across reopen. The final combined Store/Collections/derive gate passes **872 tests across 121
result groups**, with no failures (existing ignored documentation examples remain
ignored). Independent SDK and IC source reviews find no algorithmic blocker.
The SDK review prompted an explicit rank guard on the incoming-neighbor insertion
path, avoiding any use of that index for ranked targets. The final source was
retested, and the probe output remained byte-identical. Host rollback simulation
remains test-only; actual IC rollback/KEEP still requires qualification.

Run against a checkout with its pinned compiler and an idle target cache:

```sh
source ver1/tools/env.sh
cargo run --locked --manifest-path ver1/research/ranked-edge-probe/Cargo.toml
```

For comparison, copy the unchanged probe into a baseline checkout under the same
relative path. Do not compare host wall-time as though it were IC instruction
cost. Native counts justify an IC candidate, not a throughput claim.
