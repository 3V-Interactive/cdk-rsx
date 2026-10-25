# Stable records in the one Store tree

The bridge keeps Store's existing module directory, identity checks, opaque child
ownership, detached tickets and owner-local conversion. A stable module's native
Data is `stable::Record<D>`, containing one 16-byte stable allocation identity.
`stable::binding::Memory` retains the ordinary native module borrow while it
decodes a fixed stable record. Its write guard publishes that record before
releasing the borrow. Native Data access still takes its original direct path;
only actor frame entry activates an attached stable byte-provider capability.

There is one Store root and one exclusive stable arena. Directory slots, module
cell descriptors and child-attachment metadata remain in retained native memory.
Scalar/collection records can live in stable memory, but this initial bridge
requires checked KEEP upgrades. It is not heap-independent persistence.

Decoded handles and snapshot Drop are inert. New construction consumes one
owning value; inserts and removals transfer it. Unchanged writeback performs no
ownership scan. Displaced owners must move or explicitly retire, and a second
persisted shared edge requires explicit sharing. True module retirement executes
the compiled recursive StableValue recipe. `Record::into_value` frees only its
record and transfers nested handles during an owner-local conversion. Store has
no Collections dependency, startup scan, undo journal or runtime schema registry.

## Scalar bridge gate

Implementation commits: Store `ea61eee5`, fixture `d0864d86`. The fixture build
also includes foundation `60d809a7`, hardening `bc5df291`, source policy
`0af9317e`, compiled derives `66d081fb` and derive bound correction `526db134`.
The source archives are authoritative: the temporary SDK member/lock updates
used for local testing were not part of the fixture commit, and the canonical
builder recorded all 286 inputs and verified they stayed unchanged.

`source ver1/tools/env.sh` selected the pinned nightly-2026-10-15 toolchain,
checksum freshness and content fingerprints. Full offline locked metadata passed
before building. The exclusive warm target was
`rrt/tmp/perf-round12/targets/contract-pair` in the repository's shared output
tree. `cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-store --offline --locked`
passed 12 unit, four binding, three stable behavior and ten compile-fail tests.
The stable behavior tests count allocation retirement: repeated read snapshots
free nothing, a detached/reattached module preserves its nested allocation,
retirement frees it exactly once, and conversion moves it without rebuilding.

Five fresh artifacts were built with the canonical `ver1/tools/build-app.py`
using `--manifest-path ver1/canisters/stable-probe/Cargo.toml --offline --locked`
and selections default, `v2`, `trap-upgrade`, `bad-stable-contract`, `bad-codec`.
All passed descriptor generation, wasm64 transformation, inspection and Wire
validation. Build seconds were 12.252, 3.406, 3.447, 3.346 and 3.353 respectively.

| Artifact | Prepared Wasm SHA-256 |
| --- | --- |
| V1 | f49165c05aaef73a71f64e80ff024a0f626ee7f9a9e8f60df05be1ed0a6d3bbd |
| V2 | 877adfbe71ac504e96c958fb99259c96ab11573af2c0213be0a51b7e7af0e634 |
| Late conversion trap | 0200c03a6dc2bdd00db47d4e2138b98dda1ef6a84494c012cbfe21106f189025 |
| Wrong arena contract | 555706bea70d4351338e4021e8162dd6f10bd4ff58dd519f7e732aaf215fd4de |
| Wrong fixed codec | 360b3b7160dcde35676d4f8c8d9a4e76729fff97ae7e71cde18eeddc700bab79 |

Artifacts and archived sources are outside the sparse worktree at
`/srv/shared/code/icrustmem/rrt/tmp/stable-round1/artifacts/stable-probe-*`.
`rrt/tools/stable-lifecycle.mjs` passed twice; the second run asserts the expected
rejection strings and error classes. Its receipt is
`/srv/shared/code/icrustmem/rrt/tmp/stable-round1/lifecycle-2/result.json`.
It launched its own PocketIC server (`RRT_PIC_SERVER_URL` was unset), version
16.1.0, SHA-256
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.

The actual Wasm tests passed installation, committed edits across two opaque
stable owners, update rollback after stable edits and native child retirement,
exact V1 KEEP without stable writes, incompatible codec/arena rejection, late
upgrade rollback after conversion and child retirement, successful owner-local
V1-to-V2 conversion, fresh V2 edits and exact V2 KEEP. Failed updates/upgrades
preserved the entire 65,536-byte stable image and left old state and leaf service
queryable. Wrong-codec startup rejects with canonical `unreachable`/CanisterTrapped;
the wrong arena rejects `root rebind: Stable` before stable decoding. The two late
traps matched their fixture-specific messages.

V1's stable logical scalar payload is 16 bytes, V2's 24 bytes, in one physical
65,536-byte stable page. Both builds also retain the root/directory/module/child
kernel descriptors listed above and the native retained allocator's controls.
There is no hidden serialized heap snapshot. This gate qualifies scalar Store
integration and IC rollback/KEEP behavior; stable collection qualification and
workload performance are separate work.

IC review of the concrete bridge, admission, lifecycle runner and results found
no remaining blocker for this scope. It specifically verified that normal
snapshot Drop cannot retire persisted children, old-code provider teardown is
followed by one fresh provider acquisition, and foundation codec/source policy
is included in both native admission and the stable arena contract.

## Stable collection gate

Fixture `a7611073` adds a separate records owner with a stable
`Map<u64, Shared<Blob>>`, a stable `Queue<Shared<Blob>>` and stable scalar edit
metadata. Collections commits are `13d5650e`, `f28c1de2` (nonpersistable borrowed
shared snapshots) and `1e9f2dd5` (bounded tree seek/split paths). Its Data codecs
contain 24-byte Map and 40-byte Queue headers, never serialized node contents.
V1 has 88 total fixed module-record bytes and V2 104, in addition to the separate
stable nodes, ring buffer, sharing counts and byte allocations. Native directory,
cell and attachment descriptors remain as described above.

The fresh five-artifact build passed all canonical gates with 297 unchanged
source inputs per artifact. Builds took 6.887, 5.685, 5.676, 5.432 and 5.191 wall
seconds. Artifacts are in
`/srv/shared/code/icrustmem/rrt/tmp/stable-round1/artifacts-collections/` and the
actual IC receipt is
`/srv/shared/code/icrustmem/rrt/tmp/stable-round1/lifecycle-collections-1/result.json`.
It launched the same qualified PocketIC 16.1.0 binary in its own server process.

| Artifact | Prepared Wasm SHA-256 |
| --- | --- |
| V1 | 2fb09d68c234689d21a1a3d12ce9129aefd2823a06137307f8aa7ba6a8b8f12f |
| V2 | b2f89c22ba511df0cf6a3c1d775807e2e3c1c8b4fdeb1c4fdd2914e1185732b8 |
| Late conversion trap | 2f0454b517ac830d03c5136903045a6ab040148d43b332c6b7b8046ede2768e2 |
| Wrong arena contract | ff4c6f81b9e588e98fcf6b2d077cdac2aab73e76fe31f1ca7b9822500996e56e |
| Wrong fixed codec | dd1c1c86afe44f5cabde457c9710a4ffcb013328e7f6542bfe3e7fd2acf20ed6 |

All eight actual-Wasm gates passed. Ninety-six ascending rows force tree splits.
Each immutable payload initially has exactly two owners, one in Map and one in
Queue. Popping 32 rows and explicitly retiring the transferred queue owners
leaves the corresponding map counts at one. Replacing a row retires the displaced
map edge while its queued original stays valid with one owner. Removing another
row moves its existing owner into Queue without sharing; final removal retires
the last owner. The runner checks values, ordering and counts after each step.

Clearing both containers and repopulating with 96 fresh values does not increase
the arena's 36,896-byte high-water. Eight repetitions of lookup and whole-domain
snapshot queries leave all 65,536 stable bytes unchanged. The update and late
upgrade traps also clear these populated containers, then prove whole-image and
typed-state restoration. Both incompatible upgrades reject for their specific
expected reasons, and exact V1/V2 KEEP preserve all typed state.

The records owner's V2 conversion moves its Map/Queue handles directly while
adding a scalar. The exact 64 carrier bytes, every value and both ownership-count
vectors remain identical. The entire conversion changes only nine bytes in the
65,536-byte stable image and leaves the high-water at 36,896. This is evidence
that these live collections were moved without rebuilding. It does not measure
cross-region performance or Heavy16 workload cost.

Follow-up review found a separate Cell lifecycle issue: its transient static
HashMap removed completed loans but retained its Global-allocated capacity.
That can fail SDK transient teardown despite no live guard. Cell guard finalizers
must release this buffer, and a forgotten guard must fail the active frame rather
than leaving a silently live loan. The collection gate above does not use Cell;
this led to the scoped-guard fix and actual-Wasm gate below.

## Final scoped-guard gate

Final fixture `a285e61e` includes the Shared<Cell> probe `179ba0a0`, foundation
frame loans `2c294d9d`, the Wasm diagnostic correction `95c1942b`, Cell registry
fix `12d9b271` and generic Map/Queue writer fix `bb384ce8`. Source was frozen and
clean for the complete canonical five-artifact build; each manifest verifies 297
inputs. Builds took 6.675, 5.731, 5.733, 5.638 and 5.608 seconds. The native Store
gate was also rerun after foundation frame loans: all 19 behavior tests and ten
compile-fail tests passed.

Cell now keeps only active guards in an epoch-scoped Vec and releases its Global
buffer when the last guard ends. Foundation frame finalization traps if a guard
was forgotten or escaped. Native hosts remain quarantined until explicit complete
rollback; a stale edit cannot publish in another epoch. All stable Map/Queue
write guards also carry a frame loan. These are transient scope checks, with no
change to persisted layouts or automatic ownership scans.

`lifecycle-final/result.json` in the shared experiment output passed all ten
gates on an owned PocketIC 16.1.0 server. Its selected receipt is committed as
[`integration-result.json`](integration-result.json). The five canonical output
stems are under
`/srv/shared/code/icrustmem/rrt/tmp/stable-round1/artifacts-final/stable-probe-*`.

| Artifact | Prepared Wasm SHA-256 |
| --- | --- |
| V1 | e6eb9e4fa50db5a2a2f1d33a37014f867cc63b91c5e5366099ddd242fa046f77 |
| V2 | c8d7ec2b936e0a5f9d7e8d06e672187094810412e8e4b3e9ccc6006cc7efcab0 |
| Late conversion trap | db0eb222a971571eda93563f56fef529a7f5b4b834c948d17c710739d61a945a |
| Wrong arena contract | 5c86357c7f01c52fed42771c7c53c5677d9824ade85f5d2a43f8b5e87a0a052f |
| Wrong fixed codec | 8f20d8e9747976d2da09228f4f37bc79d7e94eb795d935ce2f4850d89c280894 |

The records owner adds a `Shared<Cell<u64>>`. Seed operations mutate it; every
whole-domain query reads it. Forgetting a Cell edit after adding 999 traps with
the exact `stable context has live collection guards` message. The entire stable
image and typed state restore; a new write/read succeeds, and both V1/V2 KEEP
complete their real generated transient-drain checks. This qualifies the missing
TLS buffer cleanup rather than inferring quiescence from an empty registry.

A second failure probe replaces a Map value with a newly allocated shared
payload, retires the old map edge and then forgets the entry write guard. It
must trap before successful frame completion. Every byte and sharing count
restore, followed by successful ordinary Map and Queue write guards. The receipt
checks all six failures for their intended reason, alongside the earlier stable
and native attachment rollback, codec admission and arena admission tests.

The final placement inventory is 104 fixed module-record bytes in V1 and 120 in
V2, plus separately allocated stable Map nodes, Queue storage, 96 immutable shared
byte payloads and the shared mutable cell. Native memory retains four module
cells, directory slots and three opaque child-attachment slots; three module
cells contain only a 16-byte stable record descriptor as Data. No durable domain
snapshot or complete container image is cached in native memory. Stable physical
capacity is 65,536 bytes and the allocation high-water is 36,992. Clearing and
repopulating reuses that high-water. Conversion keeps all 80 encoded Map/Queue/
shared-cell carrier bytes, ownership counts and values unchanged, grows no
allocation and changes only nine bytes in the complete stable image.

Reproduce with the pinned environment and canonical builder above, selecting the
same five features, then run `rrt/tools/stable-lifecycle.mjs` with `--source-root`,
`--pocket-ic`, those five artifact stems and an output path under the selected
repository's `rrt/tmp`. Runtime helpers are loaded from that explicit source root;
the runner does not embed a checkout path in a reusable binary. Raw artifacts,
manifests and source archives stay outside sparse worktrees. All owned server
processes and build sessions were reaped, and the contract-pair target was released.

The selected result qualifies this Store bridge, stable Map/Queue/Shared/Cell
ownership, scope safety, rollback and checked KEEP. It makes no heap-discarding
upgrade or Heavy16 performance claim. IC review found no remaining blocker in
these tested paths; complete RRT workload qualification remains separate.
