# Installed migration commit boundary

This lane selects the actual emitted root restore/publish/initialize functions,
actual Store `execute_write` and `Context::finish` bodies. Its generated lifecycle
Kani check imports controlled callback/app/catalog leaves. Native execution checks
Store frame ordering with controlled loan, retirement and record-flush leaves.
Neither proves those leaves, the allocator or IC rollback.

The independent installed witness uses the canonical builder and the mixed-engine
fixture under `tests/canisters/engine-composition-probe`. A 256-row, one synchronous
wasm64 upgrade moves unchanged Minima carriers, converts Hylix named rows, retains
all nested Blob identities/bytes, removes each obsolete Blob field and adds
`value + 5000`. Two failures after conversion, app save and a completed dirty frame
must restore the complete old stable image and executable. Success rejects a
downgrade, then accepts populated target KEEP and new writes.

The source guard inventory additionally binds actual conversion, Actor handoff,
record flushing and generated checked-fatal routing. Hash guards are source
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
