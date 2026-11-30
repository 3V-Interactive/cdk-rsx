# Wave 5 no-clone application trials

Six agents built fresh local implementations from the existing 20-app
portfolio. The developers worked outside Git with versioned Cargo archives,
the matching tools bundle, and skills installed in each app. Five started
together. The hall-bookings developer took the slot freed by the archive.
The app source and replay scripts are kept in ignored `playground/` folders.
[Portfolio](../app-trials.md#application-portfolio)

Each app started in prototype phase. The lanes testing evolution froze their
local V1 image and generated client before installing and populating a
simulated production baseline. They built the candidate from the same real
path with separate artifacts. All installations and upgrades ran in PocketIC.

## Installed app results

| Portfolio app | Installed result |
| --- | --- |
| 3 · Used-equipment marketplace | An attempt-zero Takt checkout survived KEEP and resumed automatically. The retained receipt settled one debit. A two-subnet run preserved a known reply after its physical callback retired. [Report](xx3-equipment-marketplace.md) |
| 4 · Rental maintenance desk | Ashroot relationships and tied pagination held across KEEP. The original client read the full V2 page and made a fresh write, and V2 saw all 32 added nested labels. [Report](xx4-rental-maintenance.md) |
| 6 · Local history archive | Hylix KEEP preserved a partial 4 MiB replacement and the previous publication. The old client finished the upload and checked every byte. The large upload used the tested 2 MiB opt-in. [Report](xx6-local-history-archive.md) |
| 8 · Signed release registry | Independent signatures, 35 populated releases, two-page readback, mutation refusals, and the 400 KiB boundary passed. The app used registry Ed25519 and BLAKE3. [Report](xx8-signed-release-registry.md) |
| 9 · Community hall bookings | A failed restore retained the pause and deadlines. Successful KEEP rearmed the SDK timer, released the due hold once, and refused renewal at the exact deadline. [Report](xx9-hall-bookings.md) |
| 16 · Public purchasing archive | The old reader resumed through a real archive redirect, verified 109 records, and skipped a permitted informational action. The source preserved a refused pause and automatically reopened after successful KEEP. [Report](xx16-purchasing-archive.md) |

All six installed acceptance replays passed in independent PocketIC sessions
using the original prepared images and generated clients. The selected
SDK archives and installed skill contents were verified for each app.

## Release inputs

The packaging rehearsal used unified commit
`1c29a9069366f181132c536c70254059b7e9d501` and SDK tree
`4d9f32d805fc1d4330c27876c209f7a498eedd4d`. The tools archive independently
matched SHA-256 `bc98d468dfd102888ae1cfce246680776f04f261362ea2450ce7a238c43216a0`.
Its `SDK-SOURCE.json` matched all 1,645 recorded files and SHA-256
`445fcee2630af8413d91c1c0a0ab1eb4dcf7541ade34b2d525be2763dca2076c`.
The staging script verified 33 SDK archives at version 0.1.0. Each trial
resolved crates through the staged registry source replacement. It used a
private Cargo home and target and generated its own lock. The SDK packages
were staged locally for the rehearsal. [Archive staging](../../../../docs/building.md#rehearse-the-quickstart-release)

To prepare another local release rehearsal, run the stager at the pinned
revision with `--stage-consumers` for each retained `playground/xx*-wave5`
Cargo project. The purchasing archive's Cargo project is in `canister/`.
The app READMEs give their environment and replay commands. Use fresh paths
and treat rebuilt artifacts as a new rehearsal.

- Rust `nightly-2026-10-15`, compiler commit `7df81381d027710708209f36b98d11b1c88f8d2e`.
- Prepared canisters targeted `wasm64-unknown-unknown`. Generated clients used IC Wire 0.34.0 and Node 24.22.3.
- PocketIC 16.1.0 with executable SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The packaged Quickstart served as a control in a separate Git-free app. The
documented `gh skill install --from-local --agent codex --scope project`
installed the creation skill without Git. Its body matched the package and
the CLI added provenance in the front matter. Cargo selected 23 SDK archives
and IC Wire 0.34.0. PocketIC preserved all 33 seeded scores across KEEP and
accepted a fresh write. The prepared control Wasm SHA-256 was
`d77637c3e0058a0db954d3f309cbde7b90f4fcd1c0f6d884e62753f8aa1676`.
[Packaged consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

## What the next skill revision needs

- **Release availability.** Show which library crates can be used with
  registry Cargo dependencies. The signed registry reached an actual
  `publish = false` refusal for the SDK curves package. The SDK hash package
  has the same restriction. The retained app uses public upstream crypto
  crates and still exercises packaged persistence and Wire.
  [Signed registry report](xx8-signed-release-registry.md)
- **Copyable startup by engine and library.** The offline Quickstart works
  for Nyxus. Both Hylix apps assembled stable provider ownership, formatting,
  reopening and scoped services from several docs and source. The purchasing
  app reconstructed the typed Rechain root and Reactor scheduler host from
  shipped source. Marketplace needed similar wiring for a scoped Takt
  definition, and bookings combined the typed root with timer restoration.
  Put short runnable recipes next to their owning guides and let the skills
  point to them.
  [Archive report](xx6-local-history-archive.md) ·
  [Maintenance report](xx4-rental-maintenance.md) ·
  [Purchasing report](xx16-purchasing-archive.md) ·
  [Marketplace report](xx3-equipment-marketplace.md) ·
  [Bookings report](xx9-hall-bookings.md)
- **Generated client setup.** Show non-unit constructor encoding, principal
  conversion at the host adapter, and the matching runtime and codec. The
  Rechain recipe additionally needs the verified one-slot extension tuple
  for fixed payloads stored as bytes. Its direct named-payload recipe works
  with evolving roots. [Purchasing report](xx16-purchasing-archive.md)
- **Pinned compiler diagnostics.** The registry's named array length repeated
  the previously reduced native reflection codegen failure. A separate
  Ashroot Hylix const generic caused a wasm64 compiler ICE. Named retained
  records or equivalent literal widths were workable controls. The reports
  retain the observed paths and smallest changes for follow-up.
  [Native reduction](../wave-2/codegen-reduction.md) ·
  [Wasm ICE](xx4-rental-maintenance.md#what-the-agent-changed)
- **Build receipt boundaries.** Keep logs, caches and output outside the
  package source or explicitly declare generated directories. The independent
  Quickstart control and multiple apps prepared valid Wasm, then the builder
  caught growing in-tree logs. The builder could name the changed path in
  that error. Freeze the original app and test inputs until the corresponding
  full receipts have been verified.
  [Canonical build guide](../../../../docs/building.md#build-your-application)

The signed registry finding led to a separate release rehearsal covering all
SDK packages and the optimized crypto dependencies they select.
[Package publication follow-up](../release-replay/crypto-packages.md)

The Rechain recipe, builder diagnostic, runnable examples and compiler
workarounds were verified in a separate authoring follow-up.
[Release authoring follow-up](../release-replay/authoring-follow-up.md)
