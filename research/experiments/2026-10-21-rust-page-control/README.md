# Rust page-access control

21 October 2026. Read the [whitepaper](whitepaper.md) for the cost model,
measured controls, counterexamples and design consequences. Four independent
wasm64 worktrees tested raw endpoints, global allocation policies, standard
collection allocators and RSX runtime changes. Fresh reviewers added rollback
and copy-boundary experiments; an additional collection curve tests how many
lookups per call are needed before locality helps in these workloads.

The [evidence manifest](evidence/manifest.json) indexes retained traces, exact
sources/build identities, complete matrices, rejected captures and review notes.
Validate the packets without building or calling a canister:

```sh
python3 research/experiments/2026-10-21-rust-page-control/verify.py
```

The [trace auditor](audit-traces.py) also accepts extracted raw trace files or
folders. The selected runtime is recorded by executable hash; source catalog
matching is separate from full build provenance. First calls, subsequent physical
calls, loops, query-cache avoidance and protocol differences remain explicit.

Raw probes are experimental standalone Rust, not a prepared SDK replacement.
Candidate runtime patches remain isolated and have focused lifecycle evidence;
this study does not qualify complete RRT workloads or integrate them into MAIN.
Current application instructions remain in [building](../../../docs/building.md),
[runtime memory](../../../docs/runtime-memory.md) and
[profiling](../../../docs/profiling.md). Scratch worktrees and large build
artifacts remain ignored under `playground/rust-page-control-20261021/`.
