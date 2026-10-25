# Cold stable carrier layout

Candidate code `a42d6aa92226e6006ddbc72629b62119d06454e0`, based exactly on
combined/frame-buffer control `c5750e15`. That control's qualified artifact
`0f7f0d31d4be54200bc879d695b77741820c11ef6a8a481c2793cbd905396a29`
costs **887,044,844,143 complete instructions / 145 rounds**. Retained remains
105,261,812,195 / 49. This experiment preserves all earlier frozen trees and
changes only transient `Rc<T>` / `Payload<T>` cache layout, plus diagnostic tests.

## Native evidence and change

The standalone state fixture includes the seven actual Fourcans frozen
`memory/v1.rs` payload contracts and the unchanged production Takt modules.
It measures native 64-bit Rust sizes alongside their actual fixed `Codec::SIZE`.
No copied payload or engine schema is used. Output CSV is in
`rrt/tmp/stable-round3/carrier-layout/sizes-{inline,boxed}.log`.

| Value | Native before | Native after | Encoded, unchanged |
| --- | ---: | ---: | ---: |
| Actual workflow Progress | 232–288 B | 232–288 B | Variable Wire payload |
| Payload<Progress> | 256–312 B | 32 B | 24 B |
| Task | 952–1,064 B | 328 B | 252 B |
| Node | 1,440–1,608 B | 576 B | 432 B |
| Execution | 736–848 B | 264 B | 208 B |
| Rc<SavedRequest> | 208 B | 24 B | 16 B |
| Rc<NodeCell> | 40 B | 24 B | 16 B |
| SharedSlice<u32> | 48 B | 48 B | 24 B |

`OnceCell<T>` embeds storage for the potential decoded T in every cold handle.
The candidate uses `OnceCell<Box<T>>`: a cold handle carries one cache pointer,
and actual dereference allocates and materializes its value once. Share and
snapshot still begin cold. Each decoded value drops with the same transient
handle; it never adds a stable edge or persists a heap pointer. SharedSlice's
constant-size Vec cache stays unchanged. Stable codecs, saved request bytes,
generation checks, ownership methods, root/module access and rollback policy
are untouched. Root admission still includes the changed carrier source policy.

The smaller native rows target copy, stack and temporary-value work even when
their payloads are never dereferenced. Extra Box allocations on materialization
and resulting heap tracking can offset that saving. Native size alone is not an
instruction measurement; the complete paired workload selects the candidate.

## Native qualification

The complete RRts workspace passes **178 tests + 5 doctests**. The standalone
state fixture passes **19 tests**, including the new actual-layout probe.
Common's eight focused tests include two new checks: large and small T have
equal cold header sizes, and materialization happens once per handle with
independent alias caches, identical cold/hot codec bytes, no new stable owners
or writes, and no stable retirement when an alias drops. Existing nested shared
retirement, stale-generation and callback/drop loan checks still pass.

Independent IC source review finds no ownership/lifetime blocker. No unsafe
code was added. Outputs and commands are in
`rrt/tmp/stable-round3/carrier-layout/native-receipt.json`,
`native-workspace.log`, `native-state-contract.log` and `native-carriers.log`.
All builds select the exclusive `ownership-native` target before sourcing the
pinned `ver1/tools/env.sh`; checksum freshness and content fingerprints are on.

## Complete matched Heavy16 result

Frozen build source `13c2feb9380473112f81d9f1b02466adc5083351`; artifact
`7fafad8f6b33406e111ca5f01fe4178e1e3fa98e6658fc65594911494a2d4012`.
Canonical build/public Wire equality, all 589 input sources and 18 outputs,
seven byte-identical graphs, 1,024 canonical block samples, and the source-after
check pass. The independent auditor verifies all 50,174 raw trace rows.

| Complete workload | Instructions | Rounds |
| --- | ---: | ---: |
| Exact combined/frame control c5750e15 | 887,044,844,143 | 145 |
| Boxed transient caches | 811,102,442,569 | 136 |
| Retained control | 105,261,812,195 | 49 |

The net saving is **75,942,401,574 instructions (8.5613%)** and **6.2069% fewer
rounds** against the exact parent. This includes all added Box allocation,
access, destruction and heap tracking. It is **28.4053% below** the original
final stable control, while remaining **7.7056 times** retained instructions.

All 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000 endpoint
messages, 360,000 accepted frames and 27,600 blocks complete. There are zero
traps, rejected admissions or reoffered frames. Peer calls are 4,054. Admission
to completion p50/p95/max improve from 69.0/79.8/82.8 to 64.8/74.4/78.0 seconds.
Fleet grown Wasm capacity stays 269,484,032 bytes. Stable capacity falls from
375,586,816 to 373,620,736 bytes (1.875 MiB); unchanged codecs mean this is a
run scheduling/lifetime observation, not a stable encoding reduction. Capacity
is not live payload or RSS. Included heap tracking falls 272,960,000 instructions
to 48,181,920,000, much less than the complete saving. The trace does not isolate
copy, stack and allocator components. Host wall time is not a performance claim.

Independent source and raw-trace reviews pass. Select Box caches for integration
on complete instruction cost. The final combined RRts application still needs
its actual IC lifecycle gates. No separate candidate KEEP/rollback claim is made.
The compact [receipt](carrier-layout-receipt.json) pins the raw manifests, logs,
size evidence and measurements under `rrt/tmp/stable-round3/carrier-layout/`.
