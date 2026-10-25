# Heap Fourcans

Seven generated JSON graphs, reducer workload, settings and public Candid match
the Rust RRT Fourcans benchmark. Services use ordinary Rust heap state, and reinstall starts fresh. Upgrades are unsupported and discard heap state. No upgrade benchmark is implied.

Build from a frozen source checkout after sourcing `ver1/tools/env.sh`:

```sh
python3 hrrt/tools/build.py --app fourcans \
  --target-dir /srv/shared/code/icrustmem/rrt/tmp/hrrt/LEASED-TARGET \
  --output /srv/shared/code/icrustmem/rrt/tmp/hrrt/ARTIFACT \
  --pocket-ic /absolute/path/to/pocket-ic
```

The builder uses ordinary Wasm start/data and heap allocation. It generates fresh
Candid from native endpoint descriptors and appends only that public Candid custom
section with wasm-encoder, then runs the shared Wasm/Candid validator. It never
invokes the persistent artifact transformer. Build inputs and outputs are hashed;
source changes during compilation reject publication.

`run.py --artifact ARTIFACT --results RESULTS` runs the original, unchanged
`rrt/bench/fourcans-rsx/bench/benchmark.mjs` with the HRRT artifact and manifest.
Pass original workload flags after those two arguments. It preserves the original
limits, submissions, rounds, certification checks, work counts and empty-tail
checks; no workload is reimplemented in this experiment.
