# Working on Ashroot

Read the [SDK instructions](../../../AGENTS.md), this [crate guide](README.md)
and [Ashroot conventions](docs/convention.md). Ashroot is an
optional CDK crate above the existing SDK collections; other SDK users acquire
no dependency or runtime hooks. Do not edit the neighboring Motoko Ashroot.

Research and review precede implementation. Keep the requested design research
and review findings under repository-root `research/experiments/ashroot/`, living
usage under `cdk-rsx/ver1/crates/cdk-rsx-ashroot/docs/`, and runnable examples beside this crate.
Record rejected approaches and remaining limits honestly. Do not substitute an unrestricted wrapper for enforced integrity.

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

Use the CDK workspace manifest and lockfile; keep standalone authoring check
scripts in repository-root `tests/tools/` and run output under `tests/tmp/`.
Root owns workspace manifests/lockfiles, integration and build targets. Review agents
own only their assigned documents or source files. Use at most five active team
members including root; do not spawn nested agents.
