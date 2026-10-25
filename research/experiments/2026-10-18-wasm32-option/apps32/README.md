# Generated-root application qualification on wasm32

Passed on PocketIC 16.0.0 with the pinned nightly-2026-10-15 compiler. Ten
wasm32 artifacts cover V1/V2 of Quickstart, Shop, Workflow, World and Async Probe.
The canonical app builder validated the exact final artifacts and generated
Candid metadata. Source and artifact manifests matched before and after the run.

| App | Successful queries | Successful updates | Expected rejections | V1 Wasm bytes | V2 Wasm bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Quickstart | 15 | 8 | 6 | 798,274 | 798,274 |
| Shop | 38 | 24 | 24 | 1,083,151 | 1,510,646 |
| Workflow | 9 | 24 | 6 | 939,730 | 939,730 |
| World | 99 | 22 | 29 | 1,000,759 | 1,000,759 |

The four application rows count the driver's ordinary app calls; they exclude
management/status calls and the additional cross-subnet async campaign. These
are behavior-qualification counts, not instruction or latency measurements.

The applications passed generated-root changed-binary KEEP upgrades. Shop
performed root/inventory/stock V1-to-V2 conversion while adopting unchanged
attachments. World retained bounded spatial query cursors across its upgrade.
Quickstart rejected an explicit REPLACE upgrade in the early bootstrap guard;
the old module hash, latest values and exact stable image survived. The old
runtime then accepted a new insert and removal before the successful KEEP.

Async Probe additionally passed:

- Cross-subnet calls, interleaved ingress and Store release before suspension.
- Sixty-four callback traps with cleanup of a live 256-KiB future per call.
- Two queries that deliberately grew and wrote both backings; every rooted
  payload, physical page count and the complete stable image remained unchanged.
- Traps after both backings grew, inside a live write scope and while the Store
  remained checked out, followed by successful growth retries.
- Rejection of upgrade with a pending callback; the old runtime remained usable.
- Stop/drain, generated-root KEEP, restored timer registration, continued growth
  and a successful post-upgrade cross-subnet call.

Each growth adds 1,280,000 payload bytes per backing. The successful sequence
reached six growths after upgrade (7,680,000 bytes per backing), with all payload
bytes verified. This is separate from the sparse high-address runtime test; it
does not exercise addresses above 2 GiB.

## Corrections made during qualification

The async fixture's timer dependency still selected only wasm64; it now selects
the Wasm target family. The raw memory fixture's imports/intrinsics and standalone
driver's profile assertions were also made target-aware. No SDK algorithm or
runtime code changed in this fixture lane.

The first run correctly rejected REPLACE but stopped at an obsolete assertion
expecting the later Rust error text. The current raw bootstrap guard traps
before Rust startup. The driver now requires `CanisterTrapped`/`unreachable` and
also checks the old module hash, exact stable image and continued mutations.
`apps32-run-stale-assertion.log` preserves that initial failure. The final
`apps32-run.log` and `report.json` are successful runs; assertions were strengthened.

The client lockfile needed one existing dependency edge (`cdk-rsx-platform` for
`cdk-rsx-wasm`); no dependency versions changed. Final host-harness source and
lock hashes are in `receipt.json`. The ten Wasms were reused exactly after host
assertion changes; their compiled canister inputs remained unchanged.

## Reproduction

From this repository, select a repository-local Cargo target directory and a
short repository-local temporary directory, then:

```sh
export CDK_RSX_WASM_TARGET=wasm32-unknown-unknown
export POCKET_IC_BIN=/absolute/path/to/pocket-ic-16
bash ver1/tools/wasm-retain/build-apps.sh
source ver1/tools/env.sh
cargo run --locked --offline --release \
  --manifest-path ver1/tests/apps/Cargo.toml --target "$ICRUSTMEM_HOST_TARGET"
```

The original tracked `ver1/tests/apps/report.json` was restored after archiving
this result. Standalone-driver target support was updated but its separate
standalone/recursive application campaign was not executed by this run. The
raw memory fixture is a separate qualification program; its existing >4-GiB
scenario remains specific to wasm64.
