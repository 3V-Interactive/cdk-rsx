# RRT Heavy16 benchmark

Read the repository [instructions](../../AGENTS.md), SDK
[orchestration guide](../../docs/orchestration.md) and
[Takt authoring guide](../../cdk-rsx/ver1/crates/cdk-rsx-takt/docs/authoring.md).

This directory owns the Heavy16 application, host workload, exact-work verifier,
profiling/report tools and Motoko reference harness. Product libraries and their
crate-local tests belong in `cdk-rsx/ver1/crates`; standalone canister fixtures
and generic PocketIC helpers belong in `tests`.

Use the canonical SDK builder through `tools/build.py`. Source the repository's
`tools/env.sh` with an exclusive target/cache and fresh artifact/result paths.
Keep output in ignored `tmp/` directories. `tools/run.py` fixes the Heavy16
population, timing, topology, work and completion checks. Workflow JSON owns
generated code. Preserve durable state, saved retry bytes, fair scheduling,
bounded admission, uncertainty and logical/physical accounting.

Keep native tests, actual IC lifecycle qualification and measured performance
claims distinct. Source movement alone does not establish equal performance.
Wire is the default; explicit Tripwire builds require matching contracts across
all peers. Do not add old-byte fallback readers or alternate runtime copies.
