# HRRT: heap-only RRT experiment

An isolated alternative implementation of Reactor, Rechain and Takt using
ordinary Rust values, containers and `Rc` sharing. There is no Store, persistent
resource graph, retained collection, stable memory or persistence startup in its
canisters. The production SDK and RRT remain separate and unchanged.

State survives ordinary successful calls. Upgrades are unsupported and discard
the application; reinstall starts fresh. The first Rechain port supports the
matched workloads with archives disabled and explicitly rejects archive policies.
The archive fleet and Reader are not implemented here.

`crates/` contains the transport SDK, shared admission sizes, Reactor, Rechain,
Takt and its JSON generator. `bench/fourcans/` runs the original seven JSON graphs
and exposes the same Candid service as persistent RRT. Its runner calls the
original benchmark harness with a separately selected heap artifact.

For native checks, source `../ver1/tools/env.sh` from this directory, choose an
exclusive external `CARGO_TARGET_DIR`, then run `cargo test --locked --offline`.
The SDK transport retains the original executor, timer and Candid machinery;
normal allocation and destruction are part of the experiment's measured costs.

The Fourcans build and run commands are in [its README](bench/fourcans/README.md).
The build preserves ordinary Wasm startup and appends only freshly generated
Candid metadata. Do not use the persistent `prepare` transformer for HRRT.
Complete endpoint, timer and callback instructions use the existing unchanged
observer tool; ordinary runs determine latency and rounds. Logical Wasm memory
size is neither live payload nor resident RAM.

Source decisions and test coverage are recorded in `notes-root.md`,
`notes-reactor.md` and `notes-takt.md`. Benchmark outputs are kept outside this
worktree in the main repository's gitignored `rrt/tmp/hrrt/` directory.
