# Working on Ashroot

Read the parent harness instructions, `README.md` and `docs/convention.md`. Ashroot is an optional
integrity library above the existing SDK collections; existing SDK users acquire
no dependency or runtime hooks. Do not edit the neighboring Motoko Ashroot.

Research and review precede implementation. Keep the requested design research
and review findings under `research/`, living usage under `docs/`, and runnable
aspirational examples beside the crate. Record rejected approaches and remaining
limits honestly. Do not substitute an unrestricted wrapper for enforced integrity.

Keep primary rows and derived indexes private. Every supported write, bulk write,
clear, relationship action and lifecycle operation must participate in its stated
contract. No persistent mutable-row escape or deferred repair on Drop. Expected
rejections happen before mutation; failures after mutation trap for IC rollback.
No undo journal, no scope or borrowed plan across await, and no external effects
inside integrity maintenance.

Migrations complete within one synchronous canister upgrade. DTS may carry that
execution across many rounds; it does not create application continuation
messages or reset the total upgrade budget. Do not add background migration
jobs, persisted progress cursors or application-wide migration-denial flags.
Optimize transfers, index construction and validation for the deployment's
complete upgrade budget. Keep public operation-work budgets separate from
compile-time schema cardinality; do not add fixed table/index arity caps.

Prefer a small statically composed API, bounded work and exact old/new index
deltas. Capture projection, comparator, relationship and migration interpretation
contracts explicitly. Preserve Nyxus and Hylix ownership differences. Measure
complete useful work and prepared Wasm size against equivalent handwritten code.

Root owns Cargo manifests/lockfiles, integration and build targets. Review agents
own only their assigned documents or source files. Use at most five active team
members including root; do not spawn nested agents.
