# Reproduce the isolated Hash lane

Use a clean checkout of baseline `1eadee26811bbee62521ae24abee52154adda695`,
apply the SDK source chain described in `evidence/source-chain/README.md`, and
place this research directory in the checkout. No other lane's SDK changes are
part of this isolated comparison. Preserve prior artifacts; build scripts refuse
to overwrite a published `hash.SHA256SUMS`. Commands below use a fresh evidence
artifact directory, not an existing archived run.

```bash
source ver1/tools/env.sh
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
export CARGO_BUILD_JOBS=6
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0

cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-collections \
  --all-features --lib --test hash_bulk --test hash_inline \
  --test new_collection_upgrades --test scoped_hash \
  --target "$ICRUSTMEM_HOST_TARGET"
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-collections \
  --all-features --doc hash_map::bulk --target "$ICRUSTMEM_HOST_TARGET"
cargo fmt --manifest-path ver1/Cargo.toml --package cdk-rsx-collections --check
```

The first command passes 50 tests; the second rejects const size 65. Native tests
clear Wasm flags and use the explicit pinned host target. Build the existing
typed client and actual canonical artifacts:

```bash
HASH_RESEARCH=research/experiments/2026-10-17-bulk-migration/hash
cargo build --manifest-path "$HASH_RESEARCH/runner/Cargo.toml" \
  --release --target "$ICRUSTMEM_HOST_TARGET" --offline --locked
python3 "$HASH_RESEARCH/build.py" controls
python3 "$HASH_RESEARCH/build.py" candidate-ordinary
python3 "$HASH_RESEARCH/build.py" candidate-fail-ordinary
python3 "$HASH_RESEARCH/build.py" wide-control-ordinary
python3 "$HASH_RESEARCH/build.py" wide-grouped-ordinary
```

`controls` temporarily substitutes the six SDK source paths from the exact
baseline, builds V1/V2, and restores/compares the original complete input
fingerprint in `finally`. The probe sources are identical for both artifacts;
the existing `grouped` research feature now selects the ordinary owned-array
batch API, while the baseline uses its pre-existing successive scoped extension.
There is no product API compatibility shim. Every canonical build records input
hashes before compilation, verifies them after preparation, and retains the
native/Wasm root compilation log, generated DID, export/Candid check, memory
manifest, toolchain flags and final checksums. Read `final-attribution.json` for
the measured byte lineage rather than inferring it from a Git HEAD alone.

Create `evidence/artifacts/ordinary-set/` with symlinks `v1 -> ../v1`,
`baseline -> ../baseline`, and `candidate -> ../candidate-ordinary`. The wrapper
uses the official binary at
`/srv/shared/code/icrustmem/ver1/tmp/pocketic16/pocket-ic` and owned temporary
state under `/srv/shared/code/icrustmem/tmp/hb-*`; adjust those paths for another
machine. Run both artifacts under the same frozen binary:

```bash
export HASH_BULK_ARTIFACTS="$PWD/$HASH_RESEARCH/evidence/artifacts/ordinary-set"
python3 "$HASH_RESEARCH/run-shards.py" smoke-ordinary smoke
python3 "$HASH_RESEARCH/run-shards.py" full-ordinary full
python3 "$HASH_RESEARCH/run-cold.py"
HASH_BULK_LABEL=default-ordinary python3 "$HASH_RESEARCH/run.py" default
HASH_BULK_WIDE_LABEL=wide-ordinary HASH_BULK_WIDE_SUFFIX=-ordinary \
  python3 "$HASH_RESEARCH/run-wide.py"
HASH_BULK_ROLLBACK_LABEL=rollback-ordinary \
HASH_BULK_ROLLBACK_ARTIFACT=candidate-fail-ordinary \
  python3 "$HASH_RESEARCH/run-rollback.py"
```

The eight cohort shards are disjoint by original matrix index modulo eight.
Each has its own existing typed runner/server pair and complete raw receipt.
The merger validates common artifact/server/source/binary hashes, selected cohort
uniqueness/coverage, every response assertion, driver reaping, server cleanup and
owned temporary-state removal. It emits the complete 480-row report. No timing
body or canister code changes for sharding. Do not rebuild the runner binary
while it is executing: its identity is recorded at startup and again by cleanup.

Each migration baseline/candidate loads the same source snapshot, including
logical identities. Fresh builds instead use separate fresh V2 installs. Timers
include owned-array construction, existing insertion and publication; source
seed work is recorded separately. Reads use both actual queries and update
messages, and every independent mutation/batch begins from a restored populated
snapshot. Reference operations reuse the same shared Blob identity. All entries
are checked; actual variable checks use length/checksum, while the fixed-wide
control compares every byte.

`run-cold.py` adds 12 independent fresh runner/server instances: retained Set10k
and fixed100k, both artifacts and three trials. Each installs/seeds V1, measures
one first V2 upgrade without a prior restore or V2 installation, then runs the
same verification/ordinary helpers. It checks identical V1 source build/info/
memory for each pair. This control neither edits nor replaces the original
480-row result. The runner source/binary pins differ because the client gained
a cold-mode selector; SDK and canister source/artifact hashes are unchanged.

The native profile can be repeated with:

```bash
cargo run --manifest-path "$HASH_RESEARCH/profile/Cargo.toml" \
  --release --target "$ICRUSTMEM_HOST_TARGET" --offline --locked
```

`profile-baseline.json` was collected before the SDK edit; historical
`profile-candidate.json` belongs to the rejected initial grouped source. Use
`profile-ordinary-target.json` for the selected source. These counters explain
paths; they are not PocketIC instruction measurements.

`audit.py` recomputes byte attribution and aggregate counts when build artifacts
and raw receipts are present. Historical Wasms and binaries are not in Git;
checksums, exact source patches, build metadata and compressed logs are retained.
`archive.py restore` losslessly restores compressed raw receipts/logs locally,
and `archive.py` verifies or writes the deterministic compressed archive without
removing originals. `compare.py` consumes an uncompressed complete receipt.
`full-private` and `full-profile` were deliberately interrupted after proving a
regression; their interruption and cleanup receipts identify them as partial.

The separately reviewed canonical benchmark change `c9e0488` has its own
inventory/case checks:

```bash
python3 bench/tools/check-api-coverage.py
```

The parent owns the canonical full-family comparison and final integrated gate.
This research does not imply that its small fixture covers every SDK transport
return shape or a production-size default install budget.
