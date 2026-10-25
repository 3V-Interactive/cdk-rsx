# Bounded direct Wire decoding: matched RRT heavy16

Candidate runtime `1d7e3a02acb15716de140b3af4fb12f44727409d` is based on selected
main `12ccc5f8c156851de6717933dd0ab39e9d9cb021`. It contains no experimental
tracing region or unselected certification-capacity change. The user explicitly
requested one default decoder without canonical reserialization.

The local `cdk-rsx-ic-wire` fork pins published IC Wire 0.4.4, upstream
`3c578862cb46da2ab33f25bf6c085b7a549e3f1f`. Its native input visitor, Budget,
encoding visitor and framing remain unchanged. Native and finite-schema decoding
no longer serialize decoded values into `Compare`; the unused comparison flavor
is removed. Decode requires only `DeserializeOwned`. Both RRT and HRRT consume
this default; there is no opt-in decoder, strict runtime alternative or fallback.
Original source hashes and MIT attribution are recorded in the fork.

This removes a known second value traversal. Measured Motoko Reactor uses direct
`from_candid` typed decoding, without an explicit output comparison in its
transport path. The similar single-decode structure is established by source;
its contribution to Motoko's performance is an inference, and the protocols have
different byte formats. This RRT screen does not establish that canonical
comparison dominated its receive cost.

Byte, allocation, node, depth, framing/identity/direction and complete-input
checks remain. Alternate valid encodings can normalize to the same typed value;
for example an overlong valid zero varint or map key ordering is accepted.
Producer serialization, deterministic encoding, authentication, block hashes and
exact saved retry bytes retain their existing contracts. Nat minimal magnitude
and Int negative-zero domain checks remain. The native Fourcans verifier explicitly
compares encoded sampled actions with their bytes after the load; this is a host
qualification assertion, not a production decoder pass.

Nine focused tests pass, covering upstream output equivalence, encoder goldens,
framing, malformed and trailing data, exact input-budget boundaries, huge
zero-sized sequences, nesting, decode-only types and alternate valid encodings.
An initial test copied the old effective deserialize-plus-serialization budget
boundary and failed; its unchanged-input-visitor boundary was corrected. Both
logs remain. Full locked/offline native and wasm64 metadata passed for SDK, RRT
and HRRT. Canonical build took 144.70 seconds; the host verifier took 2.60 seconds.
All 797 archived/current/Git inputs were unchanged; the fresh public DID equals
the qualified control. Both Cargo freshness controls were enabled.

| Metric | Qualified control | Direct decoder |
| --- | ---: | ---: |
| Complete observer instructions | 534,809,567,869 | 532,669,907,051 (−0.4001%) |
| Ordinary complete cycles | 1,257,442,104,838 | 1,253,588,051,305 (−0.3065%) |
| Ordinary primary + publication rounds | 85 + 1 | 93 + 1 |
| Ordinary p50 / p95 / maximum | 32.4 / 44.4 / 47.4 s | 35.4 / 48.6 / 52.2 s |
| Ordinary physical batches | 2,558 | 2,635 |
| Raw ordinary Wasm bytes | 5,292,445 | 5,257,497 |
| Logical Wasm bytes after tail, all 16 | 17,829,986,304 | 17,825,792,000 |

Initial logical Wasm allocation is unchanged at 17,235,443,712 bytes across 16;
stable memory is 1,048,576 bytes across 16. These are management-reported logical
allocations including the retained reservation, not live payload or RSS. The
management installed binary size is 1,252,250 versus 1,267,215 bytes per canister,
which is separate from the actual raw Wasm file size above.

Observer receive totals fall from 28.245B to 26.788B instructions, start from 92.135B
to 90.259B, while reactor turns rise from 386.892B to 388.795B (777 to 781 entries).
These are whole-entry totals, not isolated parser costs. Ordinary and observer
scheduling differ materially: the observer completes 80 +1 rounds versus the
ordinary 93 +1. Do not claim equal placement or transfer its latency to ordinary
execution. The ordinary screen regresses completion time despite the small cost
reduction; this is not a demonstrated throughput improvement.

Both runs complete 18,000 roots, 1,200 children, 19,200 workflows, 594,000 visits,
202,800 attempts, 180,000 endpoint messages, 27,600 blocks and 360,000 frames.
They validate 1,024 typed block-output samples and all 16 certified tips through
block 1724. Retry-byte oracles are true. Final pending transport/workflow work,
callback permits and pending cleanup callbacks are zero; traps/log errors are
zero. All actual callbacks and the private Wire timer family are included by the
unchanged whole-entry observer. Primary and normal publication tail are counted
separately, then combined. The full-workload host bytes, settings and server are
identical to the reused qualified control; no control rebuild or extra workload
is included.

Evidence remains outside the source worktree at
`rrt/tmp/perf-round8/rrt-peer-wire/`:

- `full16-audit.json`: `ea3299bd77f555af0fd0c5bb0eeac006adaffa0e59b990593c43afe1150e5f30`.
- Ordinary raw: `afe2518546b66dc2ead54ef0fcc8a04c939c3097c5c555ce5ab5c6b54afa8cff`;
  observer raw: `c2e9987b40e3726b4bd775869821bd3ba10d070e0101b9722f8c2fafb8ddfbf8`.
- Ordinary Wasm: `ae456cccf8bf3351034b17fbab77bc207affaff74257f3ab9ec88173c2534e27`;
  observer Wasm: `09cdc5e218a5128a6554437560100918cec78f1312f5c7d151a302751e81e539`.
- Host verifier: `55f3813355cafbcd164647491ee93d8c0e152a33b98f258a7b2edea9b7f19d40`.
- Independent source review: `99ce39094bf79a7de713d4943224f61634689a32d19234be4aab0b7417c7266b`;
  artifact review: `7e3a96ba53fd0f08d8cdd580414fcc6854d4ff76778501a949e3eddfbcfe0b69`;
  full-workload accounting: `e5eae37603afa0fe4e6896cd28fba94d931fd96e2adbf22decb449cc2396e69b`.

Complete commands, pinned server/control paths, all source hashes and before/after
raw entry-counter deltas are in the compact local receipts. Both runs and all
build processes are reaped; target leases are released. No further run is claimed.

The persistent runtime candidate is held unselected pending the ordinary latency
regression. This report does not qualify Store garbage-collection closure or
claim a decoder-only explanation for layout/scheduling changes. The separately
authorized HRRT direct-decoder screen is not covered by these RRT results.
