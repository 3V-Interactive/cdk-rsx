# HRRT: experimental heap-only RRT

HRRT implements Reactor, Rechain and Takt with ordinary Rust values, containers
and shared immutable `Rc` payloads. Its canisters do not initialize Store, stable
memory, retained collections, a persistence graph or retained-memory startup.
State survives ordinary successful calls. **Upgrades are unsupported and discard
heap state; reinstall initializes a fresh application.** Archive fleets and the
Rechain Reader are not implemented; archive policies are explicitly rejected.

Internal peer messages, private Reactor/timer self-calls, workflow coordination,
replay identity payloads and canonical blocks use the shared published
`ic-wire = 0.4.4` codec. There is no old Candid protocol reader or fallback.
Public application actor APIs and external participant/management interfaces
remain Candid. Reactor shares the same Wire contract as current RRT; direct
Motoko/Candid peer interoperability is not claimed.

`crates/` contains the heap SDK, admission bounds, Reactor, Rechain, Takt and JSON
generator. `bench/fourcans/` retains the seven original JSON graphs and runs the
shared RRT harness with a separately selected heap artifact. Chat source is also
ported; the current Wire performance qualification covers **heavy Fourcans8
only**, not Chat, upgrades or archive deployment.

The standard performance recipe explicitly enables `--features codec-locality`.
It uses the qualified 32 KiB ordinary System-backed codec pool with normal
free/realloc, bounded fallback and escaping ownership. It reserves no persistent
arena and never resets live allocations. Cargo's featureless configuration uses
System directly; it is not the selected measured configuration. Canonical block
outputs allocate directly on the general heap. Complete returning-entry counters
include normal allocation/drop and IC memory-tracking costs.

See [Fourcans build/run instructions](bench/fourcans/README.md) and the
[current Wire qualification](notes-icwire.md). The builder preserves ordinary
Wasm startup and appends only fresh Candid metadata. Do not use the persistent
`prepare` transformer for HRRT. Native checks use the pinned compiler and both
Cargo freshness controls:

```sh
source ver1/tools/env.sh
export CARGO_TARGET_DIR=/absolute/exclusively-leased-target
cargo test --manifest-path hrrt/Cargo.toml --locked --offline
```

Historical Candid-phase implementation/profiling notes remain labeled in
`notes-root.md`, `notes-reactor.md`, `notes-takt.md` and `notes-admission.md`.
They are historical controls, not current codec or interoperability contracts.
Build artifacts and raw runs live outside the checkout in `rrt/tmp/hrrt/`.
