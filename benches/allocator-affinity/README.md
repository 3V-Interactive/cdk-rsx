# Nyxus allocation-priority fixture

One fixed allocator policy serves two fresh canisters on the same exact artifact:
default priority128 without scope entry, and explicit hot0/read-mostly255 around
Nyxus allocation work. Seed, clone and churn receive placement intent as arguments;
the fixture stores no hint mode. Ordinary Global buffers retain their own unchanged
placement. This is a measurement fixture, not an automatic application policy.

Build with canonical `cdk-rsx/tools/build-app.py`, a fresh output directory and
`--debug-artifacts --offline --locked`. Run
`node benches/allocator-affinity/run.mjs --out=NEW_DIR --pocket-ic=PIN --artifact=STEM`.
The runner owns one server/instance, checks every reply/state, and preserves all
read, query, mixed write, allocation/realloc/free pressure, clone, churn and
post-KEEP work. Two actual scoped-priority traps and two exact-artifact KEEP
checks verify rollback, registered Global cache drain, retained data and refill.

Read32/mixed32 profiles require complete reconciled ledgers and page/stack detail.
Read reference/profile pairs preserve state; mixed pairs are adjacent mutating
calls, so their observed delta is not a strict same-state observer proof. Full
pressure counters remain measured without a pressure stack-origin claim. Query
dirty unions are unavailable when server tracking is false. Host latency includes
PocketIC HTTP overhead and concurrent machine work. Full no-hint RRT/Heavy16
instruction, latency, memory and recovery qualification remains separate.

## Scratch lifecycle rehearsal

Run the independent [scratch scenario](scratch-lifecycle.mjs) from the
repository root. Use the pinned compiler, a private Cargo home and target,
the fixture and SDK's locked offline dependencies, Node 24, the matching
`cdk-rsx` CLI and the [CI PocketIC pin](../ci/config.json). Install the
[local host dependencies](../../docs/testing.md#prepare-the-environment)
before running it.

```sh
source tools/env.sh
node benches/allocator-affinity/scratch-lifecycle.mjs \
  tmp/affinity-scratch-64 "$POCKET_IC_BIN" wasm64-unknown-unknown
```

Give each run a fresh destination outside the fixture. The optional target
defaults to wasm64. For wasm32 use `wasm32-unknown-unknown` with that target's
standard library dependencies. Keep the build paths fixed within a run.

The runner builds and archives a local `scratch-lifecycle` baseline, installs
it on two application subnets, populates both Nyxus maps and the transient
cache on the tested canister, and checks cold and repeated scratch loans.
It exercises actual page handoff, a business refusal, a trap, cross-subnet
echo retries, another update during suspension, a timer and a callback.
The host compares the original Wire retry and reply bytes after suspension.

Only after populating V1 does the runner build two successor configurations
from the same frozen sources. The `scratch-reject` image intentionally traps
after reopening the root and writing retained data. The `scratch-v2` image
changes the transient byte cap and reopens the unchanged owner declarations.
The runner checks compiler preflight, pause and resume, rollback, automatic
dispatch reopening, retained values and addresses, fresh writes and the
original generated clients. Build artifacts, logs and `result.json` stay in
the private destination. This scenario checks correctness. The default
fixture and placement measurements above retain their original workload.
