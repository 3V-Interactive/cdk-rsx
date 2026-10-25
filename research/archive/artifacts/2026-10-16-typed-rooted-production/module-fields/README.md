# Complete rooted module field benchmark

This evidence folder holds the matched old/new application benchmark for the
production typed module layout. Unlike a naked Store microprobe, each measured
call includes generated root access, owner-private module memory, two clients
sharing one startup-injected service, and normal scope finalization.

Workloads and counter intervals are described in
[`bench/module-fields/README.md`](../../../../bench/module-fields/README.md).
Each of five workloads runs 1, 32 and 1,024 client pairs in retained and stable
placement, with three independent installs: **90 verified samples per cohort**.
Each pair contains two field operations. Every measured call restores the same
fresh installed snapshot. The runner verifies all scalar fields, the Cell and
the complete Deque after the call; no verification query occurs between restore
and measurement. The constructor additionally verifies actual child/collection
storage placement.

## Inputs and commands

The baseline runtime/Store comes exclusively from
`../before/final-source.tar.gz`, extracted to
`ver1/tmp/typed-rooted-baseline/`. `baseline-app/` is the complete added benchmark
application copied into that tree. The before archive excludes README files;
three compile-time documentation includes (`cdk-rsx`, `cdk-rsx-macros`,
`cdk-rsx-management`) are supplied separately and recorded with the source
manifest. No runtime source comes from the concurrent production implementation.
The baseline workspace adds only this app's member and lock entry.

`baseline/` and `final/` hold prepared wasm64 artifacts, generated Candid,
inspection output and toolchain identification. `baseline.json` and `final.json`
hold raw PocketIC results, module hashes, runner hash, server hash, instructions,
verified state and memory capacities. `baseline-source-manifest.json` and
`final-source-manifest.json` record the app, build, runner and supplemental
documentation inputs. The final production runtime and app are frozen together
in `../source-frozen.tar.gz`, with hashes in `../source-frozen.json`. The before
runtime source archive and its hashes remain in the parent qualification evidence
directory. `results.md` contains median body/loop tables and footprint comparison.

The production app differs intentionally at scalar assignment: baseline uses
`self.memory.edit(...)`; final uses `self.memory.set_counter(value)`. The stored
logical fields, values, clients, root topology, endpoint loops and verification
remain the same. This compares the normal application API before and after its
improvement, not identical instruction sequences or identical on-disk formats.

All commands use the repository compiler and keep targets/caches inside it:

```sh
source ver1/tools/env.sh
bash bench/module-fields/build.sh \
  "$PWD/ver1/tmp/typed-rooted-baseline" \
  "$PWD/research/artifacts/2026-10-16-typed-rooted-production/module-fields/baseline" \
  "$PWD/ver1/tmp/typed-rooted-baseline-target"
CARGO_TARGET_DIR="$PWD/ver1/tmp/typed-module-fields-runner-target" cargo build \
  --manifest-path research/artifacts/2026-10-16-typed-rooted-production/module-fields/runner/Cargo.toml \
  --release --locked
ver1/tmp/typed-module-fields-runner-target/x86_64-unknown-linux-gnu/release/rooted-module-fields-runner \
  baseline \
  research/artifacts/2026-10-16-typed-rooted-production/module-fields/baseline \
  research/artifacts/2026-10-16-typed-rooted-production/module-fields/baseline.json \
  ver1/tmp/pocketic16/pocket-ic
```

The final run uses the same runner/server and `final` artifact/output paths after
production source freezes. Frozen baseline source is evidence, not a supported
second implementation or a production compatibility mode.
