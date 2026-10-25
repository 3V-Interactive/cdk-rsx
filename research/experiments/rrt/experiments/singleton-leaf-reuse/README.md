# Singleton leaf replacement: tiny native screen

This isolated SDK trial is based on combined runtime `8efd07be` (same relevant
runtime as `3a2c1606`). It changes no persisted format, descriptor width, payload
layout or workflow definition. See [the trial report](../../singleton-leaf-reuse-2026-10-19.md)
for selection status and focused native safety evidence.

The executable constructs 16 native Cells before starting its timer. Each Cell
owns one or two aliases of one preexisting child, or two distinct children in
the fallback control. It then alternates the selected child using ordinary typed
`Cell::set`, validates every final value and exact inbound count, and disposes
all resources to zero. It reports native mutation time and Store accounting.
It omits creation of a new child on each transition, workflow/reducer/transport
machinery and IC metering. It is a kernel screen, not application throughput.

```sh
source ver1/tools/env.sh
export CARGO_BUILD_JOBS=16
export CARGO_TARGET_DIR="$PWD/rrt/tmp/target-singleton-leaf-reuse"
cargo build --release --locked \
  --manifest-path rrt/research/experiments/singleton-leaf-reuse/Cargo.toml -j16
"$CARGO_TARGET_DIR/$ICRUSTMEM_HOST_TARGET/release/singleton-leaf-reuse-probe" 16 8 1
```

For the matched control/candidate evidence, the same formatted probe source and
Cargo.lock were compiled against baseline SDK files and then the trial SDK files
in this one exclusive content-fresh target. Each binary was copied before the
next compilation; the two were run in alternating order for 11 pairs at eight
and 128 replacements per source. All source hashes remained fixed within each
build. Build wall time and benchmark execution time are reported separately.
The original unformatted smoke probe is retained only as development history;
the final comparison uses identical probe bytes for both binaries.
