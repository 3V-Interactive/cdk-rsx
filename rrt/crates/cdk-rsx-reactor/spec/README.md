# Source Reactor protocol models

These are unchanged protocol models from `reactor` commit
`be86e32e6638a2eee7439dfd4a889b654ac651ee`. The source package declares
See the repository licensing terms and the source provenance in ../UPSTREAM.md.

Run with caches and output inside this repository:

```sh
source tools/env.sh
REACTOR_TLC_CACHE="$TMPDIR/rrt-tlc-cache" python3 rrt/crates/cdk-rsx-reactor/spec/check.py \
  --output rrt/research/qualification/reactor-models
```

Six finite positive cases check safety/conditional progress; ten deliberately
broken configurations must produce their named invariant failures. They are
protocol design evidence, not a refinement proof of the Rust Store, scheduler,
IC cancellation or upgrade implementation. In particular, hypothetical storage
bounds and callback models do not establish the concrete SDK's actual occupancy.
Native and PocketIC tests provide separate implementation evidence.
