# Second round of SDK application trials

The six original agents rebuilt their applications in separate ignored
`playground/xx1-round2/` through `playground/xx6-round2/` directories. Each
kept a local `notes.md` and an authored report in this experiment. The first
wave and its replays remain available for comparison. [Experiment portfolio](../app-trials.md)

## Method

All six lanes used the SDK and guides archived from PR commit
`b66884df99ae6b82bb223dcebb92707ab293f2bf`, SDK tree
`a017cd90e260974bdc499d45ee174825e5827c2b`. We compared all 1,623 archived
files to their Git blobs. Each lane had its own Cargo home and target, fresh
artifact and result directories, and the pinned `nightly-2026-10-15` compiler.
The installed tests used PocketIC 16.1.0, SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Agents started from current guides and maintained examples and recorded prior
knowledge or reused snippets where relevant. Private Cargo homes were seeded
with dependency archives from the first wave. These are repeat builds by
experienced agents under a warmer setup. Use the timings to locate time spent
inside each run. The isolated controls below measure specific changes to the
tools under the same inputs.

## Installed results

Each rebuilt app passed on prepared wasm64. Three lanes generated separate V1
and V2 clients and decoded the same live V2 replies with both.

| App | Result |
| --- | --- |
| Neighborhood forum | Populated Nyxus KEEP preserved discussions and accepted new replies. V1 read V2 with a present tagged field, and V2 could also call a separately installed V1. The maximum page carried 20 replies of 2,000 bytes each. [Forum](xx1-forum.md) |
| Cooperative grants DAO | A frozen electorate, unique ballots, authorized one-time payouts, and three independently verified Rechain commitments passed. The final payout followed a populated KEEP. [Grants DAO](xx2-grants-dao.md) |
| Equipment marketplace | A mock ledger committed a debit, then returned an unusable reply. The original order remained pending after transport drained and blocked KEEP. An authorized receipt settled it once, and drained KEEP preserved the paid state. [Marketplace](xx3-marketplace.md) |
| Rental maintenance desk | Hylix KEEP preserved table data and relationship rules. The same 76-byte V2 reply decoded with both clients while V2 exposed its two present nested labels. Both clients decoded the 2,721-byte maximum page within the stated bounds. [Maintenance](xx4-maintenance.md) |
| Community tool library | A delayed return was rejected after Minima slot reuse. Two active loans and all 196,608 stable image bytes survived populated KEEP. The original client still read the loans and V2 accepted new writes. [Tool library](xx5-tool-library.md) |
| Local history archive | A partial Hylix upload resumed after KEEP and published the exact 262,144 replacement bytes. The old client skipped a present V2 tuple slot while the new client read 196,608 outstanding bytes at the same checkpoint. [Archive](xx6-archive.md) |

## What changed for agents

- The documented standalone lockfile and both manifest fetches worked with
  the seeded caches. The empty-cache control below verifies the improved
  recovery hint under actual failure. [Build guide](../../../../docs/building.md)
- The forum and maintenance agents used `Fixed<Option<…>>` on their first
  native check. The DAO used the named schema plus `createPayloadCodec` to
  verify standalone Rechain payloads. Familiarity helped, and the reports
  identify the recipes they could now follow directly. [Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) ·
  [Evolution guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)
- The marketplace avoided its earlier retained-enum compile failures with
  the new Store recipe. The tool library initially missed the recipe when
  looking from the Minima side and recovered by searching for the compiler
  error. A Minima cross-link and a direct dependency checklist would help a
  future skill lead agents to this pattern before memory declaration. [Store authoring guide](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#retain-a-tagged-enum)
- The marketplace harness still needed to normalize a null-prototype Wire
  record for strict comparison. The installed Rust probe also confirmed that
  a two-byte tuple exceeded a 1 KiB allocation allowance but fit at 32 KiB
  under the same 128-byte encoded cap. The maintenance lane used separate
  encoded and allocation ceilings for a live maximum-page fixture. [Marketplace](xx3-marketplace.md) ·
  [Maintenance](xx4-maintenance.md)
- The DAO still hit a `table!` field-order error and a transitive Ashroot
  reflection error. Its report gives the accepted field order and the
  `module_memory!` change at the ancestor. The archive report supplies the
  steps for a minimal resumable Hylix upload example. [Grants DAO](xx2-grants-dao.md) ·
  [Archive](xx6-archive.md)
- Local `cargo package --no-verify` probes found missing internal dependency
  versions for Ashroot and Minima. Both libraries are outside the earlier
  23-package Quickstart rehearsal, and these six apps built from the archived
  checkout. [Maintenance](xx4-maintenance.md) · [Tool library](xx5-tool-library.md) ·
  [Package rehearsal](../release-replay/packaged-quickstart.md)

## Offline dependency diagnostic control

Compared the canonical builders at wave-one commit
`1d8ed59866a47dcd54c332e4790356524873f15a` and PR commit `b66884df9`.
Both received the same app manifests, pinned toolchain, `--offline --locked`
options, and an empty Cargo home per case. A standalone app with a locked
`serde = "=1.0.229"` dependency reproduced the initial app-metadata refusal.
A second app without registry dependencies got as far as the SDK workspace
metadata refusal. The app path contained spaces.

| Failure stage | Wave-one builder | PR builder |
| --- | --- | --- |
| App metadata | Displayed Cargo's missing-package message. | Kept Cargo's message and printed `cargo fetch --locked --manifest-path …` for the app, with shell quoting. |
| SDK workspace metadata | Displayed Cargo's missing-package message. | Kept Cargo's message and printed that command for the SDK workspace manifest. |

All four attempts refused the build and emitted no completion marker. This
verifies the diagnostic independently of the agents' warmed caches.
[Builder](../../../../cdk-rsx/tools/build-app.py) ·
[Build guide](../../../../docs/building.md)

## KEEP failure and builder fix

Three lanes independently saw a valid initial install followed by a
`root catalog rejected` trap on populated KEEP. The forum, maintenance
desk, and tool library traced their first failed pairs to different
`--remap-path-prefix` orders for the SDK and Cargo home. Those paths had
equal length. The pinned builder populated the remaps from a Python set and
sorted only by prefix length. The ABI compiler identity hashes the ordered
Rust flags, so the permutation alone changed admission. A common Python hash
seed stabilized each trial pair at the original SDK pin and the installed
checks passed. The lane reports retain the failed attempts and controls.

The builder now keeps prefix-length precedence and orders ties by logical
path and then physical path. A regression test varies four Python hash
seeds with equal-length roots. For the installed control, we archived the
same SDK and applied only the builder fix. We used the fresh round-two forum
with dependency paths pointing to that archive and staged its SDK and Cargo
roots at an equal length of 75 bytes. Seeds `0` and `1` gave different
orders under the old builder in those exact paths. With the fix, canonical
V1 and V2 builds under the two seeds produced identical ordered Rust flags
and matching effective policy identities. The compiler identity was
`3e77e830b60a7b28e4ad3df86e2130739d2b0806a6134b63338b66264ed8ba40`.
The V2 feature changed its compatibility context as expected.

PocketIC installed V1, upgraded its populated state to V2 with KEEP, and
passed all five forum check groups including old-client decoding of a live V2
reply and V2-to-V1 requests. This test qualifies a pair built with the fix.
Previously built Wasm keeps its original compiler identity and remains subject
to normal KEEP admission.

| Control input or artifact | SHA-256 |
| --- | --- |
| Patched `build-app.py` | `f589fc5f59f5f4ce8264a3e4d2fbdb9c5ba53f31f6db0fc773bcd56aba482093` |
| Shared source inventory | `c9bf7a995ec8fdb53cb61f53b85c819343f7a058e7fa37b92cd0c5cbc39683cb` |
| Prepared V1 Wasm | `5a7397e31f039b9a651cd99535a6b805200204ea833a941e21abc887f442068e` |
| Prepared V2 Wasm | `775305717725f7974d965e3ffd46c2b8ea15a0ca585ee83ed4a8f5c36a0d3254` |

[Builder fix](../../../../cdk-rsx/tools/build-app.py) ·
[Regression test](../../../../tests/tools/test-build-app.py) ·
[Forum control](xx1-forum.md) · [Maintenance control](xx4-maintenance.md) ·
[Minima control](xx5-tool-library.md)
