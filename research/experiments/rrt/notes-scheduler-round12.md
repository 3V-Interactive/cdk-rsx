# Round 12: derived Takt scheduling indexes

Base: `8836ac6e`. Worktree: `perf-round12-scheduler`. Neighboring Motoko sources
were read only. This candidate has no full-workload performance claim yet.

`Engine::recover` already discarded the saved ready/native/coordinated Deques
and wake Map, rebuilding them from execution status, node phases, original
requests, absolute wake keys and terminal expiry. Ordinary execution still
maintained those duplicate Store collections on each interpreter turn and
attempt timeout. The candidate removes their persisted fields and operations.

Each bound Engine owns a private `OnceCell<RefCell<Indexes>>`. The initial
readiness/operation reconstructs indexes once from bounded saved state; normal
access borrows the initialized cell without Store lookup, a runtime registry,
reference counting, or independent cache cleanup. `Engine::new` constructs this
transient state; all RRT authoring call sites use that constructor. Exactly one
Engine binds each concrete live memory, following the existing lifetime rule.
An Engine's drop releases its indexes. Different migration source/target
memories own independent indexes even while retaining one operation namespace.

The ordinary FIFO lanes, lane preference, due-deadline priority, 32-command
rotation and shared 500M cooperative budget are unchanged. Native physical call
identities/permits, logical capacity, saved exact request bytes, replay deadlines
and uncertainty rules are unchanged. Recovery keeps graph-version/signature
checks, reconciles vanished native handlers and restores external addresses
before driver registration. Typed migration writes complete saved nodes and
expiry; it no longer writes duplicate indexes. This is a fresh V1 prototype
representation; no schema migration or old reader was added.

The selected RRT still queues newly prepared coordinated calls. The historical
coordinated-admission component reduced an older Wire workload by about 1.4%,
but its later combined RRT measurement regressed completion time and was not
selected. This candidate does not reintroduce that registration/type-erasure
path or claim it exists in the control.

Focused checks use pinned `ver1/tools/env.sh`, locked/offline metadata, content
fingerprints and the exclusively leased native target
`rrt/tmp/perf-round2/targets/contract-pair`. The Takt suite passes 71 tests,
including three new cases for restored FIFO lanes without re-preparation,
cold reply/deadline cancellation before readiness, and independent same-Runtime
source/target queues/wakes. Existing tests cover absolute waits across reopen,
retry bytes/identity, unresolved addresses, pending physical handlers, changed
graphs, result expiry and typed migration. Logs and metadata are outside the
worktree under `rrt/tmp/perf-round12/scheduler/`.

A due absolute Wait has saved phase `Waiting`, no wake key and queued work
until the next interpreter turn consumes its continuation. Both lazy index
restoration and explicit recovery preserve that runnable phase. A new reopen
test covers the boundary with and without `recover`; the prior explicit
reconstruction omitted it. No deadline or handler is repeated.

IC source review found no blocker: ordinary recovery precedes driver
registration, KEEP restores the timer from saved work, and timeout does not
release physical callbacks. Actual Wasm queue-pop rollback, immediate retry before reconstruction,
same-artifact KEEP and restored timer completion now pass on the pinned server.
Complete matched Heavy16 uses 14.04% fewer instructions with identical work;
[the independent report](../../research/experiments/2026-10-20-compute-reset/scheduler-review.md)
records throughput, latency, memory and exact receipts. A native Store-image
rollback alone would not establish rollback of transient Rust queue mutation.
