# KEEP with a queued Reactor reply

The marketplace trial reached a paused canister with zero physical callbacks,
an accepted Reactor response, and its Takt call still pending. The installed
image refused KEEP under its existing drain policy. A later installed image
can opt into keeping the reply and the original Takt execution together.
[Marketplace trial](xx3-equipment-marketplace.md)

The opt-in matches each first-attempt call to one unread Reactor response
using its saved address, producer and route. It validates the unchanged
workflow definition, attempt, deadline and logical count. The old root
detaches the transient watches and drivers. The new root attaches the same
definitions and rebuilds the watches before starting Reactor. Reactor retains
its inbox order and Takt uses its usual deadline and response mapping. The
saved requests, deadlines and inbox frames stay in their original records.
[Takt KEEP contract](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md#keep-a-queued-reactor-reply) ·
[Reactor admission](../../../../cdk-rsx/crates/cdk-rsx-reactor/src/transport.rs)

The checkpoint requires exclusive Takt ownership of the matching watches. It
refuses requests still awaiting a reply, already-deposited completions, retry
and uncertainty state, pending events, subscriptions, unrelated transport,
and physical callbacks. A response with unusable application bytes can still
require the workflow's normal reconciliation. The installed image must
already support the checkpoint.

## Rehearsal

The maintained Chat runner installs two canisters and pauses the source
while its response arrives. The default build refuses KEEP and settles
the reply after manual resume. The opt-in build refuses KEEP while it
still lacks the reply. After the reply arrives, a fixture-only candidate
traps after reattaching the watches. A read-only query confirms V1 and its
pause survived, and the original client settles execution 0 on manual
resume. A separate populated source upgrades while Running and reports
V2 with dispatch enabled before any manual resume. The original generated
client reads execution 0 and submits another delivery. Both runs preserve
the original request count, peer processing count and first message.
[Maintained Chat runner](../../../../tests/pocketic/rrt-chat/run.mjs) ·
[SDK callback refusal control](../../../../tests/pocketic/dispatch/pause-lifecycle.mjs)

The attempt to test restore rollback and successful installation back to
back on one source hit the public replica's install-code instruction limit.
Independent populated sessions let each path run with the ordinary limits.

Run `python3 tools/test.py run --task integration:chat-lifecycle` with the
repository's pinned toolchain and local PocketIC. The task builds the
ordinary drain image, opted-in V1 and V2, and a restore-trap candidate.
Both policies also passed after the virtual clock advanced 61 seconds
with the response queued. The comparison verifies late reply settlement
through both policies. The fixture records the resulting workflow and
peer state.

## Qualified inputs

The native suite passed 57 Reactor and 20 Takt tests on the same runtime
overlay. The five Chat runs passed on the public Linux x86-64 PocketIC
16.1.0 executable. The frozen unified base was
`6e0eef05c60e31b2da33aef8f60e6ffed9f5ac0a`. The only source overlays were
the five-file Reactor/Takt patch and the Chat fixture edits.

| Input or artifact | SHA-256 |
| --- | --- |
| Reactor and Takt source patch | `a08448b091898f02d12be2132983a239fd26372574e18917c4df67ae289969f5` |
| Chat fixture source and runner patch | `419facf8cb97dc723d7654259d7fa3c41ac7f8101727a4c083a2b619777f3522` |
| Ordered manifest sources, sorted JSON keys with trailing newline | `7a696a5e9e6ec9203ec74ff870ff477f1c6d8c4c3868eb5d4ba3acbbfa018741` |
| Tests workspace Cargo.lock | `5b5863c9269506591ced5a7ab797c8a011a43fa397da8b44094e9c0a60e3058b` |
| PocketIC executable | `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db` |
| Prepared default Chat Wasm | `719c4cf86906b688c3ceb8a8bc18e72a249251e5eb863973ca9e9c87c0ecec7d` |
| Prepared opt-in V1 Wasm | `a98d3b1e95ea11c5738b6c9220ce066bdf9ba7cd54b964fde874a239c0307493` |
| Prepared opt-in V2 Wasm | `6dff64f2c31e968f67ce395b789081c6d21ac5c4e87196fd59f2423c0fd342e5` |
| Prepared restore-trap Wasm | `4aa94fe565766082b8679583cfd60d38e17a4b0dd52e69397b5b40b1aa99ed90` |
| Generated codec shared by V1 and V2 | `a2b46dfb80c97347f131c25634f449ed215224c11b033622ce15baf379bb490a` |

The separate dispatch-pause replay passed all five checks on the repository's
pinned PocketIC. It exercised live callback refusal, manual resume, rollback,
automatic resume, and exact handling of the queued request and known reply.

## Matched Heavy16

The control was unified commit `6e0eef05c60e31b2da33aef8f60e6ffed9f5ac0a`.
The candidate applied only the five Reactor and Takt source edits from the
runtime patch above. Both canonical builds recorded the same 1,692 input
paths and the same compiler, flags, and Wire descriptor. The pinned rustc
revision was `7df81381d027710708209f36b98d11b1c88f8d2e`. Both runs used the
repository benchmark PocketIC executable with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The benchmark exercised normal dispatch. The installed Chat replay above
exercised the opt-in upgrade path.

| Metric | Control | Candidate |
| --- | ---: | ---: |
| Finished workflows | 19,200 | 19,200 |
| Workflow steps | 594,000 | 594,000 |
| Task attempts | 202,800 | 202,800 |
| Physical calls | 2,418 | 2,418 |
| Replicated instructions | 96,002,430,549 | 96,002,430,549 |
| Wasm page-access instructions | 47,787,360,000 | 47,787,360,000 |
| Workflow p95 latency | 11,400 ms | 11,400 ms |
| Wasm memory capacity | 504,365,056 bytes | 504,365,056 bytes |
| Stable memory capacity | 0 bytes | 0 bytes |
| Prepared Wasm | 2,410,023 bytes | 2,418,368 bytes |

Both audits checked 44,216 trace rows across 48 rounds. Simulated time and
workflow latency matched. The maintained comparator passed with zero warnings.

| Evidence | SHA-256 |
| --- | --- |
| Exact workload | `df91100ee622f830509a6ce8c4c3e3c96d1942d012b655a5c5c9446c0b1f67bf` |
| Control source closure | `c684006daf8da0c600e1a2b2aac8bb33d6ceb81f812e776a09f0a50733947a76` |
| Candidate source closure | `dce972d10c939291957d93221b233f4ed002be479eb6be1049d389b744fb18c3` |
| Control prepared Wasm | `560a8257f2704cd912f27b66dd018d14a2b4c49c1f3fa2a31689ae422cce5f92` |
| Candidate prepared Wasm | `a5514bce0971dd5a90ed0ef3836822f2eb00b39856070e3e85b0bda8fb8dff8b` |
| Maintained comparator report | `2f9a19556fda332777235df7d6f39fcf91e7b73fade70cd1aa1b509bd254ca34` |

The IC source review followed physical callback dispatch, global timer reset,
and rollback at the PocketIC release's recorded IC revision. The installed
test and benchmark separately pin their exact executable bytes.
[Pinned callback dispatch](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/execution_environment/src/execution/response.rs#L1114-L1117) ·
[Pinned timer reset test](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/execution_environment/src/canister_manager/tests.rs#L2753-L2797) ·
[Pinned install rollback](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/execution_environment/src/execution/install_code.rs#L878-L929)

## Replay with package scope changes

The integrated build started at `a2abcb03bff383a2b2b98880225c706b7353cc09`
and applied the working SDK and fixture patch with SHA-256
`30058cd990e17dd3024bd1f25d4b0524a72610cc57c4a1baa93b09fa9d67c8cc`.
The test harness built and verified all four images on the benchmark pin.
The earlier combined runner then hit `CanisterInstallCodeRateLimited` at
its second installation on the same source canister. The final runner reused
those four verified images in five independent PocketIC sessions. Both default
drain controls, both successful queued-reply upgrades, and the restore-trap
rollback passed.

| Prepared image | SHA-256 |
| --- | --- |
| Drained policy | `4e2ebe45680f26e8c45715c0f390cc66cdbfe19c8a573595ac8c57566caaed0a` |
| Opted-in V1 | `b89bc210d5bb59fcf40b2f5e000c819b093fe846c6f2b75873c2e1f238ef3931` |
| Opted-in V2 | `c643c28c53c40a2908f546093acdcff6e89c42ea9cc773ac4dd81a0f4aa669da` |
| Restore-trap candidate | `d1db1b9f9dbf198e85af350a3e060786de2b8d7fbd08a04fe480897fa6fd4a7f` |
