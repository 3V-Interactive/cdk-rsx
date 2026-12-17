# Verification architecture and maintenance

The verification system binds an explicit claim to actual source, a target,
tools and supplied contracts. A solver success is admitted only after the
source and complete obligation inventory agree with the recorded run. The
[foundation map](foundation.md) owns current coverage and gaps; component scope
notes own exact qualification identities. This guide explains the machinery.

## One component, end to end

```mermaid
flowchart TD
    S[SDK source and authored specifications] --> P[Reconstructed staged program]
    P --> C[Source correspondence and erasure checks]
    I[Independent source obligation inventory] --> V[Verification and report admission]
    C --> V
    T[Pinned tools, target and isolated environment] --> V
    V --> R[Original receipts, reports and actual exits]
    N[Designated negative controls] --> R
    R --> A[Independent artifact review]
    A --> D[Committed scope and producer identity]
    A --> X[Remove local generated evidence]
```

1. The component selects SDK bodies and supplies its specifications, initial
   resource and any explicit lower contracts. Staging is reconstructed exactly;
   copied code or a matching function name alone does not establish correspondence.
2. Kani inventories authored assertions/covers before execution. Creusot prints
   complete generated goals before proof search and separately classifies any
   unproved original-derived goals. Expected scope is not learned from success
   reports. Verus has separate declared mathematical-model suites and function
   inventories. Tool-specific admission rules and model/source boundaries remain
   separate.
   The shared lexical premise gate also requires explicit, source-identified
   reasons for authored assumptions, trusted contracts and external specifications.
   These permits acknowledge lower laws; they do not prove them. Kani checks
   the complete declared helper population and each harness's own obligations.
3. Runners capture clean factory and SDK identities, source/stage/tool hashes,
   commands and actual process outcomes, then recheck relevant inputs afterward.
   Negative controls must fail at their designated claim or correspondence check.
   Authored labels bind exact inventoried assertion sites. A control targeting
   an actual selected SDK assertion additionally needs its component's canonical
   source-site validation; the shared gate does not replace that source check.
4. A reviewer consumes the original artifacts before a notes-only closure.
   Qualification belongs to that producer identity. A later relocation, runner
   change or successful unit suite does not turn an old receipt into a fresh run.

Native and installed IC fixtures supply separate finite execution evidence.
They can expose a bad assumption or connect practical lifecycle behavior, but
do not silently generalize a bounded theorem or prove IC/compiler semantics.
A Python import is an implementation dependency; importing a theorem also
requires the checked producer/consumer connection described in
[composition](composition.md).

## Where to find a component

Keep existing proof paths while their source correspondence is maintained.
Use these families to navigate the current flat runner directory:

| Area | Main runner examples | Contract and limitations |
| --- | --- | --- |
| Page authority and physical resources | [creusot](../tools/creusot.py), [provider_resource](../tools/provider_resource.py), [sparse_payload](../tools/sparse_payload.py) | [Page authority](page-authority.md), [sparse payload](workstreams/sparse-payload-batch10.md) |
| Buddy, slab and allocation lifetime | [buddy_slab_span](../tools/buddy_slab_span.py), [slab_tickets](../tools/slab_tickets.py), [slab_lifetime](../tools/slab_lifetime.py) | [Slab lifetime](workstreams/slab-lifetime-batch10.md), [dependency map](foundation.md#dependency-order) |
| Stable leases and engine bytes | [stable_authority](../tools/stable_authority.py), [hylix_flush](../tools/hylix_flush.py), [minima_bytes](../tools/minima_bytes.py) | [Hylix](workstreams/hylix-flush-batch10.md), [Minima](workstreams/minima-bytes-batch10.md) |
| Store access and conversion | [store_frame](../tools/store_frame.py), [store_conversion](../tools/store_conversion.py) | [Frame controls](workstreams/store-frame-batch10.md), [conversion prefix](workstreams/store-conversion-batch10.md) |
| Migration relations and installation | [migration_values](../tools/migration_values.py), [migration_commit](../tools/migration_commit.py) | [Value relations](workstreams/migration-values-batch10.md), [installed boundary](workstreams/migration-commit-batch10.md) |
| Other conditional consumers | [ashroot_admit](../tools/ashroot_admit.py), [tripwire_window](../tools/tripwire_window.py), [executor_registry](../tools/executor_registry.py) | Their source-specific scope notes are indexed by [batch 9](../../research/verification/qualifications/batch9.md) |

The usual mapping is `tools/<name>.py`, an optional adjacent `<name>.toml`,
`tools/test_<name>.py`, and `proofs/<component>/`. Some older families share
fixtures or use several test modules; inspect the runner's source/staging
functions and inventory before deciding a file is unused. Native Cargo locks,
negative compile fixtures and authored `why3find.json` files are active inputs.
Standalone canister fixtures and PocketIC host support belong under factory
`tests/`, even when a verification runner consumes them.

### Store source-builder dependencies

The current staged Store chain is
[`store_dirty`](../tools/store_dirty.py) →
[`store_records`](../tools/store_records.py) →
[`store_conversion`](../tools/store_conversion.py). These are source-builder
imports, not imported proof theorems. Conversion supplies the common selected
Context/backend skeleton; records adds its actual cache and engine context;
dirty-record staging deliberately narrows selected provider-entry seams.
Changing a lower builder can therefore change multiple consumers. Compare the
complete resulting staged bytes and each consumer's input closure, then give
changed consumers fresh qualification. Each lane still owns its declared
specializations, lower contracts, controls and open completion boundary.
The newer [store_finalization](../tools/store_finalization.py) consumer also
builds on records/conversion. It restores complete selected finish bodies with
an explicitly reversible homogeneous carrier and Storage-argument seam; it does
not turn those source-builder imports into proved provider or codec contracts.

## Infrastructure boundaries

| Responsibility | Current owner |
| --- | --- |
| Tool execution and profile configuration | [kani](../tools/kani.py), [creusot](../tools/creusot.py), [verus](../tools/verus.py) |
| Checkout identity and staged-file receipt | [run_receipt](../tools/run_receipt.py) |
| Authenticated Kani installation and source-authored obligations | [kani_install](../tools/kani_install.py), [kani_obligations](../tools/kani_obligations.py) |
| Fresh Rust source staging, exact harness selection, execution and result checks for the [composition proofs](composition.md#what-a-transfer-proof-covers) | [source_kani](../tools/source_kani.py) |
| Explicit authored premise admission | [proof_admission](../tools/proof_admission.py) and its [reviewed policy](../tools/proof_admission.toml) |
| Creusot goal enumeration and complete report admission | [creusot_report](../tools/creusot_report.py) |
| Cross-stage artifact seals | [checkpoint_seal](../tools/checkpoint_seal.py) |
| General SDK native environment/dependency support | [native_sdk](../tools/native_sdk.py) |
| Token-aware exact source-item selection | [rust_source](../tools/rust_source.py) |
| Bounded subprocess capture and strict record reading | [recorded_process](../tools/recorded_process.py) |
| Shared mutable Creusot cache lease | [creusot.cache_lease](../tools/creusot.py) around each owning CLI |
| Proof meaning, assumptions, controls and expected results | Each component runner, proof and scope note |

Component-specific semantic decisions should remain visible: supplied ownership,
source specializations, actual target, designated failures and report populations.
Share file/process mechanics only where their contracts really agree.

## Maintenance order

The review at factory `fbd6e25c` found 90 non-test Python runner/support modules.
Batch 14 [extracts neutral source helpers and premise gates](workstreams/admission-batch14.md)
and [consolidates shared mechanics](workstreams/tool-mechanics-batch14.md).
Each Creusot CLI now takes the common nonblocking lease for its resolved mutable
installation. Imported writers execute under that owning CLI; separate worktrees
need private installations, Cargo homes and targets. Never call setup from a
component or share a mutable cache just because its tool binary is immutable.

Further cleanup stays selective:

1. **Capture every moved dependency.** Update each consumer's source inventory
   whenever extracting a helper; moving code without capturing its new file
   weakens provenance. Keep component-specific meanings and controls local.
2. **Consolidate only agreeing mechanics.** Source writing and native builds
   still have component-specific declarations. Extract a narrow helper when it
   removes actual duplication while preserving sentinels, error locations,
   targets, safety checks and process records.
3. **Pass suite descriptions explicitly when useful.** Kani components mutate
   process-wide harness/control dictionaries. Explicit descriptions would make
   validation ownership clearer; no current collision was demonstrated.

For each code refactor, compare staged bytes, selected fragments, independent
inventories, target/options and controls before and after. Run relevant tool
tests and fresh qualification where execution or admission behavior changes.
Keep original result identities; a cleanup test does not requalify a theorem.

## Git and evidence lifecycle

### Clean native integration checkout

Use a fresh clean unified repository checkout for combined native qualification.
Its SDK source is tracked at `cdk-rsx/` in the same commit. The source-only guards in
[`hylix_histories.physical_sdk`](../tools/hylix_histories.py) and
[`ashroot_adapters.physical_native`](../tools/ashroot_adapters.py) require an
SDK `cdk-rsx/` source tree with `.rustup` supplied as a symlink to the existing
pinned product compiler. Main intentionally keeps that compiler in a real
directory. Provision an explicit read-only compiler link in the integration
clone; do not move main's tools or weaken the source-only gate. Keep generated
targets, caches and evidence in their owned ignored locations.

Freeze and record the integration checkout's unified commit and exact SDK source
closure separately from the original producer identities. Receipt fields that
record factory and SDK HEAD now refer to the same unified commit. A fresh native build and its dependency
closure qualify that checkout; old absolute-path receipts remain historical.
Artifact reconsumption is review of the original execution, not a new build or
proof run.

Commit authored proofs, controls, fixtures, tool pins, locks and concise scope
notes. Store translations, solver sessions, receipts, binaries and copied source
under ignored `tmp/`; remove them after review. Keep superseded experiments in
Git history when they have no current reproduction path. Record useful findings
and historical identities before removing their working files.

The [Git hygiene tests](../../tests/verification/test_repository_hygiene.py) reject tracked
verification output that matches ignores and check generated-output exclusions
without banning legitimate JSON configurations or Cargo locks:

```sh
python3 -B tests/verification/run.py test_repository_hygiene
git ls-files -ci --exclude-standard -- verification
```

The second command should print nothing. This detects generated-output mistakes;
whether an authored experiment is still useful requires reviewing its actual
runner, manifest, includes and documentation consumers.
