# Native owning-degree probe

This is diagnostic instrumentation, not a storage-layout candidate. The patch
only emits native events; it changes no persisted bytes, validation decisions or
ownership operations. It is kept as a patch so evidence commits do not modify
the production SDK. Apply to the recorded integrated base `38a2a499`:

```sh
git apply rrt/research/experiments/owning-degree-probe/instrumentation.patch
export CARGO_TARGET_DIR="$PWD/rrt/tmp/target-owning-degree"
export TMPDIR="$PWD/rrt/tmp"
source ver1/tools/env.sh
export RUSTFLAGS='--cfg graph_degree_probe --check-cfg=cfg(graph_degree_probe)'
# env.sh forces both content-freshness flags; keep this target checkout-exclusive.
cargo build --locked --manifest-path rrt/research/experiments/owning-degree-probe/Cargo.toml --bins -j4
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/workflows" 16 8 1 > workflows.csv 2> workflows.tsv
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/reactor" > reactor.txt 2> reactor.tsv
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/debug/parallel" > parallel.csv 2> parallel.tsv
python3 rrt/research/experiments/owning-degree-probe/analyze.py workflows.tsv reactor.tsv parallel.tsv --output summary.json
git apply -R rrt/research/experiments/owning-degree-probe/instrumentation.patch
```

`workflows` reuses the earlier exact-output/immutable-input/expiry cost fixture;
its instrumented elapsed fields are **not performance results**. `reactor` uses
the source-derived two-peer fixture, eight real durable Takt/Reactor calls and
96-byte external input/request fields. It checks all eight exact results, clears
only their saved addresses and reclaims to each actor's initial resource count.
`parallel` uses four workflows, three rounds and four ordered child results with
the same external payload; terminal snapshots and full cleanup must match.

The analyzer checks every committed checkpoint against descriptor degree,
ACTIVE/RETIRED resource counters and the exact `2*n-1` live trie nodes for each
positive distinct degree. It distinguishes lifetime peak degree from committed
degree, multiplicity from distinct targets, and setup resources from resources
created by work. Allocation identities include incarnations. Shared-metadata
allocations use a nil resource identity, so they are counted by event ordinal
when two independent Stores coexist; no ownership node can use that identity.

The conservative first-edge count includes only sources whose complete observed
lifetime never exceeds one distinct ranked target. It is an allocation bound,
not an IC instruction estimate or a complete promotion policy simulation.
