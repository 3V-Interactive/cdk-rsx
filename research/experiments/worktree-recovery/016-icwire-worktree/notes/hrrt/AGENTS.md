# HRRT heap-only experiment

User explicitly requests HRRT as ordinary Rust heap machinery with no persistence.
Keep HRRT changes inside this experimental directory. Shared SDK components
remain dependencies; do not modify them as a side effect of heap work.
Do not use Store, persistent/native retained collections, ownership graphs,
contracts, persistence codecs, stable memory, root memory macros or upgrades.
Use ordinary Rust containers/values/references and native allocation. SDK transport,
Wire, public-interface Candid, timers and executor may be reused; no Store initialization or access.
Root here means ordinary canister-local transient application composition only.
Preserve original RRT observable execution, workflow/reducer behavior and protocol semantics,
batching, scheduling/fairness, budgets, replay/certification and recovery within the
current binary. Internal formats are Wire-only, with no old Candid reader.
Upgrades are unsupported and discard state; reinstall starts fresh. State loss
and missing archive/Reader support must be stated.
Do not skip work to win a benchmark. JSON stays the source for generated workflows.
Native tests and actual IC tests/benchmarks remain distinct. Include all normal
Rust allocation/drop costs in complete-call instruction measurements.

Coordinate changes to shared APIs and keep source decisions reviewable.
Keep brief notes in hrrt/notes-<lane>.md with friction, omissions and decisions.
Use pinned compiler through ../ver1/tools/env.sh and both checksum/content freshness
controls. One explicit owner per Cargo target; communicate leases and do not queue
on a live target. Native artifacts and run evidence live outside this checkout,
in the main repository's rrt/tmp/hrrt/. Freeze source before measured IC builds.
