This directory is the portable proof for the [whitepaper](../whitepaper.md).
Start with the [manifest](manifest.json) and [publication errata](publication-errata.md).
The author notes linked by the paper have portable navigation; their exact
original versions remain inside the packets.

Run with Python 3 and its standard-library `lzma` support, without the original
worktrees, toolchain, dependencies, network or PocketIC:

```sh
python3 research/experiments/2026-10-21-rust-page-control/verify.py
python3 research/experiments/2026-10-21-rust-page-control/verify.py --area raw
python3 research/experiments/2026-10-21-rust-page-control/verify.py --extract /tmp/rust-page-evidence
```

`--extract` requires a new directory. It restores verified logical file names
such as `raw/results.json` and `raw/.../trace.json`. The XZ tar files contain
shared, SHA-256-addressed chunks; use the verifier to reconstruct the files.
This keeps repeated source catalogs and profile module descriptions compact
without changing any decoded trace bytes.

The verifier checks packet/chunk/file hashes and sizes, selected module and
endpoint identities, physical call counts, ranges, complete instruction/page
totals, receipt rows and cycle arithmetic, reported means/distributions, profile
ledger reconciliation and its recorded limits, frozen source manifests, native
API compiler outcomes and actual installed artifact identities. It separates
successful selected series, diagnostic profiles, contract and rollback proofs,
expected invalid-input rejections, superseded support and rejected cached-call
exposures. Reused crossover controls reference the same retained traces.

Each area manifest lists retained members and explicitly omitted hash-only
objects. Source archives, patches, small changed-source snapshots, build commands,
compiler identities, canonical manifests, failure logs, review receipts and
selected raw traces are retained. Full compiler/server binaries, caches, bulk
SDK/debug/standard-library bundles are omitted. Original trace gzip hashes and
sizes were checked at publication, but only the exact decoded bytes are retained;
the verifier does not claim to reconstruct original gzip wrappers.

The [publisher](pack.py) only packages frozen files in the original checkout.
It performs no compilation, benchmark or canister operations. Offline verification
establishes evidence integrity and recorded provenance; it is not a rebuild or
independent remeasurement.
