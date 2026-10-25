# Heap-only HRRT experiment

> Historical Candid-phase port/profiling notes. Current Wire contracts, selected
> features and qualified heavy results are in [notes-icwire.md](notes-icwire.md).

The user requested a separately measured RRT implementation with ordinary Rust
heap data and no persistence. Worktree base: `7bb84623`; production is unchanged.

* No Store, native retained collections, resource graph, persistence schemas,
  stable memory or KEEP startup in the canister dependency graph.
* SDK transport/macros/executor/timers are reused; the transport fork removes its
  Store dependency and uses Rust allocation. This deliberately starts with the
  ordinary allocator. Complete endpoint/callback/timer counters must include its
  allocation and Candid costs, including tracking-region faults.
* Reactor queues/publications share immutable `Rc<[u8]>`; Takt uses heap
  execution/node records and shared immutable data. Rechain records canonical
  bytes in ordinary vectors and uses a heap replay index.
* The app retains the original JSON graphs, wire types, batch limits, settings,
  scheduling and benchmark completion checks. Internal codecs were replaced by
  Wire in the current branch; public application actor interfaces remain Candid.
  Reinstall initializes a fresh application; upgrades are unsupported and discard
  heap state; in-process transport/replay/uncertainty remain required.
* Rechain's archive fleet and Reader are not ported in the first workload. The
  constructor explicitly rejects archives instead of accepting a fake policy.
  Maintenance reconciliation returns NotPending when the controller is running
  and no creation exists. These workloads have archives disabled.

Native tests are preliminary correctness evidence, not IC performance evidence.
The prior best Candid heap runtime at `070c67b0` has matched heavy Fourcans8 IC
measurements. The current Wire conversion starts from that source and requires a
fresh heavy run; see `notes-icwire.md`.
