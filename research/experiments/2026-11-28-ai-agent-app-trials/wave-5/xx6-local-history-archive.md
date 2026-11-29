# Local history archive

A controller assigns an editor who can stage, publish, replace, or cancel an
audio recording. Readers page the current publication by version ID. The
private Hylix owner retains blob parts, the next write offset, and the
publication. It combines the parts with a 64 KiB scratch buffer and retires
abandoned handles explicitly.

## Installed rehearsal

The Git-free app used 23 staged SDK archives, IC Wire 0.34.0, and the packaged
creation and evolution skills. After prototype verification, the agent froze
the prepared V1 image and client and populated the simulated production
baseline. V1 published 524,319 exact bytes and then wrote the first 2,093,056
bytes of a 4 MiB replacement. Readers continued to see the earlier version.

The default-profile normal upload admitted a 393,222-byte frame. The installed
endpoint refused a raw 409,606-byte frame before mutation. The file-direction
opt-in admitted a 2,093,062-byte frame with 4,090 bytes of remaining Wire
headroom. Download replies kept the ordinary profile, including full 256 KiB
pages. Both profiles used the SDK's default allocation allowance.

The controller manually resumed one earlier pause. During the later pause an
invalid Wasm upgrade left the old image, pause, and draft in place. V2 passed
compiler-policy preflight and Running KEEP. A restore assertion verified that
dispatch had reopened before service startup. The original client skipped
V2's present tagged status slot, completed the draft, and read back all
4,194,304 bytes over 16 pages. The V2 client observed the slot absent against
V1 and present after KEEP. The replay also refused unauthorized edits, a
duplicate offset, stale IDs, premature publication, and a read beyond EOF.

The refused upgrade was an invalid Wasm control. Both images used the same
Hylix contract, and the controller observed zero callbacks. A second installed
replay from the verified original build paths passed.

## What the agent changed

- Translating the Nyxus Quickstart literally produced `expected Record<Data>`
  and missing field errors. The agent switched to `hylix::create`,
  `hylix::binding`, and `Store::with_hylix`, and used the shipped source to
  acquire stable memory and format or reopen the arena. A compact Hylix
  provider, owner, startup and restore example in Store authoring would give
  the creation skill an offline path to the same recipe.
- The first build captured a growing app-local log as a source input. The
  canonical builder refused publication. Moving run output outside the app or
  declaring its directory with `--generated-dir` resolved the failure. The
  Wire guide's byte adapter, distinct frame limits, and envelope headroom
  were sufficient for the large upload design.
  [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
  [Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

## Replay inputs

The ignored `playground/xx6-wave5` app contains `README.md`, `NOTES.md`, and
`test/rehearse.sh`. Run that script in a Git-free copy with `RSX_SDK`,
`RSX_SOURCE_CONFIG`, and `POCKET_IC_BIN`. The script builds both feature
variants from the same real source path and uses separate artifact directories.
[Common release and tool identities](overview.md#release-inputs)

- Cargo lock SHA-256 `79acf7fe5acf28f02d96f8a7f7729a7fa7dba7716bc82d36082e04d3863edd99`.
- V1 Wasm SHA-256 `83184a11efb5c3833713aad7471c9c444c0c48045674e4b3d22c88a8ca91fc3f`.
- V2 Wasm SHA-256 `2d508ea6316dcf5aa0be27f1dc49fc0a54cafe59b46161f90c8c19d7841bcdb0`.
