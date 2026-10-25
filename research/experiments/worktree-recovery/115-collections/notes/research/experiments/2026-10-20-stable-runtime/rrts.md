# RRts stable port

Source control: native RRT at `fc8ea8ef`; separate workspace and package namespace
under `rrts/`. The matched native Heavy16 control supplied for this round is
`c3346bd1f09908392f59d76fb5b38f81473df6252c66237902320a44728ac328`.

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

Implementation and actual IC qualification are separate. The port is undergoing
native compilation, ownership/recovery testing and actual Wasm smoke validation.
No stable Heavy16 measurement is claimed yet. The original Heavy16 settings and
completion checks remain unchanged: 16 canisters, 500M timer budget, 1,024 items,
1,900,000 batch bytes, 40 callbacks and concurrency 4,096.

The host runner remains `rrt/tools/run-heavy.py`, and the RRts builder invokes
the canonical current SDK builder with explicit stable application/package paths.
The libraries and original seven Fourcans JSON graphs are in this workspace;
the native control's separate chat/rechain-basic/probe roots remain outside the
first stable application coverage.
