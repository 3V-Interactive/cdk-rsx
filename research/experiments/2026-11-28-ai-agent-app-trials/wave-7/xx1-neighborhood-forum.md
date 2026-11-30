# Neighborhood forum

Sol 6.2 Max used the packaged app-create and app-evolution skills to build new
resident posting, replies, moderator closure, and a paginated public board.
The app uses Store and Nyxus with a typed root. Its lock selected 69 registry
packages, including 23 SDK archives. The lane verified the matching archive
checksums and the unpacked file hashes. Source, demo, and detailed notes stay
in `playground/xx1-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

The first native check and canonical build passed. The agent populated and
froze a simulated production V1 before adding an optional `viewer_can_post`
tag to V2's board reply. The owner declarations, dependency lock, build
paths, and compiler policy stayed equal across the rehearsal. Both the
original installed run and an independent fresh PocketIC replay retained
22 threads and 17 replies. The board included a full 16-row page tied on UTC
day, and a full thread reply was 105,290 bytes. Both clients decoded the same
V2 frame. The new client saw present `true` for a resident and present `false`
for a visitor. Fresh post, reply, and close operations and access, malformed
input, and closed-thread refusals passed.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `4c6fabd0c0e3534c003fdfa5ce878f6471f02053985fc5c902bd16435ce3cc21` |
| Prepared V1 wasm64 | `5b7096a21a4b9d9080c3dc19ec294751e83cc35657c497688d57cb3ae978b9e2` |
| Prepared V2 wasm64 | `367adae8cfa4abc7434d58309dedabd12ff29dd9286ce355e162d803abcc743f` |
| Original V1 generated client | `a87a071e1a7c65a846ccc63b4f5ec2298177d28c93881c1a12ff5214a7af91c5` |

## Authoring findings

- The public PocketIC server's default `--ttl` is 60 seconds since the last
  finished operation. The first populated V1 instance expired while waiting
  for V2, and the next generated call failed with `ECONNREFUSED`. The agent
  reseeded frozen V1 and kept it running for 100 seconds using board reads
  every 15 seconds. Exposing the existing `--ttl` option for long local
  rehearsals could remove the need for polling reads.
- Build verification checks live source paths. After same-path V2 edits,
  the V1 manifest reports changed inputs even though its prepared outputs
  remain frozen. The trial verified V1 before editing, kept its source
  archive, and ran compatibility preflight and output checks against the
  original artifacts. A packaged frozen-baseline recipe should point to
  the existing archive, completion marker, and checksums. [Consumer KEEP workflow](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-a-supported-keep-candidate)
- Generated decode returns records with a null prototype. An assertion
  comparing a decoded pause status to a literal failed despite equal fields.
  The runner now checks the decoded fields. A small generated-client example
  can make this host behavior visible.

The installed exercise covered a Wire-only change with an unchanged memory
catalog. The app's maximum collection capacity and incompatible catalog
admission were outside the rehearsal.
