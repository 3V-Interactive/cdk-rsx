# Wave 7 tooling and example follow-up

The original consumer artifacts came from the 61-archive stage at unified
commit `9bb086a9e2f57c54090861d06261638916d4cba0`. The follow-up changes the
host runner and authoring material. The original historical artifacts
exercise verification without a rebuild or a rewritten receipt.
[Wave 7 release inputs](overview.md#release-inputs-and-control)

## Local server lifetime

The packaged session helper accepts an optional `idleTtlSeconds` for a
locally launched PocketIC. The host runner copied beside the app
accepted the public PocketIC 16.1.0 binary and ran the original packaged
Quickstart without access to the harness benchmark config. KEEP retained 34
scores and accepted fresh writes. Using `idleTtlSeconds: 90`, a separate
session was still reachable after 62 idle wall-clock seconds. Replica time
stayed at its seeded value. The server binary SHA-256 was
`b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
[Local session options](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-a-supported-keep-candidate)

## Frozen V1 artifacts

The host loader verifies the original completion marker and a saved
manifest SHA-256 before checking source and artifact files. It resolves only
application sources from the frozen directory. The SDK, tooling, packaged
dependencies, receipt and generated outputs still verify in place.

| Original V1 | Manifest SHA-256 | Files checked |
| --- | --- | ---: |
| Local history archive | `e091f2dc7f4d8ca9a74ccfaa71ee50730e267b65d1595e8b64a4ff70f6dab1db` | 1,640 |
| Public purchasing archive | `4e638c1a3f3661c961348316939fe92ad0a2ff4cab971d45cd693b21ff0b3860` | 1,643 |

The live verifier refused both manifests after the application source changed
at the build path. The frozen loader then verified the original V1 Wasm and
bindings. Eight host tests covered successful loading, pin and marker
refusals, a changed frozen source, a symlink escape, and changes to SDK,
tooling, registry and generated files. The supplied fixtures continue to
verify candidate outputs against their live inputs.
[Host verification tests](../../../../tests/pocketic/verify-build.test.mjs)

## Authoring guidance

The Minima guide now gives the storage argument to the DDSketch constructor.
The release guide shows both Wire constructor tuples and links to the existing
decoded-record assertion. The Wire guide distinguishes the raw frame-cap
error from the decoder budgets. Store documents a byte-tagged optional
collection descriptor. Takt documents the distinct generated signatures for
local operations and handler methods.
[Minima collections](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/README.md) ·
[Wire limits](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) ·
[Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#retain-a-tagged-enum) ·
[Takt authoring](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)

## Examples from the tools bundle

The release exporter projects four maintained fixtures with registry-only
manifests. The test used the `6e0eef05c60e31b2da33aef8f60e6ffed9f5ac0a`
fixture and tools tree with the example export patch applied, the original
Wave 7 crate archives, and public PocketIC 16.1.0. The extracted tooling
archive SHA-256 was
`28823f87231842c04fd25ead9396076e0d41b6be0a371fe1707171bf8c79f9d6`.
Each example used its generated client from the copied host directory.

| Example | Installed checks |
| --- | --- |
| `ashroot-mixed` | 32 rows per table and all indexes survived KEEP with identical stable bytes. Restrict and Cascade passed after restore. |
| `reactor-peer` | The peer handled the exact notification, the sender decoded its ACK and released its permit, and fresh delivery passed after KEEP. |
| `takt-pending` | V1 retained a queued send and a known reply through revision2 KEEP. The request sent once and the reply completed without a resend. Failed restore preserved the paused image. |
| `rechain-archive-reader` | The Reader resumed its saved archive route after KEEP. The original client verified mixed history through the signed tip and refused an unknown required action. |

All 20 installed check groups passed across six prepared images. Takt and
Rechain V1 and V2 also matched their compiler policy in KEEP preflight. The
runner checks use Cargo's explicit `default` feature where declared and pass
a JavaScript number array to the generated scalar-list input. The Wire guide
identifies the separate `Uint8Array` representation for byte buffers.
[Runnable examples and commands](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#runnable-examples)
