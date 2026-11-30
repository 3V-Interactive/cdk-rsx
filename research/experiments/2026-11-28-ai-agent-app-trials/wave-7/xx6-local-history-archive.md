# Local history archive

Astra 6.2 Max used the packaged creation and evolution skills, Hylix
Quickstart, and the Collections blob-upload recipe. The app resolved 69
locked registry dependencies, including 23 checked SDK archives. The first
canonical build passed after about six minutes from discovery. Source,
frozen V1, fixture and runnable file CLI stay in `playground/xx6-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

The editor uploads replacements in 512 KiB chunks using the explicit 2 MiB
Wire profile in the large directions. Public reads pin the requested
revision. V1 froze upload 9 at 1,048,576 of 2,097,152 bytes. A deliberate Hylix
owner change failed admission with `root catalog rejected`, preserving the
installed module and stable-image digest. Supported V2 added the optional
`remaining_bytes` status field with the same memory catalog. The original
client resumed at the saved offset, read the prior revision through the
final chunk, and published the replacement. Both clients downloaded the
replacement byte for byte. The file CLI separately imported and exported a
real local fixture using the generated client.

The last exact-artifact replay passed all 13 installed check groups. They
included cancellation with a readable prior revision, unauthorized writes,
invalid chunk sizes and offsets, fresh publication, stale revision refusal,
and catalog capacity at 256 accessions. The first run and two repeats used
separate local instances. The final report and the retained artifact hashes
agree. The app supports one editor, one pending upload, and files up to 2 MiB.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `fae1bfed7b74809f53e38b6a4ffea006b2af06cbb9b84c58eb3d747bb80c9d39` |
| Prepared V1 wasm64 | `bdd2db7b542e551030c395ea33839056714573c70d95c556ef6b540b52cab437` |
| Prepared V2 wasm64 | `cb4fac73fb4d5ec18e11fd429f6d2fa7625abf2564f523819457d4b3523d5ce6` |
| Original V1 generated client | `863ce04354631def0b116083db35e1b5b05539047d171099dbf64dd227a3bf4a` |
| Recovered replacement | `b596778ac726597af2697ea1caab54686a3b091d140a393458394ffc9d86d484` |

## Authoring findings

- The public PocketIC process expired during the first candidate build at
  its default 60-second idle TTL. A lane-local launcher passing `--ttl 3600`
  let the populated V1 survive the build through both upgrade attempts. This
  is a second reproduction of the need for a packaged session TTL option.
  [Forum reproduction](xx1-neighborhood-forum.md#authoring-findings)
- The live-source verifier also refused the frozen V1 after the same-path V2
  edit. The app verified and loaded V1 at its original source path, then
  kept the original client through the V2 build. The release guide can show
  that ordering alongside the same-path requirement and compiler preflight.
  [Consumer KEEP workflow](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-a-supported-keep-candidate)
