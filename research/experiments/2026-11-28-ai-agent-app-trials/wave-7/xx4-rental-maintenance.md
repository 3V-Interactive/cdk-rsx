# Rental maintenance desk

Sol 6.2 Max used the packaged creation and evolution skills, Hylix
Quickstart, and the owning Ashroot authoring and engine guides. The app uses
Ashroot on Hylix, with composite indexes for rental and contractor queues.
Tenants file repair requests, managers assign them, and contractors record
resolutions. The lock resolved 70 registry dependencies, including 24 SDK
crates, and the agent checked 2,191 staged file hashes. Source, runner,
frozen V1, and notes stay in `playground/xx4-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

The agent populated V1 with 22 orders and added a tagged optional
`next_action` to V2's nested response rows. The 262,144-byte Hylix image
matched byte for byte immediately before and after KEEP. The original V1
client decoded the full 16-row, 68,142-byte V2 page. V2 read the new field
present on each row from the same bytes, and absent on the old page. The
secondary page and indexes preserved their order. After the upgrade,
`Restrict` refused rental deletion and `SetNull` cleared 20 contractor
assignments without losing order history. Role refusals and a fresh work
order from filing through resolution passed. An independent run of the
README command passed on a fresh local instance.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `32d2e089095fbe8f41a89770fd89b2e7b0e56cb3322fe2f2ad3f4475c4055796` |
| Prepared V1 wasm64 | `db73da83dbbc36ff6f6832b8a59549b0429a8e09a3404ba2363ac683d9518ee0` |
| Prepared V2 wasm64 | `82deda5ebcf9aacea65208f2d384ce4b81bd5e0e4684a0335a368bdc86c2e8fa` |
| Original V1 generated client | `7a6992289a7881d54f5c750fdf8130d18f1ab7f506419f7b2e1fa92ce385ef5d` |

## Authoring findings

- The packaged Hylix example supplies stable-provider startup and restore.
  The Ashroot package's tests supplied the table and engine pieces. An
  installed example showing an opaque Ashroot database, Hylix write
  ownership, and a foreign action after KEEP would join those steps.
  [Hylix and Ashroot guidance](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/engines.md)
- PocketIC expired after 60 idle seconds while V2 built. Read-only rental
  queries allowed a subsequent 77-second live hold through KEEP. The
  same-path V1 verifier also encountered the expected changed source
  diagnostic. The runner verified V1 against the earlier populated freeze
  and kept live-input verification for V2. [Archive reproduction](xx6-local-history-archive.md#authoring-findings)
- Initial Cargo setup lacked `src/lib.rs`, and the first Bash launcher had a
  quoting error. Both were local app fixes. The first canonical wasm64
  build passed roughly ten minutes from discovery.
