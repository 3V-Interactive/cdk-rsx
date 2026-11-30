# Public purchasing archive

Astra 6.2 Max used the packaged creation, app evolution, and Rechain
evolution skills. The app publishes municipal award records, archives old
blocks, and builds a searchable index with the Rechain Reader. Shared
Reactor permits bound its maintenance calls. The lock selected 83 registry
packages, including 26 verified SDK archives. Source, frozen V1, and the
search demo stay in `playground/xx16-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

V1 published 40 awards and transferred 28 to a separate archive. Reader
KEEP retained its cursor at position 16 and all 16 searchable rows. Its
next fetch used the saved redirect and advanced directly through the
archive. A paused publisher with an outstanding archive acknowledgement
refused KEEP. After the acknowledgement and successful KEEP, both versions
could query the retained history.

The original generated client independently verified the signed tip and
every hash through all 44 records. Its award-only projection recovered 43
awards, including the two after the unfamiliar V2 notice. The complete V1
register stopped at that notice and continued from there after its own V2
KEEP. An altered archived record was refused by both verifiers, preserving
the reader's cursor, hash, and 16 search results. The original client read
a 534,838-byte bounded history page. The original pair and a cold rebuild
from frozen V1 each passed all six installed test groups.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `ac0e380f2f68cc04bf6609362296d68c31236a91352cc75f440a6b48df74abc0` |
| Prepared V1 wasm64 | `72838b8ea6273b96670fae632e1084193675aa43edae01043082a85345c648a4` |
| Prepared V2 wasm64 | `6cb389a8276a5353a41251744095dde1ca4bda2e7f91ff780996a901210d522b` |
| Original V1 generated client | `3c2458061bc3a382d965debb0cb453680c8ce1a4f656f4ec0eaba98fbf2b1dbe` |

## Authoring findings

- PocketIC's 60-second idle TTL ended the first V1 session during V2 build.
  The runner kept the later session alive by reading simulated time while
  awaiting the candidate. The cold rebuild retained a live populated V1
  through both candidate builds. [Archive timeout reproduction](xx6-local-history-archive.md#authoring-findings)
- The released loader checks live inputs and refused the frozen V1 after
  same-path V2 edits. The runner checked V1 inputs against its verified
  frozen source copy and kept the original output and completion checks.
  A shared historical verification path could remove this app glue.
- The full archive/Reader fixture is linked outside the tools bundle.
  A packaged recipe can join coordinator transfer, scheduler permits,
  saved redirects, and independently verifying the header commitment.
  [Rechain history evolution](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md)

Archive provisioning and polling stayed operator-driven. The local checks
covered history replay and KEEP. External deployment, cross-subnet behavior,
and performance were outside the exercise.
