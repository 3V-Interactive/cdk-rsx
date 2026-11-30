# Product recall registry

Sol 6.2 Max used the packaged creation and evolution skills, Hylix
Quickstart, and the Ashroot and Minima guides. A designated publisher
creates recall bulletins, and readers search by serial. V1 acquires one
stable-memory authority for Minima and opens Hylix through its virtual
image. Ashroot binds one private database with Hylix bulletins and Nyxus
serials. V2 retains bulletin storage, recodes the serial payloads into
Minima slots, and rebuilds the unique and reverse indexes. The lock selected
73 registry packages, including 27 SDK archives. Source, runner, frozen V1,
and notes stay in `playground/xx19-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

Six populated V1 bulletins contained 122 serials. A deliberate duplicate
index key trapped during recode. The original Wasm, entire stable image,
and all 122 old-client lookups survived. The old client then wrote a new
bulletin. Supported V2 KEEP retained seven bulletins and 126 serials.
Both generated clients wrote fresh records, reaching nine bulletins and
163 serials. A same-image V2 reopen preserved stable bytes, and a fresh
V2 install accepted a complete 32-serial publication. The original and
isolated rebuild reports both passed. The lane proved migration at this
population. The total upgrade budget at the 4,096-row app limit remains
unmeasured.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `e1b6332a92872e8f45e9a34bbc64302c09b07e76b611e16e6f5a287a061822d3` |
| Prepared V1 wasm64 | `984f677a7938e3f7a7bf716ecb98fbb9f1b6f43e7e5cd267fc7d07100a40fd1e` |
| Collision candidate wasm64 | `d190d02e60602007221cb5cccc07798e964c0b4b73fb17e7dc04828db23b1653` |
| Supported V2 wasm64 | `c63624b644fa0bd3b31aae4dae3c4b185fbb4f3a47808dfdc895df460e57ea5e` |
| Original V1 generated client | `991971cdf8bba0b4fda8e8d42b2b86ca648d07317baf1383e0d8e0521b6be538` |

## Authoring findings

- The app initially applied `?` to the outer `Database::atomic` call.
  The closure supplies a fallible result and `atomic` returns the success
  value directly. A complete call near the multi-row authoring guidance
  would make that signature easier to discover.
- Returning `ChildSlot::attach` directly from a conversion callback
  produced E0308. The callback needs `()`, and attach returns an optional
  displaced owner on success. The packaged two-statement example worked
  for this new child slot. Both compile failures came from app wiring.
  [Ashroot authoring](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#versions-and-migrations)
- The app verified the Cargo archive and staged file checksums alongside
  the builder's source receipt. The release guide could show how to extract
  the resolved registry inventory without copying registry source. The old
  artifact also needed frozen application inputs for same-path replay.
  [Purchasing archive reproduction](xx16-purchasing-archive.md#authoring-findings)
