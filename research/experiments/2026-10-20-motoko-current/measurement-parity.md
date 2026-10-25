# Independent current-Motoko / RSX measurement review

**PASS for the labeled implementation comparison.** Both fresh artifacts complete
the matched workload under the same native tracing policy. Admission clocks now
align. This does not establish identical arbitrary-input behavior or isolate
language/CPU cost; [workload-parity.md](workload-parity.md) records remaining
coordinated-start, retention, numeric-domain and protocol differences.
All neighboring repositories were read-only; this lane built no artifacts.

## Exact source and artifacts

Motoko: Takt `602609ca` plus captured dirty/untracked bounded ICWire adapters,
Reactor `5532e0cc`, Rechain `2f523027`, copied compiler
`2.0.0-16-g9f6ebeedc-dirty`, plugins and RTS. Fresh ordinary Wasm:
`4b1614647edd49be644ec1d927a6f618d62feb0aa1a6a2bf806cb45cdb98c197`
(4,303,239 bytes). Independently checked all 943 copied input hashes/sizes,
normalized before/after inventories and all four outputs. Build passed in
111.7739s without regenerated-source changes; receipt SHA256:
`c2936fe746877db03a8e1e997a1d24beab2b904305984362b67f9b2333a37b2f`.
Dirty source and copied binary hashes, not clean HEADs alone, identify this build.

RSX: frozen `f95f065138bb4cbecb6191f958a0b16e83a7d470`, integrated as
`5d51dada`; fresh Wasm:
`af2eb51d6dddd53b5fc81a6a2e625bd979f0732bfe37e35dfdc1758e50f0ef14`.
All 694 archived input bytes equal frozen hashes, after-build inventory and Git
objects; all 23 artifact manifest records pass. Build took 179.0981s; receipt:
`f5003d320057de6ce45a0c52b1df2625523f68e70a85097bcb0cce45a1bd3c7c`.
The compiled delta from historical timer Wasm325e1dba is exactly the admission
record/module/tests; timer controller and shared runtime remain unchanged.
Deadlines derive once at admission, with original receipt time retained separately.
Records shrink 176→160B, increasing PageLog density 371→409 slots; the new run
includes that representation change, not isolated timestamp arithmetic.
Three native admission tests and source review pass; the actual run below follows.

## Matched measurement boundaries

Both use 16 same-subnet canisters, ordinary DTS limits, 500M soft Reactor cutoff,
1,000 roots/s for thirty 600ms arrival rounds, 1,024 batch items, 1,900,000 batch
bytes, 4,096 concurrency and 40 callback units. Both weighted generators use
twelve Fanout roots followed by Relay, Scheduled and Child. Setup installs,
addPeer, initial state and balances precede tracing. No extra warmup, guest probe,
forced flush/collector/prune or replica-limit override is inserted.

The private Motoko adapter uses the unchanged RSX native trace and shared-session
helpers. Both tick adapters submit one POST and only retry result GETs; status
queries do not advance time. Primary snapshots follow business drain, then
bounded normal 600ms ticks close publication and callback/permit state. Trace
stops before management memory inspection. All finished replicated timer, update,
async callee and callback entries are included. Query/inspect/composite-query
rows remain separate. Motoko has no exposed GC-debt predicate; RSX additionally
requires observed Store debt false. These are different reclamation mechanisms.

## Independent complete-run results

| Complete Heavy16 | Current Motoko | Admission-aligned RSX |
|---|---:|---:|
| Finished replicated instructions | 144,741,895,464 | 386,486,115,834 |
| Included heap-page instructions | 73,756,800,000 | 69,843,600,000 |
| Remaining instructions, not pure CPU | 70,985,095,464 | 316,642,515,834 |
| Accessed / dirty 64KiB regions, summed per entry | 602,906 / 319,054 | 477,868 / 395,177 |
| Replicated entries / errors | 30,387 / 0 | 24,967 / 0 |
| Primary + normal-tail rounds | 47 + 0 | 63 + 1 |
| Complete simulated time | 28.2s | 38.4s |
| Observed cycles, separately | 494,844,370,216 | 954,051,204,740 |
| Peer calls / scheduler turns | 2,325 / 487 | 2,396 / 726 |
| Workflow latency p50 / p95 / max | 4.8 / 10.8 / 19.8s | 19.8 / 27.6 / 31.2s |
| Fleet Wasm / stable capacity after drain | 3 GiB / 144 MiB | 626.4375 MiB / 1 MiB |

Motoko uses 62.5493% fewer instructions and 26.5625% less simulated time, while
its included heap-page component is 5.6028% higher. The instruction gap therefore
cannot be explained by fewer total charged heap-page events. This is one run per
artifact, with different execution/packing placement, not a causal decomposition.
Rates must use complete simulated duration, not host wall time or offered rate.
Memory is grown logical capacity, not live application bytes or physical RAM.

The Motoko process exited 0 with 2,904 guarded inputs unchanged (74.6578s wall);
RSX exited 0 with guarded inputs unchanged (155.7149s wall). Independently checked
all 48 raw/compressed traces, their hashes/sizes, sorted/disjoint/in-bounds ranges,
dirty subset of access and every `80000*(A64+D64)` component. These 64KiB regions
are relative to Wasm linear memory. Recomputed per-file/API/index totals and
primary sequence prefixes from final archives. Motoko has no replicated tail;
RSX includes 9 tail entries, 9,603,341 instructions and 65,169,682 cycles. Both
complete cycle totals include their tail. No selective cost subtraction.

Both complete 18,000 roots, 1,200 children, 19,200 workflows, 594,000 visits,
202,800 attempts, 180,000 deliveries, 27,600 blocks and 360,000 accepted frames.
All 1,024 canonical samples and sixteen final certified tips 1724 pass. No rejected
request, observed trap, reoffered frame or pending workflow/transport/callback/
permit/runnable state remains; retry bytes match. RSX Store debt is false on all 16
before/after tail. All 18,000 RSX starts access and dirty exactly the expected
one PageLog payload region, now with 409-slot page boundaries; all other entry
pages remain included in the totals.

## Scope and content pins

Motoko actually records 487 global timers, 3,625 generated async-helper updates
and 3,625 helper callbacks: source-level absence of explicit actor self-calls
does not mean timer work executes wholly inside global_timer. Its maximum finished
entry is 640,827,821 instructions in an async helper; RSX maximum is 511,666,828
in reactor_turn. Both are consistent with cooperative scheduler checks plus
async/GC/wrapper/completion work, not hard 500M entry caps or measured DTS pauses.
Motoko RTS lifetime delta 144,741,327,364 is separately 568,100 below its native
total; the comparison uses the same native finished-entry accounting for both.

Motoko public APIs and outer batch/ACK remain Candid; inner typed payloads use
ICWire. RSX public/framed peers use Wire. All codec costs stay included. Common
workflow latency covers all 19,200 admissions through completion. Motoko root
submission latency includes IC ingress waiting; RSX receipt latency begins later,
so those additional root percentiles are not compared. Traces omit aborted DTS
attempts and expose no pause count. Binary/source correspondence for the pinned
custom server remains user-reported. The older instrumented InstructionProfile
heavy-chatty workload and older 325e1dba RSX run are historical, not substituted.

Same server for both: `1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`.
Motoko result SHA256 `8809ea58237868525ad298860829606a6c5100abfcdd194b28edb37d4373f80c`;
run receipt `c29d0b5ab743cfad3a254d12cc68b87c3db6d6012dda4295e83938b3048731af`.
RSX result `82981fd9b55c168bcdf2fda5e02bff1237d2ad9faf9eb2163a88572ebd41b1cb`;
process receipt `82387325c0f7c7fc12a02f4be4f3dc29c10b52d8ba5749d51cea8f52d631c380`.
[Motoko packet](motoko) and [RSX packet](rsx) retain source/build/run evidence.
The failed Motoko host-profile attempt is preserved separately, contributes no
comparison data and required no guest/settings changes.
