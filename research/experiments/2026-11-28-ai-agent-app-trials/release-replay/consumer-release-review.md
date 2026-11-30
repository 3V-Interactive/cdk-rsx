# Frozen exports and public consumer replay

The old exporter could copy edited, missing, and untracked SDK files while
stamping the committed `HEAD`. The regression test creates an isolated Git
tree, edits an SDK source, removes another, adds an untracked file, and changes
the example, host script, and shared guide. The bundle retains the committed
inputs and records their commit. The example manifests use the release profile
from the source workspace, and a facade-only app can stage its skill and guide.
[Exporter](../../../../tests/tools/rehearse-packaged-sdk.py) ·
[Regression test](../../../../tests/tools/test-release-docs.py)

An export from `bbda73f40f53cb202298fcd18dcf83d1e13de265` recorded 1,689 files.
The bundle-only export and full Cargo rehearsal produced the same archive
SHA-256 `aef2fcdd6606685a919478681beb98828747fdd90929258e14105c297c990e25`.
Cargo verified all 61 archives. A fresh Git-free Quickstart resolved its
dependencies from the staged archives and prepared wasm64 with SHA-256
`8ab5e103a28803bf73c166cf53e948810bf4ac0a3f006ab37797cd1b5fa9aeda`.
The public runtime passed KEEP with all 34 scores and fresh writes.

The combined SDK and tools code at
`35ec524b1b66e54d09d5f14ee991a85f1f037976` passed the same 61-archive
rehearsal and installed Quickstart checks. Its tools bundle SHA-256 was
`b3729e753dc8f3105023bfd2ae64f8c11a5d3b5a04ebcff4125d769ba240b5fd` and its
fresh prepared wasm64 SHA-256 was
`4b6c2953cf35d7b04fc23fcc6e5367f13da373a73aa14211767ffdd31be78918`.

The public Linux x86-64 PocketIC 16.1.0 executable has SHA-256
`b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db`.
The maintained generated-client runners verified and replayed the prepared
wasm64 examples from the staged Cargo archives at
`a24fde63b53d13ac3ce2fa940504b330c0c2b5d6`.

| Example | Prepared Wasm SHA-256 | Installed result |
| --- | --- | --- |
| Quickstart | `637792681197f2064b1adac2ddb876265cb620dc7ef3e9a9ec444a675d40a5c0` | 34 scores survived KEEP and accepted fresh writes |
| Hylix Quickstart | `d11738dbc5edb735764214bde35f917a7f79f2bd010d33171c22d7b6d63b840c` | The populated stable image survived KEEP and accepted a fresh write |
| Chat | `7d8138163327ad48a24a7fe582bf957c9d3f411b0fac781ae49b68b4a029049c` | A paused coordinated reply survived refusal and was consumed after resume. Drained KEEP retained the result and a fresh send succeeded. |

[Public PocketIC release](https://github.com/dfinity/pocketic/releases/tag/16.1.0) ·
[Consumer runner pin](../../../../tests/pocketic/consumer-pocketic.json)

## Coordinated reply during pause

Two populated local Chat canisters use the same frozen image and generated
client. The target holds a durable request in its Reactor inbox while paused.
The test pauses the source and resumes the target. The target commits the
message and sends the business reply. The source now has one inbound frame,
one outstanding completion address, and a Pending workflow with zero SDK call
and timer callbacks.

The old image refuses KEEP and preserves its module, Running status, pause,
transport and workflow state. Manual resume consumes the retained reply, and
the target history still contains one message. A subsequent drained KEEP
retains that history and send result. The original client submits a second
send and observes its completion. This also passed on the qualified benchmark
binary with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The registered `integration:chat-lifecycle` task also passed with a fresh
checkout build from `bbda73f40f53cb202298fcd18dcf83d1e13de265` and prepared
Wasm SHA-256 `627e2bd8b760f99c82d279a078f17125e467588b235aca7a10607afb0c8cfdd1`.
The public replay uses a separate, explicitly pinned executable.
[Installed Chat runner](../../../../tests/pocketic/rrt-chat/run.mjs) ·
[Dispatch guide](../../../../cdk-rsx/crates/cdk-rsx/docs/dispatch.md)
