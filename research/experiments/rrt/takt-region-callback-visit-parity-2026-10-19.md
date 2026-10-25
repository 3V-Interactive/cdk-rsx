# Region access safety and callback visit parity

Source comparison only; no runtime change, build or execution. A universal
post-definition compare-and-swap against the previously loaded visit is not
part of the inspected Motoko or selected Rust behavior. It is not required to
keep region access memory-safe under a correctly enforced no-GC outer frame.
Adding it would introduce an acceptance condition that needs a separate
behavioral justification.

The Motoko source is `/srv/shared/code/takt` at
`b7d4291088472309775676a0e7ffaa1da9ce421d`; both inspected files matched Git.
`src/memory/v1.mo:185` declares a mutable node record, including `step`, `data`,
`visit`, `phase` and `task`. `src/Engine.mo:490` passes the captured node and
execution through `processNode`. Wait/pass/choice/join callbacks produce values
that are immediately applied to those same mutable records (`498`, `510–523`).
The local task path likewise runs the handler, saves its outcome and consumes
it (`589–598`). `advanceVia` changes the captured node and increments its visit
directly (`310–321`); these paths do not universally revalidate an old visit
after every definition callback.

The Rust comparison is `50e9e6cd8d1c146d67d054a359b5deaba50f9507`, the shared
region experiment's base. In `rrt/crates/cdk-rsx-takt/src/engine.rs`,
`node_entry` returns a staged owned head plus `(map,key)` (`140–147`). The
interpreter invokes `def.step` with detached owned input (`1080–1088`) and later
publishes through `replace_node` (`1263`). That helper replaces the current
value at the captured map key (`501–507`), without comparing the saved visit.
Rust's staged head is therefore not Motoko's shared mutable record; this source
comparison does not establish their behavior under every possible reentry.

Existing identity checks remain necessary at their original admission points.
Rust rejects a stale queued `Work.visit` before processing (`951–964`), resolves
the current visit and permitted definition/operation key for callbacks
(`1528–1570`), then checks reply key, attempt, prior resolution and phase
(`1609–1632`). Motoko similarly validates the addressed visit and task identity
in `capture` (`608–630`) and the queued registration/address in
`receiveExternal` (`695–710`). Removing a newly added publication CAS does not
authorize removing those established checks.

The region's physical proof is separate: establish the complete compiled
catalog at admission; keep the owning region valid; retain only same-region
initialized links; exclude collection while outer/nested callbacks may hold
staged local values; close every backing loan before callbacks or growth; and
resolve the current collection path before publication, with dynamic local
generation/liveness checks at its proper boundary. None of these facts requires
the domain visit number to remain unchanged. A generation check alone also
does not make an unswept local word public lookup authority. Initial raw
collection access stays explicitly unsafe, module-private infrastructure;
ordinary application APIs must not expose those handles.

No admissible failing reentry trace or separate pre-existing logical bug was
established here. Preserve the original callback/admission policy while
qualifying the new representation; investigate any discovered semantic
difference separately from the memory-safety proof.

Exact source SHA-256 pins:

| Revision | File | SHA-256 |
|---|---|---|
| Motoko `b7d42910` | `src/Engine.mo` | `1b86aa44161a4e8cabaed3b51e84d28a6e009d8569ac841bd4ba465563711209` |
| Motoko `b7d42910` | `src/memory/v1.mo` | `7edab252746e89bb21ea936c3f866782b05b8e3e5e73d1f2b348cb5d8736bbcb` |
| Rust `50e9e6cd` | `rrt/crates/cdk-rsx-takt/src/engine.rs` | `8afa1d2c810614b56834418ad1cd2469b4b2301fcd5b2484f7fa459d530fbe9d` |

This refines the [region access review](takt-region-ic-access-review-2026-10-19.md).
