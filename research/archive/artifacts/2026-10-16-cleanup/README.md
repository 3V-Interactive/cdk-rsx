# Temporary build cleanup — 2026-10-16

Removed **18.26 GiB** of reproducible RSX build artifacts. Free space increased from approximately **5.04 GiB to 23.18 GiB**, while the new profiling build continued in its separate target directory. Exact paths and allocated byte counts are in [cleanup.json](cleanup.json).

Removed:

- Five abandoned `research/experiments/next/` Cargo target directories; experiment source and reports remain.
- Native debug build cache and incremental cache in `ver1/target/`.
- Obsolete wasm32 target cache.
- Two stale `/tmp/icrustmem-*-check.rmeta` compiler outputs.

The repository has only its main registered Git worktree; there were no additional registered worktrees to remove. Before deletion, candidates were checked against tracked files and active compiler targets. Active profiling builds used `bench/target`, which was preserved. Benchmark results, provenance, source, current profiling artifacts, `bench/tmp`, and the PocketIC 16 executable were preserved.

A bounded `/tmp` audit found substantial older IC state directories. Inspected compressed Wasms were Takt fourcans/Reactor/Rechain test canisters dated October 11, identified by their exported methods and the exact string `Five benchmark actions, committed once` from `takt/examples/reactor/fourcans/rechain/lib.mo`. They were not established as leftovers of this RSX task and were preserved, as were unrelated Astra and Mana directories. No running PocketIC server was observed during this audit; process file-descriptor inspection was incomplete for processes owned by other users.
