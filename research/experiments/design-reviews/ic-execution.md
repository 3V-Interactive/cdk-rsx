# IC execution, memory access and metering

This is pinned research from 15 October 2026, not a claim about every deployed
subnet or the exact replica used by later PocketIC measurements. Local source
revision **L** is `60344996b38c27481445fb45b8f4372cb2673768` (March 2026).
Remotely inspected revision **U** is
`7975589f1cba0bd3a73a1cb5287a20aa9be0ac29` (October 2026). The paths below link to
U unless explicitly marked historical. Read the [source baseline](README.md).

## Current Store integration

The implemented host uses one
`Store<HybridMemory<RetainedMemory, StableMemory>>` under the shared cdk-rsx
SDK on wasm64. See the [current backend contract](../../../ver1/docs/backends.md).
The dated target comparison is historical; wasm32 is no longer supported by RSX.
`VecMemory` uses the same persisted page authority for native snapshots. The
actual retained backend addresses owned bytes at `2 MiB + Store offset`; runtime
and Store claim disjoint 64 KiB runs from one shared provider. Safe retained
windows reject runtime/control/free holes. The protected bootstrap stays at
16 MiB, and startup resets only the 2 MiB stack/static range before validated
Runtime-only ownership recovery.
Stable payload reads use stable64 copying, while retained `with_bytes` can lend a
checked slice. These are source facts, not page-fault counts. See the
[platform adapter](../../../ver1/crates/cdk-rsx-platform/src/wasm.rs),
[layout constants](../../../ver1/crates/cdk-rsx-platform/src/lib.rs) and
[backend contract](../../../ver1/docs/backends.md).

The SDK retains the Store and bounded location caches between synchronous
scopes; binary startup reconstructs transient state. Shared descriptors and
ownership metadata remain retained even for stable payloads, so both arenas
require KEEP together. The [root macro](../../../ver1/crates/cdk-rsx-macros/src/root.rs)
emits initialization, a pre-upgrade runtime drain guard and post-upgrade
conversion/binding. Unrecognized saved contracts reject; reopen never silently
creates an empty store. The Store has no local undo journal: mutation failures
trap, and the IC supplies cross-arena execution rollback.

The ordinary actor conversion driver completes its bounded internal steps in
one synchronous installation. DTS can pause that installation, but cannot
publish a partial root or replenish its finite total instruction budget. This
differs from the separately exposed resumable migration API. Current evidence
and limits are in [verification](../../archive/docs/ver1/docs/verification.md),
[installation execution](../../archive/background/ic-atomic-upgrade-execution.md) and
[root implementation](../../archive/background/root-as-actor-body.md).

## Several different meanings of page

| Unit | Meaning |
| --- | --- |
| 64 KiB = 65,536 bytes | Wasm and stable64 size/growth unit |
| 4 KiB on Linux replica builds | Underlying OS/PageMap units and stable bytemap accounting |
| 64 KiB in U's deterministic tracker | Region mapped and charged around a tracked access fault |
| Kernel-selected node/slab/chunk size | Our collection representation and allocator choice |
| MemoryManager bucket | Virtual-memory allocation unit, separate from all the above |

The system API copies arbitrary byte ranges between stable and main memory.
`stable64_grow` uses zero-filled 64 KiB growth units and may fail. A 16-byte read
does not request a 64 KiB application buffer. There is no public stable-memory
pointer that ordinary Rust can dereference directly.
[System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#stable-memory)

Linux uses a 4 KiB `ic_sys::PAGE_SIZE`; the source also has an Apple/aarch64
16 KiB host variant. Host development environments should not be assumed to
have identical accounting/mapping implementation details.
[Page constants](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/sys/src/lib.rs)

## Native stable memory still has copying semantics

The replica instruments stable-memory imports and injects internal native
stable memory plus a tracking bytemap. Calls can become size/grow/copy operations,
checks and helper calls. This avoids some host-call overhead but does not turn
application `stable_read` into a borrow of stable bytes.
[Replacements](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasm_utils/system_api_replacements.rs)

The read path depends on execution history. If all stable OS pages in the
requested range are previously unaccessed, the replacement calls
`stable_read_first_access`. Otherwise it copies from the injected native memory.
The first-access helper reads requested slices directly from `PageMap::Buffer`
into main memory, potentially avoiding mapping the native stable source range.
The destination heap still has its own access/tracking costs.
[Branch](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasm_utils/system_api_replacements.rs#L731),
[helper](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasmtime_embedder/system_api/stable_memory.rs#L30),
[PageMap](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/replicated_state/src/page_map.rs)

A useful hypothesis is that a header read followed by a reread of its containing
node can be worse than reading the required bounded structural block once.
The second access can take a different replica path. This must be benchmarked;
correctness must not depend on that optimization remaining available.

## Demand mapping is not a fixed-size disk-read promise

U constructs the deterministic tracker directly. It maps the surrounding 64 KiB
region on an access fault and tracks first access/write. File-backed mappings
can use private fixed mappings; other backing representations copy page data.
Existing mappings and host caches affect physical work. Neither "every byte
read loads 64 KiB from disk" nor "every access performs exactly 4 KiB of I/O"
is a valid description.
[Tracker](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/memory_tracker/src/deterministic.rs),
[mapping machinery](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/memory_tracker/src/lib.rs),
[embedder](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasmtime_embedder.rs)

The stable bytemap still tracks actual stable ranges for limits and dirty-state
extraction. Its OS-page counts, mapped tracker regions, committed delta and
requested copied bytes are different measurements.

L instead has an optional deterministic tracker, disabled by default; its
prefetching path can fetch up to 128 OS pages. This is a concrete reason to pin
benchmark environments rather than infer performance from an old checkout.
[Historical prefetching](https://github.com/dfinity/ic/blob/60344996b38c27481445fb45b8f4372cb2673768/rs/memory_tracker/src/prefetching.rs),
[historical configuration](https://github.com/dfinity/ic/blob/60344996b38c27481445fb45b8f4372cb2673768/rs/config/src/embedders.rs)

## Metering observations, not frozen tariffs

| Mechanism | L | U |
| --- | --- | --- |
| Explicit native stable copy charge | 20 + requested bytes | Same |
| Stable dirty-page charge | Default 1,000 per newly dirty OS page through instrumentation | Tracker first-write charge |
| Main-memory dirty charge | Added after entrypoint returns | Charged immediately by tracker |
| Wasm64 heap dirty multiplier | 4 in that historical path | Historical surcharge removed from this path |
| Ordinary Wasm load/store cost | Wasm32 1; Wasm64 2 | Same inspected values |
| Performance-counter sampling | Explicit cost 200 | Same inspected value |

U's default `page_overhead` is 5,000 per constituent OS page. Its deterministic
tracker charges the sixteen Linux OS pages in a 64 KiB region: 80,000 instructions
for first mapped access and another 80,000 for first mapped write in that path.
A first write can incur both. The first-read helper above is an important
exception to applying this model to every stable source access. Actual charges
also depend on configuration and execution history.
[Default](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/config/src/subnet_config.rs#L141),
[access/dirty charging](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/memory_tracker/src/deterministic.rs#L330),
[explicit API fees](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasmtime_embedder/system_api_complexity.rs),
[Wasm instruction costs](https://github.com/dfinity/ic/blob/7975589f1cba0bd3a73a1cb5287a20aa9be0ac29/rs/embedders/src/wasm_utils/instrumentation.rs#L356)

These figures belong in research, not in the persistence format. Instructions
and cycle charges also differ: source configuration distinguishes Wasm64 fees.
Whole-message harness results are needed because L's internal counter samples
omit final heap-dirty charges, whereas U charges tracker events during execution.

## Consequences to test

- Pack compact maps and control records densely. An independent map root must
  not imply a dedicated 64 KiB extent.
- Measure the complete footprint: descriptor, allocation bitmap/free list,
  membership edge, tree path, control record, payload and scratch destination.
- Compare co-access locality with lifetime grouping; their preferred placement
  can conflict. Keep this policy replaceable behind handles.
- Reuse bounded scratch buffers. Caches save stable copies but can add heap
  accesses, dirty regions and decode allocations.
- Coalesce adjacent accesses selectively. Copying a large gap can cost more than
  two small calls; many tiny rereads can also lose.
- Large stable storage does not require a Wasm64 main heap. Both current target
  profiles use stable64 offsets and bounded main-memory windows; the original
  Draft 2 comparison proposal is historical.
- Sample counters periodically, with completion headroom for the worst next
  command, cursor commit and potential page-cost jumps.

Benchmark first/repeated/read-after-write ranges, header/body versus whole cells,
packed versus dispersed updates, 4 KiB/64 KiB boundary crossings, scratch-buffer
reuse, cold/warm/query executions, and batching the same work into one versus
many messages. Record requested bytes and estimated region footprints separately
from actual tracker metrics when the harness exposes them.

## Execution boundaries, rollback and callbacks

Atomicity covers application heap/stable writes of one Wasm execution. A trap
discards that execution's application writes. A callback cleanup can then run
and commit its own state; response bookkeeping, logs and execution charges are
not a universal rollback domain. A consumed failing callback is not automatically
redelivered. A durable request journal must preserve uncertainty and identity.
[Local callback/cleanup implementation](../../../../../ic/rs/execution_environment/src/execution/response.rs),
[IC callback guidance](https://docs.internetcomputer.org/guides/security/inter-canister-calls/)

DTS pauses one execution; it does not commit a migration batch. Local paused
execution retains a clean committed canister plus suspended work. A later trap
can discard writes made before the slice pause. Durable progress still requires
successfully completed executions with explicit cursors. Likewise, a local ready
future's await is not necessarily a message boundary, and issuing an outgoing
call does not protect earlier writes from a trap before the current execution
successfully yields.
[Local execution path](../../../../../ic/rs/execution_environment/src/execution/call_or_task.rs),
[execution properties](https://docs.internetcomputer.org/references/message-execution-properties/)

Queries cannot commit application cache fills for later independent requests.
They may start from caches warmed by committed updates. Composite-query transient
state and replica result/OS caches are different mechanisms. Measure update,
independent-query and composite-query cache behavior separately.
[Local query path](../../../../../ic/rs/execution_environment/src/execution/nonreplicated_query.rs)

A module migration can drain its affected owners. Replacing ordinary Rust Wasm
requires canister-wide physical callback drain or a qualified callback ABI
strategy; stable Reactor addresses are not Rust future/callback environments.
The IC upgrade API does not establish this application safety condition itself.
Stopping continues response processing and waits for call contexts/callbacks.
[Local install path](../../../../../ic/rs/execution_environment/src/execution/install_code.rs),
[stopping contract](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/#ic-management-canister-stopping-a-canister)

The global timer is consumed when scheduled and deactivated on upgrade. If its
handler traps, attempted rearming can roll back after the previous timer was
consumed. Durable jobs therefore need a tested recovery wakeup: reconstruction,
a later authorized ingress/completion, or an explicit recovery kick. A persisted
cursor alone does not prove liveness.
[Global timer contract](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#global-timer),
[local task scheduling](../../../../../ic/rs/execution_environment/src/execution/call_or_task.rs),
[local upgrade](../../../../../ic/rs/execution_environment/src/execution/upgrade.rs)

## Capacity is a separate contract

Read/write limits, instruction/message budgets, main-memory limits and stable
capacity are distinct. Defaults observed in a source configuration do not reserve
resources for an application. Keep work budgets configurable, qualify against
the intended subnet/runtime and maintain recovery headroom. Use current
[resource limits](https://docs.internetcomputer.org/references/resource-limits/)
for deployment planning rather than treating any research number as permanent.
