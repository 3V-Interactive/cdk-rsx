# Combined phase-four IC candidate

Frozen runtime source `3a2c1606` combines the qualified phase-three changes,
Reactor/Rechain/Takt behavior corrections, ranked edges, native ValueSlot and
Takt inline payloads, static Cell contracts and content/generator freshness fixes.
The Fourcans canonical build kept all 334 captured inputs unchanged. Its
6,039,265-byte Wasm is `7008dad6af2541132faa95e36f46649290cddf9ad9ac5ecdae8feb49d257e08e`.
Both Cargo content-freshness controls were active. The serial build reused the
content-warm Chat target with 16 jobs; it took 618.315 host seconds, including
native 4m30s and Wasm 5m46s, with no cache-wait messages.

The separate three-arrival-round heavy screen completed exactly 1,800 roots plus
120 children, 59,400 graph visits, 18,000 deliveries, 2,760 blocks and 36,000 wire
frames. Every application/transport backlog, physical unit, callback debt,
rejection, trap and failure check passed. All 700 SDK callbacks close 525 peer
calls plus 175 continuation calls; all 28 timer callback pairs close.

| Matched short heavy screen | Phase 3 | Phase 4 |
| --- | ---: | ---: |
| Complete returning-entry instructions | 128,791,306,459 | 109,746,636,650 |
| Feed plus drain rounds | 22 | 20 |
| Physical batches | 557 | 525 |
| Completion latency p50 / p95 | 10.8 / 12.6 s | 9.6 / 10.8 s |

This screen uses 14.7872% fewer instructions and completes 10.0% faster in
simulated time, with 5.7451% fewer batches. Measured host execution is 11.976 s;
process wall time is 16.607 s. These are screening results. The full heavy gates below are independently
measured; no full result is projected from the short screen.

Root reports 1,017 SDK native tests and 2,568 populated app calls across 96 rows
passing at the same SDK source, with exact behavior and no instruction regressions.
The full matched performance and selected combined lifecycle gates below pass.
The [receipt](comparison-receipt.json) keeps source/artifact, endpoint, callback,
work-count and build/execution timing evidence separate. Known parity gaps and
historical baseline provenance limits remain explicit in the living round report.

## Full matched heavy results

All three full runs complete exactly 18,000 roots plus 1,200 children, 594,000
visits, 202,800 task attempts, 180,000 logical endpoint deliveries, 27,600 blocks
and 360,000 wire frames. Every application/transport backlog, physical/callback
unit, rejection, reoffer, trap and workflow/call failure is zero at the end.
The original block checks confirm exact permanent-block counts, 64 sampled
canonical blocks per canister and authentic published certificate prefixes.
They retain the original fixed-deadline certificate policy and add no ticks to
flush its deferred tail; this is the unchanged Rust/Motoko measurement boundary.

| Full heavy | Phase 3 | Phase 4 | Phase 4 versus phase 3 |
| --- | ---: | ---: | ---: |
| Ordinary 8-canister rounds | 296 | 217 | +36.4055% throughput |
| Ordinary 16-canister rounds | 235 | 195 | +20.5128% throughput |
| Ordinary 8-canister batches | 4,674 | 4,610 | −1.3693% |
| Ordinary 16-canister batches | 4,569 | 4,465 | −2.2762% |
| Whole 8-canister instructions | 1,413,640,522,887 | 1,196,059,712,206 | −15.3915% |
| Ordinary 8-canister latency p50 / p95 | 161.4 / 171.6 s | 111.6 / 124.2 s | admission to completion |
| Ordinary 16-canister latency p50 / p95 | 117.0 / 132.6 s | 97.2 / 110.4 s | admission to completion |

Relative to the saved current-main59 prepared-priority control, throughput rises
49.7696% / 30.7692% and whole eight-canister instructions fall 21.8333%. Historical
control provenance limits remain in the build audit. Against matched Motoko the
candidate has only 24.8848% / 25.6410% of the full-drain throughput, and uses
6.22644 times the complete eight-canister instructions. The twofold target is
not achieved. The fixed feed also limits eventual proof; a higher-offer sweep
must be separately matched in both runtimes when a candidate approaches it.

| Per simulated second, full feed plus drain | 8 canisters | 16 canisters |
| --- | ---: | ---: |
| Endpoint logical messages | 1,382.49 | 1,538.46 |
| Wire frames, including results/events | 2,764.98 | 3,076.92 |
| Physical batch calls | 35.41 | 38.16 |
| Physical calls plus acknowledgement replies | 70.81 | 76.32 |
| Permanent blocks | 211.98 | 235.90 |
| Graph visits | 4,562.21 | 5,076.92 |
| Completed workflows, including children | 147.47 | 164.10 |

The ordinary and observed eight-canister runs have exactly the same 217 rounds,
4,610 batches and latency. All 6,440 SDK callbacks close 4,610 peer plus 1,830
continuation calls, and all 160 timer pairs close. Cleanup counts are zero.
Observed billed cycles increase only 0.0005654%; these prices are separate from
the instruction totals. Ordinary execution takes 169.76 / 172.69 host seconds;
observer execution takes 168.92 seconds. Process time and compilation remain
separately archived.

| Complete returning entry | Count | Mean instructions |
| --- | ---: | ---: |
| reactor_receive | 4,610 | 21,033,786.00 |
| reactor_turn | 1,830 | 502,644,096.83 |
| start | 18,000 | 5,558,994.54 |
| canister_global_timer | 510 | 756,722.33 |
| timer_executor | 160 | 25,846,516.09 |
| cdk_reply_or_reject | 6,440 | 11,575,737.49 |
| timer_scope_reply_or_reject | 160 | 776,496.69 |

The continuation includes all scheduled workflow, reducer, storage and transport
work; its mean is not an attribution to scheduler overhead. Canonical/observer
source and callback coverage are unchanged by measurement. The selected combined
lifecycle gates are recorded separately below.

## Full matched Chat results

The canonical Chat build keeps all 290 captured inputs unchanged. Its end commit
`7994a4d2` includes only documentation changes after launch; the 269 common
SDK/RRT/tool/config inputs match the Fourcans source `3a2c1606` byte-for-byte.
The original 15 API cases and the 66-message smoke pass. The smoke's short window
is correctly not qualified as a capacity measurement.

Both full runs preserve exactly 100,000 populated users, 2,000 channels, the
selected seed/payload/topology and original 120 feed rounds. They complete
79,920 workflows and unique commits, 323,676 visits, 83,916 task attempts,
78,676 logical requests plus 78,676 result frames, with zero rejected admissions,
ingress errors, traps, failures, duplicates or application/transport/physical/
callback debt. Chat uses an unrecorded reducer chain: these are unique application
commits, not permanent Rechain blocks.

| Full Chat, 100k users / 250 per subnet | Main59 control | Phase 3 | Phase 4 |
| --- | ---: | ---: | ---: |
| Complete returning-entry instructions | 1,783,000,029,680 | 1,689,978,131,923 | 1,614,564,245,103 |
| Ordinary feed plus drain rounds | 129 | 129 | 129 |
| Ordinary batch calls | 115,216 | 111,439 | 111,436 |
| Ordinary mean commit latency, including drain | 835.3625 ms | 778.8792 ms | 778.2958 ms |

Phase four uses 4.46242% fewer instructions than phase three and 9.44676% fewer
than main59. Its instruction factor versus matched Motoko is 1.12466. The same
fixed low offered load and drain rounds do not demonstrate higher capacity.
Over 42.957 simulated seconds, visits are 7,534.88/s, logical requests 1,831.51/s,
wire frames 3,663.01/s, batch calls 2,594.13/s and completions/commits 1,860.47/s.
Latency starts at workflow admission and excludes ingress queue waiting.

The whole observer counts 314,909 returning entries. All 111,475 peer callback
pairs and 4,013 timer pairs close; continuations and cleanups are zero. It uses
111,475 batches versus the ordinary 111,436, with slightly different latency.
Their +0.02236% cycle delta therefore does not isolate instrumentation overhead.
Ordinary/observer execution takes 328.37 / 330.15 host seconds, separately from
process time and the canonical build.

| Complete returning entry | Count | Mean instructions |
| --- | ---: | ---: |
| reactor_receive | 111,475 | 3,024,920.89 |
| send | 79,920 | 4,462,013.42 |
| canister_global_timer | 4,013 | 738,987.05 |
| timer_executor | 4,013 | 155,898,272.18 |
| cdk_reply_or_reject | 111,475 | 2,601,344.07 |
| timer_scope_reply_or_reject | 4,013 | 544,960.22 |

Native SDK and populated-app regression gates remain passing. The focused
[ValueSlot actual IC gate](../../../ver1/research/experiments/value-slot-ic/receipt.json)
passes all 10 checks, including owning aliases, fallback, late-trap rollback,
two KEEP operations, incompatible-contract rejection and bounded reclamation.
The unchanged [Takt lifecycle suite](../qualification/perf-round1-phase4-takt/receipt.json)
passes all 16 checks against exact combined source `3a2c1606`, covering typed
migration, KEEP, graph blocking, physical handler ownership, late/sibling
callbacks and unresolved ReadOnly addresses. Its 497-input outer source guard
and all four canonical artifact markers pass; actual execution takes 7.943 host
seconds, separately from compilation. These lifecycle receipts remain separate
from throughput. The selected phase-four promotion gates are complete; the
twofold Motoko performance goal remains unmet. Later ownership and head-layout
experiments are not part of these measurements.
