# A Persistence Store for Modular Rust Canisters

The current whitepaper is **[kernel architecture, implementation and qualification](ver1/design/kernel.md)**.

For application authoring, read [memory folders, root setup and upgrades](convention.md).
For the intended code structure and its goals, read
[application memory layout and goals](ver1/design/memory-layout-and-goals.md).

The public Rust API is `Store`, with `store` used in application code. The paper
uses “kernel” for the underlying memory machinery; its filename stays `kernel.md`.

It describes one marked actor root over retained wasm64 and stable64 memory,
cdk-rsx as the wasm64-only SDK, generated lifecycle hooks, typed root upgrades completed inside IC installation,
automatic lifetimes for root-owned objects, and build-time recursive contracts.
It also covers pluggable collections, automatic allocation groups, separate
key/value storage, qualification results and remaining performance tradeoffs.

Start with [root initialization and upgrade](ver1/design/kernel.md#43-upgrade-sequence),
[saved root signatures and upgrade rejection](ver1/design/kernel.md#44-persisted-root-signature-and-upgrade-rejection),
[the root as actor body](ver1/design/kernel.md#114-the-root-memory-module-is-the-actor-body),
and [qualification](ver1/design/kernel.md#15-qualification-and-remaining-work).

The canonical paper and implementation live together under `ver1/` so there is
one current specification. The [earlier Draft 2](ver1/design/research/kernel-draft2.md)
is retained as historical research, not current implementation claims.

The current authoring model separates persistent ownership from startup-bound
services: opaque child handles, shared dependencies and typed execution views.
Services declare `memory: Memory<Mem::State>`; generated bindings accept the opaque
attachment and lend scoped memory access without storage reads during binding.
Generated fixed-object field methods access compiled byte ranges and provide
narrow scalar setters while preserving module privacy. Format 7 combines these
layouts with compact sequence links, live-start allocation authority and shared
borrowed reads. Variable records and reference-bearing updates keep their needed
framing/accounting. Earlier prototype formats are rejected without adapters.
Scoped Map views also expose ordered ranges and forward cursors, including
key-only traversal. They keep application methods independent of Store arguments
and reject continued traversal after mutation of the same map.
See [composition](ver1/design/kernel.md#111-application-composition) and
[application conventions](convention.md).

Actor roots are declarative: attachments, constructor/upgrade composition and
startup wiring. Domain modules own their operations and lifecycle tests.

The current internal byte-store design remains replaceable. See the
[next architecture experiments](research/2026-10-16-next-store-experiments.md)
for alternatives being measured while preserving the application model.

The [typed Store implementation record](research/2026-10-16-rooted-typed-store.md)
links format-7 code review, actual IC qualification and the measured tradeoffs.
