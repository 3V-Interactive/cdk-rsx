# HRRT heap-only experiment

User explicitly requests HRRT as ordinary Rust heap machinery with no persistence.
Work in this isolated experiment only; main production SDK stays unchanged.
Do not use Store, persistent/native retained collections, ownership graphs,
contracts, persistence codecs, stable memory, root memory macros or upgrades.
Use ordinary Rust containers/values/references and native allocation. SDK transport,
Candid, timers and executor may be reused; no Store initialization or access.
Root here means ordinary canister-local transient application composition only.
Preserve original RRT observable execution, workflow/reducer behavior, wire contracts,
batching, scheduling/fairness, budgets, replay/certification and recovery within the
current binary. State loss on reinstall/upgrade is intentional and must be stated.
Do not skip work to win a benchmark. JSON stays the source for generated workflows.
Native tests and actual IC tests/benchmarks remain distinct. Include all normal
Rust allocation/drop costs in complete-call instruction measurements.

Two workers share this worktree: reactor worker owns hrrt-reactor; takt worker owns
hrrt-takt. Root owns workspace, hrrt-common, Rechain, generator/app/bench integration.
Coordinate interfaces before modifying another owner's files. No nested agents.
Keep brief notes in hrrt/notes-<lane>.md with friction, omissions and decisions.
Use pinned compiler through ../ver1/tools/env.sh and both checksum/content freshness
controls. One explicit owner per Cargo target; communicate leases and do not queue
on a live target. Native artifacts and run evidence live outside this checkout,
in the main repository's rrt/tmp/hrrt/. Freeze source before measured IC builds.
