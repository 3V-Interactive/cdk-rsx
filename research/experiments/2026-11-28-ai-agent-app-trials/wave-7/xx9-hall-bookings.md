# Community hall bookings

Astra 6.2 Max used the packaged creation and evolution skills, Nyxus
Quickstart, and the SDK's standalone timer API. The app has an interactive
desk for holding, renewing, moving, confirming, and cancelling hourly slots
in three halls. Its Nyxus owner retains receipts, slot claims, and a deadline
index. The lock selected 69 registry packages, including 23 SDK archives.
The agent checked 2,147 staged file hashes. Source, desk, frozen V1, and
notes stay in `playground/xx9-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

V1 froze 18 receipts, including 15 live holds. A same-slot race accepted one
claimant, and incompatible KEEP preserved the paused V1 image and index.
After the supported Wire-only upgrade, the original client read every
receipt and confirmed an existing hold. The timer registered from the
retained index expired booking 14 once, with no application update before
release. Twelve further ticks left the count equal. Renewal one second
before expiry preserved the booking ID. At the deadline, renewal returned
`HoldExpired` with both the timer-first and paused-timer orders. V2 added
the optional `hold_until_s` to its public rows and the original client read
the same populated page. A clean rebuild and an independent replay passed.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `86810faa25061dec1d5fd3368aacd31e885cc2e8b9bf2237c918c9b425f7c53e` |
| Prepared V1 wasm64 | `78dee820347ea6f3a4f2220aa5d5e1bc0e58b668019298a8f2ebc94a2d4b8e58` |
| Prepared V2 wasm64 | `55287333aa9ec0337017474482765b59bedd7255babbabb86aa8e9e1fb2ed8a7` |
| Original V1 generated client | `a99959a99b1bdcaed9ea4979bbcfda956bb66c5639ceed5f875dd978befd205f` |

## Authoring findings

- The public PocketIC process expired at 60 idle seconds while the
  candidate was prepared. A generated read every ten seconds kept the
  replacement instance active through both builds. [Forum reproduction](xx1-neighborhood-forum.md#authoring-findings)
- The initial `ic_wire::evolve::Fixed` import failed. The existing guide
  points to `cdk_rsx::wire::evolve::Fixed`. The host test also assumed the
  ordinary cap on the generated controller switch, which declares 64 bytes,
  and compared a null-prototype decoded record to a literal. Scope budget
  checks to the app methods and compare decoded fields in host assertions.
  [Wire evolution guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

The prototype retains historical receipts indefinitely. The local rehearsal
covered the retained deadline and Wire contracts. Storage conversion and
cycle-starvation recovery were outside the scope.
