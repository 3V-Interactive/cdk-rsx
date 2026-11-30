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
