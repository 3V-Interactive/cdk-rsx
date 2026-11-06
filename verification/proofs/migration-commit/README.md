# Installed migration commit boundary

This lane selects the actual emitted root restore/publish/initialize functions,
actual Store `execute_write` and `Context::finish` bodies. Its generated lifecycle
Kani check imports controlled callback/app/catalog leaves. Native execution checks
Store frame ordering and actual Hylix `using`/`WorkingFrame` bodies with controlled
loan, retirement, record-flush and provider leaves.
Neither proves those leaves, the allocator or IC rollback.

The independent installed witness uses the canonical builder and the mixed-engine
fixture under `tests/canisters/engine-composition-probe`. A 256-row, one synchronous
wasm64 upgrade moves unchanged Minima carriers, converts Hylix named rows, retains
all nested Blob identities/bytes, removes each obsolete Blob field and adds
`value + 5000`. Two failures after conversion, app save and a completed dirty frame
must restore the complete old stable image and executable. Success rejects a
downgrade, then accepts populated target KEEP and new writes.

The source guard inventory additionally binds actual conversion, Actor handoff,
record flushing, provider completion and the actual static post-upgrade abort
routing. Hash guards are source
correspondence checks, not formal proofs of those bodies. Native quarantine and
ordinary returned Store errors are distinct from IC installed-upgrade rollback.
Resource exhaustion, memory32, arbitrary converters, complete temporary-space
bounds and total installation/DTS budgets remain open.

Run from the factory root on a clean committed checkout:

```sh
python3 verification/tools/migration_commit.py all --pocket-ic /home/devbox/.local/bin/pocket-ic
```

The runner requires the integration owner's existing private compiler, cached
Cargo sources, immutable Kani and PocketIC ELF closure; it performs no setup.
Results, generated source, binaries and receipts stay in ignored `verification/tmp`
and `tests/tmp`. The source manifest states the complete formal harness inventory;
exact failure controls must fail only their designated semantic assertion.


The original cohort qualified factory `ab7ae3f220f483b217d84ccb98b0df85a4fb3bfe`
with SDK `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Independent root audit
reconsumed the original inputs/reports/artifacts without rerunning compilation,
proofs or IC execution. The [workstream record](../../docs/workstreams/migration-commit-batch10.md)
keeps the exact artifact map, source identities, counts, failed preparations and
remaining boundaries. This later notes-only closure does not replace those
original execution identities.
