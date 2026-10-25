# Application testing

Use native Actor read/with scopes for domain behavior and module ownership tests.
Returned errors do not simulate IC rollback; use an explicit host snapshot or
actual PocketIC for traps, callbacks and installation. Build deployable Wasm with
the canonical builder, including fresh Wire metadata and guarded root startup.

Public/peer requests use bounded Wire argument tuples; responses are their
declared type. Zero arguments encode (), one encodes (value,), and multiple
arguments encode their tuple. Use the generated limits and DTOs; Candid is only
for fixed external protocols that require it. Reuse PocketIC/pic-js transport and
the SDK's Wire adapter rather than writing a new client.

The pinned tracing server exposes whole-execution instructions and aligned 64-KiB
accessed/dirty ranges. For the shared server, API is 127.0.0.1:42653 and viewer is
http://127.0.0.1:8090/. Never delete another run's instance or clear shared traces.
Each run owns its instances and exports compact evidence before disposal.

Populate earlier, warm once before a measured sequence, and report complete
replicated execution instructions separately from body counters and cycles.
Include callback/maintenance tails and exact work; observer query costs are not
replicated work. Grown Wasm capacity is not live memory or RSS. See
[measurement boundaries](../../../benchmarks/measurement.md) and [RRT tooling](../../../../../rrt/tools).
