# CDK verification

Verification source lives here; product implementation stays in the SDK.
The priority is preserving running application memory and data through one
synchronous upgrade. Full collection behavior and Ashroot follow their memory
and ownership foundations.

Start with these guides:

| Need | Guide |
| --- | --- |
| How verification runs and how the code is organized | [Architecture and maintenance](docs/architecture.md) |
| Required guarantees and migration policy | [Memory integrity](docs/memory-integrity.md) |
| Current dependencies, checked contracts and remaining gaps | [Foundation map](docs/foundation.md) |
| Current batch, plan and reviewed source identities | [Batch 14](docs/parallel-batch14.md) |
| Cross-tool and downstream contract reuse | [Composition](docs/composition.md) |
| Giving app developers reusable SDK proofs and ICP execution rules | [Downstream app verification](docs/downstream-app-proofs.md) |
| Designing an app before Rust | [TLA+ kit](docs/workstreams/app-kit.md) and [nested owner invariants](docs/workstreams/owner-laws.md) |
| Comparing a reducer with its design | [Native graph](docs/workstreams/reducer-graph.md) and [installed PocketIC path](docs/workstreams/reducer-graph.md#compare-an-installed-path) |
| Checking ordered Map and Set operations | [Ranges, first keys and price priority](docs/workstreams/owner-collections.md#choose-the-best-crossing-order) |
| Reusing storage invariants | [Ordered pages](docs/workstreams/owner-ordered.md), [queues and receipt windows](docs/workstreams/owner-sequences.md) and [Ashroot relationships](docs/workstreams/owner-indexes.md) |
| Checking nested forks, signals, attempts and concurrent instances | [Composed workflow model](docs/workstreams/workflow-composed.md) |
| Checking multiple dispatches, resumed selectors and recovery | [Thunk and message boundaries](docs/workstreams/owner-turns.md) |
| Running a design and its implementation checks together | [Application proof workspaces and Settlement](../cdk-rsx/crates/cdk-rsx-cli/README.md#run-an-application-proof-workspace) |
| Rechecking SDK behavior with a downstream build | [Native SDK scenarios](docs/workstreams/downstream-contracts.md) |
| Proving safety across arbitrary finite model histories | [Application induction](docs/workstreams/induction.md) |
| Checking observed inputs, outputs and states against the proved relation | [Native and installed steps](docs/workstreams/step-check.md) |
| Checking each owner's invariant across other owners' steps and external effects | [Joint induction and recovery paths](docs/workstreams/induction.md#compose-owners-and-peer-effects) |
| Checking multi-canister protocols | [Delivery and callbacks](docs/workstreams/async-delivery.md) and [recovery after a lost reply](docs/workstreams/peer-recovery.md) |
| Checking cycle transfers across traps | [Attached cycles and installed comparison](docs/workstreams/ic-cycles.md) |
| Choosing IC rules for a design, including queries, upgrades and recovery | [IC platform models](docs/workstreams/ic-platform.md) |
| Modeling HTTP, management calls or sibling callbacks | [IC service models and PocketIC probes](docs/workstreams/ic-services.md) |
| Using optional token standards | [Payment retries](docs/workstreams/peer-payment.md), [ICRC-1/2](docs/workstreams/icrc-ledger.md) and [ICRC-3](docs/workstreams/icrc-history.md) |
| Confirmed implementation fixes | [Runtime-fix ledger](docs/runtime-fixes.md) |

Run `cdk-rsx model targets` to [choose a proof target](docs/workstreams/app-kit.md#choose-a-proof-target).
Use `cdk-rsx model export --target portable kit` for shared rules and
native comparisons. Select `ic` (the default) for canister execution,
delivery and installed comparisons. Each export writes the selected
models, examples and runners under `kit/verification/` in a fresh directory.
On `ic`, add [`--standard icrc`](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#choose-a-token-standard)
to include the ICRC models under `kit/verification/standards/icrc/`.

A passing result applies to its declared source, target, assumptions and bounds.
Native tests, installed IC tests and formal proofs retain distinct scopes.
Verification-tool test counts are not application correctness percentages.

## Organization

| Path | Keep in Git |
| --- | --- |
| `proofs/<component>/` | Active proof/specification source, controls and reproducible fixtures |
| `targets/<id>/` | Platform models, reviewed input hashes and examples such as the [IC kit](targets/ic/kit.toml) |
| `contracts/` | Versioned SDK scenario contracts, the CLI proof inventory, [target catalog](contracts/targets.toml) and consumer examples |
| `tools/` | Runners, source inventories, admission checks and pinned configurations |
| `../tests/verification/` | Unit tests for verification tools; these do not execute proofs |
| `docs/` | Active contracts, scope specifications and reproduction guidance |
| `../research/verification/` | [Dated audits, proposals and source reviews](../research/verification/README.md) |
| `tmp/` | Nothing: local translations, solver reports, receipts, caches and binaries |

Use existing component paths while their source correspondence is maintained.
Superseded callers that have no current runner or reproduction path belong in
Git history; keep their findings and original identities in the scope notes.
Cargo lockfiles and authored solver configurations are required reproduction
inputs. Generated proof reports and copied SDK snapshots are local output.

The integration owner provisions immutable verifier installations separately.
Component runners are read-only: they do not install, update or repair tools.
Kani requires the separately provisioned corrected installation described in
[Kani provenance](docs/workstreams/kani-provenance.md), without setup or fallback.
Keep its isolated environment separate from the production compiler and set
`RUSTUP_AUTO_INSTALL=0`. Use one owner per mutable cache/target; current Creusot
components share a target within a checkout, so run one producer there at a time.

## Checks and history

From the factory root:

```sh
python3 -B tests/verification/run.py discover -p 'test_*.py'
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

The root harness runs the generated startup witness with
`--task native:startup-admission`. Use `--suite proof-audit` for source checks
and `--suite verification` for the tooling tests. On a clean checkout with
the provisioned Kani installation, run `python3 -B tools/test.py run --suite proof`.
Select one pair of positive and negative checks with `--task` and its name.

| Task | Checked boundary |
| --- | --- |
| `proof:kani-smoke` | Allocator geometry, page-pool equality, platform wrappers and interleaved Wasm growth under explicit primitive semantics |
| `proof:migration-reuse` | [Hylix leaf release and reuse by a fixture mapper](docs/workstreams/migration-release.md) |
| `proof:store-dirty` | [Whole-record write guards, flush, failed reads and retry](docs/workstreams/store-dirty-batch13.md) |
| `proof:store-fields` | [Generated nested field offsets through Store writes and fresh decoding](docs/workstreams/store-fields.md) |
| `proof:typed-dispatch` | [Two-owner transfer through Store guards and nested reducer dispatch](docs/workstreams/typed-dispatch.md) |
| `proof:logged-transfer` | [Rechain admission, two typed Store owners, the saved action and replay in one proof](docs/workstreams/logged-transfer.md) |
| `downstream:installed-transfer` | [Native execution, symbolic Wasm decision bodies and PocketIC rollback on both widths](docs/workstreams/installed-transfer.md) |
| `proof:nyxus-lifecycle` | [Store registration and generation checks across Nyxus slot reuse](docs/workstreams/nyxus-lifecycle.md) |
| `proof:hylix-map-laws` | [Packed search, guarded edits and neighboring values](docs/workstreams/hylix-map-laws.md) |
| `proof:hylix-induction` | [Base and preservation checks for an arbitrary history on a three-key Hylix leaf](docs/workstreams/hylix-induction.md) |
| `downstream:owner-history` | [Map, Set and indexed ledger induction in the exported app kit](docs/workstreams/owner-history.md) |
| `proof:ashroot-batch` | [Insert preflight and ordered index updates](docs/workstreams/ashroot-batch.md) |
| `proof:store-finalization` | [Two boxed record types and supplied storage](docs/workstreams/store-mixed-finalization.md) |
| `proof:rechain-reader` | [One saved redirect and an acknowledged prefix of up to two actions](docs/workstreams/rechain-reader.md) |
| `proof:rechain-pure` | [Pure plans, competing loans and original owner binding](docs/workstreams/rechain-pure.md) |
| `proof:rechain-admission` | [Record transformation, capacity, sequence and two-dispatch replay](docs/workstreams/rechain-admission.md) |
| `tla:owner-laws` | [Private and joint invariants, refusal order and rollback](docs/workstreams/owner-laws.md) |
| `tla:ic-services`, `downstream:ic-services` | [IC platform and service models with installed comparisons](docs/workstreams/ic-services.md) |
| `tla:ic-cycles`, `downstream:ic-cycles` | [Acceptance, refunds and separate credits](docs/workstreams/ic-cycles.md) |
| `tla:nested-owner` | [Native Store and Ashroot transitions over the finite graph](docs/workstreams/reducer-graph.md#check-nested-private-owners) |
| `downstream:nested-owner` | [One installed graph path](docs/workstreams/reducer-graph.md#compare-an-installed-path), plus separate replay and populated KEEP checks |
| `downstream:dex-bids` | [Check bid backing across private owners and symbolic price-time priority](docs/workstreams/dex-bids.md) |
| `downstream:peer-payment` | [Default and optional kit exports, external modules and payment retry controls](docs/workstreams/peer-payment.md) |
| `tla:icrc-ledger`, `tla:icrc-history` | [Transfers and approvals](docs/workstreams/icrc-ledger.md) and [archive verification](docs/workstreams/icrc-history.md) |
| `downstream:owner-kit` | Owner library models, collection and index comparisons, recovery, induction and their negative controls |
| `downstream:owner-collections` | [Symbolic collection laws and finite Nyxus and Hylix comparisons](docs/workstreams/owner-collections.md) |
| `tla:recovery` | [Two competing orders, lost replies and final peer decisions](docs/workstreams/peer-recovery.md) |
| `proof:takt-retry` | [Takt attempt admission, deadline, binding, saved bytes and reconciliation](docs/workstreams/takt-retry.md) |
| `proof:takt-persistence` | [Saved task changes and ready work on retry](docs/workstreams/takt-persistence.md) |
| `proof:takt-keep` | [Queued replies in two namespaces at the Reactor and Takt KEEP gate](docs/workstreams/takt-keep.md) |
| `proof:platform-scratch` | [Four-byte scratch loans, disjoint ranges and restoration](docs/workstreams/platform-scratch.md) |

Actual proof commands and admitted actions belong to each component's scope
note. Freeze clean source before qualification, independently review original
artifacts, then remove generated output. See the [execution workflow](docs/parallel.md)
and [architecture guide](docs/architecture.md) before adding a runner.
External Claude reviews default to **Opus 5.5 at maximum effort** unless the
user selects another model; older reviews retain their original identities.
The latest [Fable 5.1 source review](../research/verification/reviews/claude-foundation-20261107.md)
records the user's selected model, its assessment and owner qualifications of
the recommendations. It is separate from proof execution.

Historical checkpoints remain in the [original parallel report](../research/verification/qualifications/batches1-5.md),
[batches 6](../research/verification/qualifications/batch6.md), [7](../research/verification/qualifications/batch7.md),
[8](../research/verification/qualifications/batch8.md), [9](../research/verification/qualifications/batch9.md),
[10](../research/verification/qualifications/batch10.md), [11](../research/verification/qualifications/batch11.md) and
[12](../research/verification/qualifications/batch12.md) and [13](../research/verification/qualifications/batch13.md). [Review notes](../research/verification/reviews/) and
[dated research](../research/verification/README.md) retain their recorded identities; deleted
raw-output paths do not qualify a new run.
