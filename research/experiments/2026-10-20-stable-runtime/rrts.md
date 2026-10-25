# RRts stable port

Source control: native RRT at `fc8ea8ef`; separate workspace and package namespace
under `rrts/`. The initially supplied native Heavy16 receipt used
`c3346bd1f09908392f59d76fb5b38f81473df6252c66237902320a44728ac328`.
The final matched native control was rebuilt with the current SDK and is
`d24e60873685546bf669165c34d567afa893906ae665f03591532a7646719ac3`;
the comparison below uses that final control.

## Placement inventory

| Owner | Stable representation |
| --- | --- |
| Root, flows, reducer, configuration, admissions | Fixed stable records and stable admission vector |
| Takt runtime | Fixed counters, metrics and stable tracing map |
| Workflow | Stable execution map, result/physical sets, ready/call/coordinated queues and wake map |
| Execution | Fixed record, uniquely owned stable node-table cell and trace queue, stable immutable input/status payload blobs |
| Node and task | Fixed records with stable payload, request, child-ID and join-result handles |
| Reactor runtime | Stable scheduler indexes, ready queues, delayed maps, send keys and counters |
| Reactor transport | Stable peers/lanes/incoming/outgoing records, completions, topics, publications and recipient sets |
| Rechain | Stable chain map, append-only block vector and exact immutable block bytes |
| Participant replay | Stable identity map and ordered expiry set |

The existing Store directory and opaque module/child attachments remain retained
kernel descriptors. Their count follows statically attached modules, not jobs,
payloads, blocks, peers or queued messages. All growing domain state is in the
one stable arena attached to the existing Store frame. KEEP preserves this tiny
kernel anchor, and a full business/physical-transport drain remains mandatory.

Immutable workflow data/error contracts are frozen typed owned records. IC Wire
0.5 serializes each admitted immutable payload into a reference-counted stable
blob. A query/handler decodes just that payload into transient owned buffers;
mutating a handler's fresh result cannot change previously admitted bytes.
Requests, routes, timestamps, expiry, memo and encoded arguments are captured
before dispatch and retries retain their original stable bytes.

Stable owning carriers have no public inert `Clone`. Trusted private row
snapshots use an explicit unsafe codec boundary. Additional persisted edges
require `share`; removed/displaced owners are retired through their compiled
record contracts. Node/task/execution replacements compare their concrete
owning fields, and local replies created and consumed in one turn require
separate disposal of their unpublished temporary owners.

Prepared native calls own exact transient request DTOs before spawning. Reactor
encodes its outgoing batch while the Store capability is active; the future
carries the resulting packet bytes. Lazy stable handles must not be accessed
after an actor frame ends or across an await.

## Qualification status

Implementation and actual IC qualification are separate. The canonical final-2
artifact is `3080b0ed4e757855b663193088d3af3232a187310f132937a1e1746bff92dce1`,
built from `c99ce21f` after the complete native test port. All 542 recorded inputs
stayed unchanged during the build, and its public Wire schema equals the native
control. A fresh complete matched Heavy16 run passed exact-work and before/after
source checks. It reproduces the prior final-1 artifact `fa431f1d…` instruction,
function, page, round, latency, call and capacity totals exactly; cycle debits
differ by four and are not used as instruction counts.
Settings remain unchanged: 16 canisters, 500M timer budget, 1,024 items,
1,900,000 batch bytes, 40 callbacks and concurrency 4,096.

| Complete workload, including ordinary maintenance | Native control | Stable RRts |
| --- | ---: | ---: |
| Replicated metered instructions | 105,190,233,309 | 2,211,971,170,483 |
| 600 ms rounds | 49 | 349 |
| Completed workflows | 19,200 | 19,200 |
| Workflow visits | 594,000 | 594,000 |
| Task attempts | 202,800 | 202,800 |
| Endpoint deliveries | 180,000 | 180,000 |
| Accepted frames | 360,000 | 360,000 |
| Canonical history blocks | 27,600 | 27,600 |
| Peer calls | 2,434 | 10,518 |
| Stable allocation after drain, all 16 canisters | 0 | 325,779,456 bytes |
| Logical Wasm memory after drain, all 16 canisters | 269,484,032 bytes | 269,484,032 bytes |

This first stable baseline costs 21.0283 times the native control's instructions.
Stable memory per canister ranges from 18,939,904 to 21,561,344 bytes. These are
logical allocation lengths, not live bytes or resident RAM. The stable primary
workload finished after 347 rounds; two ordinary publication/maintenance rounds
completed all certification tips. No business admission failed and no measured
execution trapped. Exact retry bytes and the sampled canonical block verifier
passed. Instruction totals include replicated updates, callbacks and timers;
non-replicated polling queries and later management inspection are excluded.
The signed difference between metered totals and heap page charges includes
stable API and tracking fees; the heap-only arrays do not separate those costs.

The workload process and provenance checks succeeded. Its wrapper auditor needed
a path-only correction from the native `rrt` workflow namespace to the manifest's
`rrts` package; all seven JSON graph hashes and workload settings were unchanged.
That correction does not require rerunning the workload.

The first actual IC smoke used the earlier `b300ea5c` artifact
`9da9236aaf705e40763c4dc2223e2c0ce5d5442f899e59ed460aeb10e4670ef4`.
All 60 roots and four child workflows completed in 13 rounds: 1,980 visits,
676 attempts, 600 endpoint deliveries, 1,200 frames, 92 verified blocks and
80 peer calls. All four canisters drained, no call trapped or admission was
rejected, and the retry-byte comparison passed. Each canister had 655,360 bytes
of stable memory and 16,842,752 bytes of logical Wasm memory. This smoke did not
collect instruction traces. Two earlier attempts failed before application
execution because of a server-start failure and an unpinned host-client import;
their logs remain separate. The successful run used the pinned PocketIC client
0.16.1 and server binary `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.

The final-2 artifact passed the full public Fourcans lifecycle gate on an
independent actual IC instance. A first heavy burst drained in 13 rounds; KEEP
preserved the complete durable state and 80 sampled typed blocks byte for byte.
Another burst completed in 14 rounds after KEEP, bringing the total to 128 workflows. An
active 60-second Scheduled wait rejected KEEP at the full-drain gate without
refreshing or losing state. Its original wait then completed after 101 rounds,
and drained KEEP succeeded. The fixture verified 562 build/artifact files.

The native test lane also added actual Arena allocation accounting for 128
inline Local executions followed by forget, 64 tracing on/off pairs and 64
parallel two-call/reply/physical-exit/join/forget cycles. All three keep live
block/byte counts steady and balance new allocations with retirement. These
checks exercise unpublished inline-task owners as well as saved replacements;
the test-only ports are tracked in `8f283f6e` and `9194b971` and are integrated
without changing workflow behavior.

The complete RRts workspace passes 163 native tests and five documentation
tests: DCID 5, Reactor 34, Rechain 19, Takt 63, generator 30 and Fourcans 12.
The generator's valid fixture and four intended compile failures pass with
unchanged generated outputs and rejection diagnostics. The separate private
state-contract fixture passes 14 tests and rejects both the query-write and
guard-escape examples at compilation. Its failed native-context test verifies
quarantine and discards that host frame; actual IC rollback and recovery remain
separately established by the SDK and application lifecycle gates.

Receipts are under `rrt/tmp/stable-round1/`: `rrts-build-final-2`,
`rrts-final-heavy16`, `native-final-heavy16`, `rrts-smoke-4`, and
`rrts-fourcans-lifecycle-2`. The first full stable candidate remains in
`rrts-build-final-1`, `rrts-heavy16` and `rrts-fourcans-lifecycle-1`.
The [complete benchmark report](rrts-heavy16.md) links the archived final source,
raw result, traces and metadata. Infrastructure-only failures
remain in `rrts-smoke-2.log` and `rrts-smoke-3.log`.

The host runner remains `rrt/tools/run-heavy.py`, and the RRts builder invokes
the canonical current SDK builder with explicit stable application/package paths.
The libraries and original seven Fourcans JSON graphs are in this workspace;
the native control's separate chat/rechain-basic/probe roots remain outside the
first stable application coverage.
