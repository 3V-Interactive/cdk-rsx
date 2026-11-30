# Multi-branch library inventory

North and South publish immutable catalog snapshots under separate IC caller
identities. An inventory operator compares two exact revisions and reads only
the completed signed differences. Each branch owns a Minima `RatelessEncoder`.
One `RatelessDecoder` and one owner-private slot for the waiting North frame
retain reconciliation progress. Import, process and result pages use generated
IC Wire clients. Both publishers call one canister, and the app keeps the IBLT
symbols inside its own update messages.

## What ran

The packaged 0.1.0 tools built two wasm64 editions from 24 locked SDK archives
and IC Wire 0.34.0. The V1 prototype installed on the pinned public 16.1.0
PocketIC and accepted 1,024 IDs per branch, including 1,002 shared IDs.
Before editing V2, the rehearsal froze the original source and client at a
populated checkpoint. One pair had been processed, the next North symbol was
waiting, and South had advanced one bounded step into the matching symbol.
Both SDK dispatch callback counts were zero.

Same-SDK KEEP kept all 262,144 stable bytes and the original client read the
same round, versions and cursor. V2 emitted the optional tag-1 `next_step` in
that progress response. The original client finished the original round without
starting over. Both client versions read all 44 signed differences in pages
of 32 and 12, exactly matching an independent host set difference. The round
used 71 paired symbols. The full legal 128-ID request took 1,285 bytes and the
full 32-row reply took 357 bytes under the ordinary 400 KiB profile.

Checks also covered unauthorized operations, stale revisions, duplicate and
out-of-order inputs, the 1,024-ID catalog cap, and reads before completion.
The V2 client published two fresh 256-ID snapshots and the original client
read the resulting empty difference. Starting that round expired the old
round ID. A separate 82-difference run reached the 64-difference admission
limit, and the original client's read returned `NotComplete` with no rows.

The trial's `./replay.sh` rebuilt both editions outside Git and repeated all
installed checks in one continuously populated local canister. The original
and candidate clients reproduced byte for byte. The moved application and
Cargo paths yielded distinct Wasm identities. Compiler preflight matched
within each build pair. The clean replay report SHA-256 was
`5a3de368b2468278d3704ff6d5e8cb1dbfa292d621e51a42ba431b5107e7e2bc`.

The lane covered app-only KEEP, input and result bounds, and retained Minima
algorithm state. The operator drove updates directly. Peer transport, capacity
beyond the tested snapshots, and matched instruction performance were outside
the exercise.

## Developer experience

The consumer guide led to the bundled engine composition probe. Its sole
provider lifecycle supplied the working typed-root starting point. The Minima
README then led to the Rateless implementation for exact API and progress
rules. The first canonical build succeeded. The native descriptor pass warned
about an import used only in Wasm, and the Wire advisory suggested comparing
a packed list for wide IDs. The ordinary list already fit the app's measured
full payload.

Two host mistakes were corrected. `finishSessionReport` serializes ordinary
JSON, so the first runner's decoded `u64` values caused a `BigInt` error and an
empty report. The runner now normalizes those values before reporting. The
first live KEEP installed V2, then the host tried a `dispatch_paused` query
that the Takt example authors explicitly. The app uses the generated
`set_dispatch_paused` update and its callback counts. The frozen V1 loader
allowed an exact successful replay after correcting the host. These mistakes
did not require an SDK runtime change.

A small Minima authoring recipe could show the paired cursor from this trial.
Keep both immutable snapshot identities, handle `next` yielding no symbol
under a valid budget, save the first available frame owner-privately, and
finish advancing a pair before feeding the next. A generated-client example
that reports decoded `u64` values can also demonstrate converting `bigint`
for JSON. The app and replay are in ignored `playground/xx14-wave9/`.
[Minima API](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/README.md) ·
[Generated client value shapes](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) ·
[Dispatch switch](../../../../cdk-rsx/crates/cdk-rsx/docs/dispatch.md)

## Exact inputs

- Tools commit `54d3ff9285922b84f299f76e7eb477c5110c7598`, archive SHA-256
  `1ee9c7a4f06579d5496c0250e638ba1323582a8439079836ec78a8c857d8fd2f`.
- Cargo package staging commit `fada422b6aa81a64c22602a999b6f83daf6fafa0`.
  The application lock SHA-256 was
  `f2aa67cbb8b3a0386790e003fddc0c5103a7fd545969a301f5a3eb3559fcc7cf`.
- Public PocketIC SHA-256
  `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
- Original rehearsal checkout commit
  `5fe555ca5a0c83dd6a3705c6b6759f5eab28737c`. The two canonical manifests
  contain 2,007 source records each. The V1 and V2 source list digests
  (compact JSON with sorted object keys) were respectively
  `5430844e277f4e246806becd5201e644298c5fb6ab284a368af67f9bbfbed552` and
  `4d11a8db6ed2eacb7f13929e0efbcb4a940b7f3c6ce6974650ce374abccb5d1a`.
- V1 prepared Wasm SHA-256
  `19ab470b65c54520c08d7bf4d9bd7814e1c22ce0d58f27a9f237a503f05e33f8`
  and generated client SHA-256
  `71dcfada29e83c278ad7e83505b59e44eb695c03328c07e4503de6a1dfa85e7e`.
- V2 prepared Wasm SHA-256
  `567784d182802bf232e47a87fbbedd2f3f9094cda2f2a8d055b381f35abec5dc`
  and generated client SHA-256
  `31baf2a474296be6ebdc685f7b63742db06b16ca6bb153805a3805a119447164`.
- Stable checkpoint SHA-256
  `2e2c34488dfd2a8f7470d4901906470cd80590155c3d8f6869aa626ae573cd96`.
  The exact-artifact KEEP report at `run/keep-fixed-result.json` in the trial
  directory has SHA-256
  `6d0510936896e24fda71643e173bb2e13026dcdc8f0261f7d545d774c467ec08`.
