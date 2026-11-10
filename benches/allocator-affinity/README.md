# Nyxus allocation-priority fixture

One fixed allocator policy serves two fresh canisters on the same exact artifact:
default priority128 without scope entry, and explicit hot0/read-mostly255 around
Nyxus allocation work. Seed, clone and churn receive placement intent as arguments;
the fixture stores no hint mode. Ordinary Global buffers retain their own unchanged
placement. This is a measurement fixture, not an automatic application policy.

Build with canonical `cdk-rsx/ver1/tools/build-app.py`, a fresh output directory and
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
