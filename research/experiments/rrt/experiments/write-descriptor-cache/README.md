# Native write-descriptor cache probe

This is a raw Store mechanism benchmark, not application throughput or IC cost.
The current source uses the unsafe unique-backing Memory API and never creates a
second writer or deliberately violates its authority contract. Build it with the
pinned compiler and both Cargo content-freshness flags in an exclusive target:

```sh
export CARGO_TARGET_DIR="$PWD/rrt/tmp/target-descriptor-cache"
source ver1/tools/env.sh
cargo build --manifest-path rrt/research/experiments/write-descriptor-cache/Cargo.toml --release --locked -j4
```

The binary takes `working-set touches-per-scope scopes read|edit trial`, or
`semantics` for owner/retirement/reuse/reattach checks. Example:

```sh
rrt/tmp/target-descriptor-cache/x86_64-unknown-linux-gnu/release/write-descriptor-cache 16 16 100000 edit 0
```

Population, reopen, no-op update, verification and cleanup stay outside timing.
Every measured scope remains a fresh ownership-finalization boundary. Successful
runs verify exact metadata/revisions, reopen and budget1 retirement cleanup.
The rotating 128/1024 sets deliberately cause all 64 direct-cache slots to collide.

The historical matched producer, counter instrumentation, three alternative
patches and prior safe-trait alias reproduction are frozen in
[`preliminary-probe-source.tar.gz`](../../qualification/write-descriptor-cache-2026-10-19/preliminary-probe-source.tar.gz).
Extract that archive at this same path in an isolated e44b8efd checkout to replay
its recorded builds. It includes the old safe Memory fixture solely as evidence
of the authority gap; it is not a valid implementation of today's unsafe trait.
The archive's build.py accepts the eight variant names in its specs, uses one
exclusive target, records all dependency source hashes, and restores production
source in finally. Create `rrt/tmp/descriptor-cache-screen` first. Default run.py
runs the B-tree pair; `--fixed` runs baseline/fixed-fresh/fixed-reused. Do not run
those source-swapping producers in a tree used by another build.

The preliminary timing artifacts preceded the final unsafe trait and expanded
regressions. They are not relabeled as frozen-source timing artifacts. The final
source has 58 native tests plus 3 compile-fail docs and a locality compile check;
actual IC qualification is separate. Replay the archived counters/medians with:

```sh
python3 rrt/research/experiments/write-descriptor-cache/analyze.py
```

See [report](../../write-descriptor-cache-2026-10-19.md) and
[receipt](../../qualification/write-descriptor-cache-2026-10-19/receipt.json).
