# Bounded direct Wire decoding on selected HRRT heavy16

Runtime `1d7e3a02acb15716de140b3af4fb12f44727409d` applies the same unified
single-decode Wire fork described in the [RRT screen](bounded-direct-wire-heavy16-2026-10-19.md).
The selected HRRT control is `bb261ec5`/main import `e32d5e29`, with upstream
Candid 0.10.38 and `codec-locality`. This arm includes no optimized Candid,
compact Exchange, scheduler-priority or region changes. All 274 original producer
inputs were compared: 267 match exactly; 7 deliberate changes cover only Wire
dependency/lock/docs and redundant decode bounds.

| Complete heavy16 measurement | Selected HRRT | Direct decoder |
| --- | ---: | ---: |
| Observer instructions | 185,574,923,298 | 184,975,524,092 (−0.3230%) |
| Ordinary cycles | 554,473,040,958 | 553,727,449,276 (−0.1345%) |
| Primary + publication rounds | 54 +0 | 54 +0 |
| Ordinary p50 / p95 / maximum | 6.0 /16.2 /24.0 s | 6.0 /15.6 /24.6 s |
| Physical batches | 2,291 | 2,328 |
| Initial logical Wasm bytes, all 16 | 23,068,672 | 23,068,672 |
| Post-tail logical Wasm bytes, all 16 | 277,938,176 | 277,282,816 |

Management memory numbers are logical allocations, not live payload or RSS.
Candidate ordinary and observer have identical complete round rows, per-canister
state, latency, packing and certified tips. The observer preserves all 2,598
original function bodies. Both runs finish all 19,200 workflows/594,000 visits,
202,800 attempts, 180,000 endpoint deliveries, 27,600 blocks and 360,000 frames,
verify 1,024 deterministic block samples and certify all 16 final tips 1724.
Retries preserve bytes; all pending workflow/transport/callback-permit tails and
traps are zero. HRRT remains heap-only, without Store or upgrade support.

Receive entries fall 1.532B instructions, timer executor 0.334B; admission rises
0.890B and SDK callbacks 0.368B. These whole-entry changes include packing and
layout/working-set effects; they do not isolate Compare's cost. In particular,
the previously measured 17.13B decode span did not establish that reserialization
dominated it. This candidate does not demonstrate a substantial whole-workload
speedup. Keep it separate from production Candid qualification; persistent RRT's
ordinary latency regression also remains unresolved.

Plain build passed 46.03s, fresh DID exactly matches control, and the standard
builder independently guarded all 293 inputs before/after with both Cargo
freshness controls. All current/Git 1d7 hashes match. A supplementary wrapper's
native-filtered 200-path prearchive caused a postbuild equality assertion;
the standard builder's full 293-path guard remained intact. The preserved complete
after-build archive matches those before/after hashes. No source/compiler/runtime
failure, duplicate build or rerun occurred.

Raw evidence lives under `rrt/tmp/perf-round8/`:

- `hrrt-bounded-direct-wire-tail-full-ordinary-16`: raw SHA
  `97b29ce0d5d4f902a154a91dce610d8c105b2860d59e86c4530e8ba55bdd944e`.
- `hrrt-bounded-direct-wire-tail-full-observer-16`: raw SHA
  `ba9796a6bfc98fb5aea8a62771ad68a2e55338a7677d1f51186d1f804db0bc73`.
- `rrt-peer-wire/hrrt-full16-audit.json`: SHA
  `2165294673b891ec13df91e285f6e7af5d106aaae0b17120e05c79dfd1c86b63`.

Plain artifacts at `rrt/tmp/hrrt/fourcans-bounded-direct-wire(-outer)` have
normal SHA `8d784a23e2972a7658402a44b5930617a71f3eff42f65462a43ab1dca587d151`
and observer SHA `133570a116cd472f28c94e785a7b37e654cbde9899ac7af2cf2a21088646ca0b`.
Source/build/process/observer receipts are in `rrt-peer-wire/`. All workers are
reaped and the target is released. No additional run is claimed.

Independent full source/artifact/work/counter accounting PASS:
`rrt-peer-wire/hrrt-independent-heavy16-review.json`, SHA
`cd2ff890abd1c8cdc490e484db1811f92633ff017d14f3c36d919d2366111309`.
