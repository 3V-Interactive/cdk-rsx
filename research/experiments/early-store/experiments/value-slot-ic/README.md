# ValueSlot actual IC lifecycle qualification

All ten focused checks passed on PocketIC 16 with the combined SDK source at
`8efd07be36f47c0da408f5ffa4b368ff047da92f`. Its SDK compiled inputs are identical to
`3a2c1606`; no production crate, build tool or compiler-profile change is made by
this fixture. The fixture uses ordinary generated endpoints, one declarative
root and an opaque Probe memory module. It is not a throughput benchmark.

The three binaries were built by the full canonical builder, including native
`root::candid()` extraction, complete contracts, ordinary wasm64 profile and
final-artifact checks. A 317-file content guard captures SDK/tool/fixture sources
before all three builds and checks them after each. External Cargo versions are
pinned by lockfiles; their source is not copied into that guard.

| Revision | Prepared Wasm SHA-256 | Build wall time |
| --- | --- | ---: |
| V1 | `c8a81e457f23cb3ada85660cfcd8c8cc598c31bd9c225b2f768385bd3ebbcf70` | 24.970s |
| Changed binary, same memory | `f73a7129093745c619bba2527bc2399ebb8a616d478cd933c488123890169e49` | 18.391s |
| Same-size incompatible nested scalar | `b5f5b7bfd1140c79244d077a4a5804415b5eb8e057f2c7b92f7d6882a6c62e85` | 18.504s |

All three freshly generated DIDs are byte-identical, SHA-256
`33e6c856f8420f1fb22410f8ebadef7ba02efbc3f9e792308dd7fab5f8c31fc9`.
The runner checks every canonical six-file completion set before installation.
It uses the pinned PocketIC binary with SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.

The actual IC run completed in **5.339s** and checked:

1. A 112-byte native Document slot fits `ValueSlot<Document,128>`. Its external
   4-KiB ByteSlot payload and two copies of one owning Cell survive two saved
   Document aliases. Exact child inbound counts are four; the independent 64-KiB
   array uses a 32-byte Cell-fallback slot with two owning aliases.
2. Removing one alias changes those counts to two and one. Detaching the final
   aliases and reattaching them inside the same Write preserves values/identity.
3. A reference-free scalar ValueSlot replacement persists through the selected
   static Cell mutation path.
4. A normal endpoint traps after `root::with` has completed publication and
   finalization. Inline bytes, fallback data, aliases, identities, scalar and IC
   memory size all return to the previous committed values.
5. KEEP into a different binary preserves that state and supports another write.
6. A separately installable negative binary changes only the Document's nested
   `u64` counter to `i64`, with identical measured slot sizes. KEEP rejects with
   `SchemaMismatch`; state and the previous module hash remain exact.
7. A second KEEP returns to the first binary, again preserving state and writes.
8. Removing the last aliases makes transient copies stale after finalization;
   six one-unit maintenance calls drain the remaining old graph.
9. Three batches of 32 retired 64-KiB fallback payloads each drain in exactly
   160 calls of `root::reclaim(1)`. Every call reports at most one work unit and
   the queue finishes empty. Explicit root maintenance bypasses the normal
   update's automatic eight-unit prepass.
10. Reusing freed slots admits fresh aliases while both old transient copies
    continue to reject.

The transient stale copies deliberately do not own persistent edges and reset
with ordinary Rust startup. All saved copies are visited by the ordinary owning
reference machinery. The batch-disposal operation is bounded trusted fixture
infrastructure inside Probe, not a new application API or persistence mechanism.

The focused native test also passes. It runs three identical churn rounds and
checks stable live-resource and warmed allocated-block counts. The first round
may allocate persistent allocator/index controls, so block equality begins after
that warm round. Unoptimized copies of the 64-KiB array require a 16-MiB native
test-thread stack; the actual Wasm build retains the ordinary **1-MiB** stack.
The native test's final compilation took 2.92s and execution 0.17s; the actual IC
run supplies the rollback/KEEP evidence. Unchanged broad SDK tests were not rerun.

```sh
source ver1/tools/env.sh
CARGO_TARGET_DIR=/absolute/exclusive/native-target CARGO_BUILD_JOBS=16 \
  RUST_MIN_STACK=16777216 cargo test \
    --manifest-path ver1/research/experiments/value-slot-ic/canister/Cargo.toml \
    --locked --offline --lib

python3 ver1/research/experiments/value-slot-ic/build.py \
  --out /absolute/results --target /absolute/exclusive/canonical-target
node ver1/research/experiments/value-slot-ic/run.mjs /absolute/results \
  /absolute/tool-repository
```

`TOOL_REPOSITORY` supplies the already installed Chat benchmark's typed JS client,
session helper and pinned PocketIC binary. The runner pins the actual helper and
server bytes. The canonical build target is released before the IC runner starts;
the runner does not invoke Cargo.

`evidence.tar.gz` contains all three actual artifact sets, canonical logs,
generated bindings, the unchanged-source snapshot, build and IC receipts, and
the exact runner. `receipt.json` hashes every archive member. The fixture's
source and Cargo lock are tracked beside it. Existing ranked-edge format
rejection and ordinary 1.1-MB payload controls remain qualified by their original
receipts; this focused run does not repeat or claim to supersede those cases.
