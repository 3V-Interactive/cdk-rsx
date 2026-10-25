# Upstream Map point/search control

Isolated research fixture using unmodified, pinned `ic-cdk 0.20.3` and
`ic-stable-structures 0.7.2`. Both direct and default MemoryManager canisters
are wasm32 because the released upstream selects real IC stable memory there.
This is an intentional upstream control, not a second RSX runtime.

`common/endpoints.rs` adapts the existing read-only sibling `cdk-rs-bench`
fixture. `common/search.rs` adds public range, keys_range and lazy-entry
predicate-find operations. The host preserves the current RSX point catalog
and output verification, changing repository-path resolution, provenance and
timer descriptions for upstream. Find reads only the matching value, an
explicit difference from the RSX pair cursor.

Build, then measure into a new directory:

```sh
bash research/experiments/upstream-map-points/build.sh
python3 research/experiments/upstream-map-points/run-points.py \
  research/artifacts/2026-10-16-upstream-map-points/jobs.json \
  bench/target/x86_64-unknown-linux-gnu/release/upstream-map-points-runner \
  research/artifacts/NEW-UPSTREAM-RUN --jobs 2
```

The recorded jobs file selects frozen artifacts; point it at newly built
artifacts to benchmark a rebuild. Results include both endpoint-body and inner
instructions, IC committed memory capacities, exact outputs and source hashes.
No Candid encode/decode or host snapshot work lies inside the timed intervals.
See [the research report](../../2026-10-16-upstream-map-comparison.md).
