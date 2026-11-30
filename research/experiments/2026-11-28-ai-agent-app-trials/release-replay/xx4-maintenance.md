# Rental maintenance release replay

The replay preserves the rental desk's app code and opens a fresh V1 image on
the release-candidate SDK. V1 seeds its own Hylix state before KEEP to V2.
The business methods and retained record declarations are shared. The
`wire-v2` feature adds one tagged optional assignment label to each item in
the work-order list.

## Setup and first finding

The replay started from the current build and Wire guides and the app's
manifest, generated-client runner, and Rust source. The working copy is
`playground/xx4-release/`. Its original Cargo manifest and `src/` match
`playground/xx4/`. The Cargo registry and Git caches were seeded from the
first wave into a private Cargo home. The build target was empty.
[Build guide](../../../../docs/building.md#build-your-application) ·
[Wire evolution](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

Locked offline metadata first reported `cannot update the lock file ...
because --locked was passed to prevent this`. Running offline metadata once
without `--locked` updated only the copied app lock. A second locked offline
metadata invocation passed. The lock added `cdk-rsx-compat` and the revised
SDK's local dependency edges. Cargo's error was already actionable. A
short lock-refresh example for local SDK upgrades would make the recovery
discoverable before the build.

The first V1 build prepared Wasm and passed `check-wire`, then the final
source snapshot detected a concurrent SDK timers manifest edit and stopped
publication with `source inputs changed during build; freeze inputs and
rebuild`. It took 83.7 seconds and published no receipt. After the freeze,
both variants ran in a fresh output directory against the warm private
target. The full build and installed replay took 54.4 seconds, including
6.7 seconds of canonical V1 build and 29.3 seconds of canonical V2 build.

## Initial installed replay

The original generated V1 TypeScript is imported directly from the first
wave, so its relative imports load the original generated runtime and codec
from that directory. All three SHA-256 hashes are checked against the
original artifact's `SHA256SUMS`. Both installed Wasm images come from new
canonical builds of the replay. The test compares the new artifact digests
and verifies exact source and output receipts for both images.
[First-wave report](../wave-1/xx4-rental-maintenance.md)

The replay runner preserves the original access, duplicate-ID, bounds,
foreign-key, and cursor checks. It exercises the V2 client reading V1 with
absent labels, and the frozen V1 client reading the same V2 reply bytes on
which the V2 client observes present labels. It also checks `Restrict` and
`SetNull` after KEEP. The maximum-page case seeds 21 assigned rows on a
separate property while V1 is live. Each summary is 96 bytes, the tied due
day is `u32::MAX`, the IDs lie at the top of the `u64` range, and each
assignment has contractor ID `u64::MAX`. Both versions must return the
same 20 known rows and a continuation cursor within the 4 KiB encoded cap.
The V2 client must see all 20 labels. The frozen V1 client must retrieve the
remaining row with that same cursor.

All five checks passed on PocketIC 16.1.0, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The maximal installed page encoded to 2,501 bytes in V1 and 2,721 bytes in
V2, with all 20 V2 labels present. The fresh V1 client, runtime and codec
matched the three original files byte for byte.
Both native maximum-shape tests passed and encoded the same sizes. Their
lowest successful conservative allocation allowances were 94,208 bytes
for V1 and 103,584 bytes for V2.

| Artifact | SHA-256 |
| --- | --- |
| V1 installed Wasm | `4b8c6258c6b07870815363bc35d8d1d2c40c8f9e46e38ef1be8a3b7ffda8afe1` |
| V2 installed Wasm | `bda45bc30d9492e38207c5d84f0bccb45e3e43161f8bd0a99fe927101cf67763` |
| Frozen and rebuilt V1 `.wire.ts` | `2c46e2b19e3e8ffe321bfb7c3bee004eed34c75f5906dcce18baf2a3b15889ef` |
| Frozen and rebuilt V1 `.wire.runtime.mjs` | `b20f48e4e4d13a946e75172bb5a0039d76b1ccd4f2335ca9882f46bad326dbb1` |
| Frozen and rebuilt V1 `.wire.codec.mjs` | `a2b46dfb80c97347f131c25634f449ed215224c11b033622ce15baf379bb490a` |

The working tree used unified commit `1d8ed59866a47dcd54c332e4790356524873f15a`
with the release changes applied, and `nightly-2026-10-15`
(`7df81381d027710708209f36b98d11b1c88f8d2e`) for wasm64. Both pre-build
inventories have the same SHA-256
`a54cfc77bfee8f1d9da7c392f9409b2c860682c54a029b8d3c58dbcb29037377`
across 1,619 paths. The 1,606 SDK-root records hash to
`843ebb7e67323531986fab0ce1cffe174bdb98ead1ea33468e7d9d8b8b8364b6`
using sorted `<sha256> <bytes> <SDK-relative path>\n` records. The canonical
artifact verifier checked 1,639 source and output files for each image.
Local evidence lives under `tmp/rsx-release-maintenance/trial.lHiTmC/`.

## What to reuse

- Keep the endpoint change in the evolving DTO when its value can be computed
  from retained fields. Seed V1 and verify both transport directions on
  installed artifacts before drawing a wire-compatibility conclusion.
- Archive each generated TypeScript file with its two runtime files. Compare
  the original and fresh artifact hashes, and run the original client against
  V2 so any future generator drift is visible.
- Exercise the full legal input width as well as the maximum row count.
  The encoded cap stays 4 KiB and the conservative response allocation
  allowance stays 128 KiB. The installed byte counts measure framing and
  output, while allocation admission covers projected list item materialization.
  [Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

## Reproduction

Run from the unified repository root. Use a private Cargo home with the app
and SDK locked dependency closures prepared. The launcher creates fresh
output directories and references the first wave's frozen generated client
files.

```sh
lane="$PWD/tmp/rsx-release-maintenance"
manifest="$PWD/playground/xx4-release/Cargo.toml"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target"
export TMPDIR="$lane/temp" CARGO_BUILD_JOBS=3 CARGO_INCREMENTAL=0
source tools/env.sh
cargo metadata --manifest-path "$manifest" --format-version 1 --offline >/dev/null
cargo metadata --manifest-path "$manifest" --format-version 1 --offline --locked >/dev/null
bash playground/xx4-release/run.sh
cargo test --manifest-path "$manifest" --offline --locked \
    maximum_orders_page_fits_response_limits -- --nocapture
cargo test --manifest-path "$manifest" --features wire-v2 --offline --locked \
    maximum_orders_page_fits_response_limits -- --nocapture
```

## Final replay with package-local policies

Rebuilt V1 and V2 and reran the installed checks after the final SDK change
that gave the engine and Store policies package-local source inputs. Locked
offline metadata required a fresh app lock update. The refresh added local
`cdk-rsx-const-sha256` and `cdk-rsx-source-policy` dependency edges.
All 46 registry package versions and checksums were preserved. The refreshed
app lock SHA-256 was
`8c313d7909c7f556597b9511988054db8ea26d2dba2a1363682e27654aadb4c4`.

All five installed checks passed again. The runner imported the original
first-wave client and both runtime files, verified their original checksums,
and confirmed the rebuilt V1 files had the same three hashes listed above.
Both installed versions returned the maximal 20-row page and continuation
cursor after seeding V1. V1 encoded 2,501 bytes and V2 encoded 2,721 bytes.
The frozen client preserved all known fields across the populated KEEP, and
the V2 client read all 20 present labels.

| Final prepared artifact | Size in bytes | SHA-256 |
| --- | ---: | --- |
| V1 installed Wasm | 584,022 | `173ff3bb438db663f2578fcff99386be668608e8e59753ad73c1ae67a34ec347` |
| V2 installed Wasm | 588,185 | `bc2693b36bcc1d48df3b46185e4c1406dc9c42dc60daaa6890af19a5ac3e2c79` |

The final working tree was based on unified commit
`1d8ed59866a47dcd54c332e4790356524873f15a` with the package-local policy
changes applied. Both 1,619-path source inventories had SHA-256
`f01df0d88e27b23f0fe01d392251e307f5ab278029dea1d051adf54da5ece9a3`.
The 1,606 SDK-root records had SHA-256
`daa30b6a3e5542a2a325e2af88b8e352aa0e59fe80cfd44967bf3bdead155d1d`
using the same sorted record format. Both used the pinned compiler and
PocketIC binary recorded above. The final build and replay took 115.1 seconds
in the lane, including 54.6 seconds of canonical V1 build and 41.1 seconds
of canonical V2 build. These timings belong to the final rerun and retain the
initial replay's separate observations above. Local evidence is in
`tmp/rsx-release-maintenance/trial.92gdNt/`.
