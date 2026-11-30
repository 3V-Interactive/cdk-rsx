# Wave 9 varied packaged app rehearsals

Six fresh apps exercise separate SDK components from release-style inputs.
Each app starts as a prototype. The compatibility check then simulates
a production release by populating and freezing V1 with its original
generated client before changing the app and rehearsing KEEP locally.
Application code, build evidence, and replay output stay in the ignored
playground and in private run directories. The app reports record the
commands, source identities, and observed failures.

## Packaged inputs

- SDK 0.1.0 tools were exported from unified commit
  `54d3ff9285922b84f299f76e7eb477c5110c7598`. All 1,785 recorded files
  matched the exporter manifest. The tools archive SHA-256 was
  `1ee9c7a4f06579d5496c0250e638ba1323582a8439079836ec78a8c857d8fd2f`.
- The 61 SDK archives came from the full staging run at
  `fada422b6aa81a64c22602a999b6f83daf6fafa0`. The intervening product change
  was in the qualifier's host runner. The archive staging receipt SHA-256
  was `5c0f22e2f3ae4791ee24e59ac05eda58f26d51af51cc9bd9808e631672e210f2`.
  A separate check matched 1,644 archive-owned files across the physical
  Cargo directory source. Agents pinned registry versions in their own
  lockfiles and built with private Cargo targets and homes.
- The Rust compiler commit was `7df81381d027710708209f36b98d11b1c88f8d2e`.
  The public PocketIC 16.1.0 binary matched the bundle pin, SHA-256
  `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.

A fresh Quickstart control built and ran outside the checkout with these
inputs. The artifact receipt checked 23 SDK packages and 1,933 source inputs.
The original generated client recovered all 34 scores through KEEP and
accepted fresh writes. Prepared Wasm SHA-256
`9f51b1e6b837a64e5708bf34643c044660bc3b5f79e22c56f82faadafef50ee7`.

## Installed results

| App | Main SDK surface | Installed result |
| --- | --- | --- |
| Volunteer skills exchange | NyxusGraph adjacency and bounded neighbor intersection | Scanned a 1,104-member group and matched four weighted intersections. Two original bookmarks resumed through KEEP. Referral withdrawal updated both directions. [Volunteer report](xx10-volunteer-referrals.md) |
| Multi-branch library inventory | Minima Rateless IBLT and bounded IC Wire pages | Continued a partially paired symbol through KEEP and recovered all 44 differences between two 1,024-item catalogs. A limit refusal exposed no partial results. [Inventory report](xx14-library-inventory.md) |
| Utility outage status | Rechain and composed HTTP certification | Verified both proofs after KEEP and all 96 retained public records at capacity. The next update returned `HistoryFull` while the previous public and private state stayed intact. [Outage report](xx17-certified-outages.md) |
| Field sensor ingest | IC Wire, Hylix blobs, checked LZ4, and a Nyxus gap index | Both original and new clients read all 32 retained batches exactly and wrote after KEEP. A 64 KiB smooth batch occupied 593 LZ4 bytes, and a noisy batch used the raw fallback. [Sensor report](xx18-sensor-ingest.md) |
| Event permit portal | Generated Takt and shared Reactor | Converted 12 active parallel joins without changing their execution IDs or deadlines. Restored timers finished each once. An omitted mapping refused KEEP and preserved the paused V1 image. [Permit report](xx20-permit-workflow.md) |
| Signed release registry | Packaged RSA-PSS with independent signing and Nyxus history | Both clients independently verified 36 retained approvals after KEEP. Both wrote with the retained active signer, and the original client verified all 38. Revoked and altered submissions refused. [Registry report](xx8-signed-release-registry.md) |

All six apps passed a clean rebuild and installed replay with their original
clients. The trials exercised app-only upgrades on the staged SDK version.
The supported paths exposed no SDK runtime defect. This wave measured
correctness and authoring effort on local PocketIC.

## Independent installed check

An independent inventory client used the exact prepared images from the
clean rebuild. It chose two different, small overlapping catalogs, including
the maximum `u64` item ID, and paged the result at two rows per call. V1
refused an unauthorized advance and a read before completion. KEEP preserved
the partial progress and 196,608 stable bytes. The original client resumed
and returned the exact five signed differences in pages of 2, 2, and 1.
The candidate accepted a new snapshot draft. The initial comparison assumed
key order. Sorting the returned set in the host matched the decoder's
discovery-order output. The result SHA-256 was
`e50a935adae55a50876433da9f1f67795eab79486c7c70b9bc40fa8d13b4506a`.
[Inventory replay](xx14-library-inventory.md)

## Authoring findings

- **Takt migration.** The cold-conversion guide points to a checkout-only
  fixture. The agent found an equivalent starting point in the packaged
  native migration test and generated node handles. A bundle-local example
  could exercise the exact planner, call order, and missing-node refusal.
  The existing pending-work fixture supplied the correct Reactor shutdown
  order after the first app trapped with `Memory(ActiveScope)`.
  [Permit notes](xx20-permit-workflow.md#authoring-observations)
- **Rechain HTTP composition.** The tools already include the block verifier
  and an example of Reactor without peer routes. Commit-pinned links made
  them hard to find from a private export. Name their bundle paths and show
  the bounded Candid gateway entry point alongside the independent HTTP
  verifier. [Outage notes](xx17-certified-outages.md#package-path-and-developer-experience)
- **Collection cursors.** Give the graph example's bundle-local path and
  demonstrate following a valid cursor through an empty result page. For
  the Rateless driver, show paired encoder progress, a retained half-pair,
  and publishing differences only after completion. The decoder produces
  discovery order. [Graph notes](xx10-volunteer-referrals.md#developer-experience) ·
  [Inventory notes](xx14-library-inventory.md#developer-experience)
- **Generated clients.** Several first-run failures came from host
  assumptions about null-prototype records, JSON serialization of `bigint`,
  byte-string types, or generated dispatch methods. The reports show the
  corrected calls and refer to the owning docs for skills to reuse.
- **RSA build prerequisite.** The fixed-profile verifier requires a
  Wasm64-capable Clang in addition to the ordinary native toolchain. The
  packaged build failed with `ToolNotFound` without it. `RSA_CLANG` with
  bare Clang 21.1.8 recovered the same candidate. Document the prerequisite
  and override in the RSA README. The same trial confirmed project skills
  could be installed manually or with `gh skill install`, and a fresh local
  Codex prompt listed the installed skill without using a model.
  [Registry notes](xx8-signed-release-registry.md#developer-experience)
