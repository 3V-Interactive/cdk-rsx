# Initial unified allocator: rejected SDK checkpoint

Candidate `67ea4204` replaces the old transient allocators with one extent/slot engine. Its 33 focused native tests passed, but the unchanged populated SDK screen still regressed. Broad SDK, Heavy16 and IC lifecycle qualification were not run for this candidate.

The cheap gate used retained and stable apps at 100,000 accounts, 100,000 stock records and 10,000 existing receipts, populated in earlier committed calls. It contains 24 intervals / 214 measured updates, with the same typed endpoints, observer, actions, outcomes and state checks as the [qualified control](../sdk-screen/README.md). Each restored interval receives one untimed no-op; consecutive updates receive no intervening warmup.

| Control | Control instructions, 107 updates | Candidate | Change |
|---|---:|---:|---:|
| Retained | 227,980,733 | 245,526,582 | +7.70% |
| Stable | 204,473,617 | 223,225,472 | +9.17% |

These are sums of the metered generated-wrapper totals, including the small existing observer overhead. They are not cycle conversions or operation-body counters. Distributed stable preview increased from 762,413 to 925,568 instructions per call (+21.40%).

The installed PocketIC executable had changed since the control was qualified. We reran the unchanged control Wasms on immutable server `1fc9e6f5…`; all 96 intervals / 856 updates reproduced the previous whole-instruction totals and cycle debits exactly, with matching business behavior. This establishes observed workload equivalence, not binary identity. Candidate measurements used that same new server.

The existing host-only native trace helper ran three selected calls with tracing off and on, from identical populated snapshots. All counters, cycles, outcomes and state matched the normal SDK screen. The native instruction count matched the wrapper count for these calls.

| Selected call | Total delta | Page-instruction delta | Other-instruction delta |
|---|---:|---:|---:|
| Retained preview | +178,466 | +160,000 | +18,466 |
| Stable transfer | +180,350 | +160,000 | +20,350 |
| Stable preview | +178,810 | +160,000 | +18,810 |

Every call added only tracking region **33**, `[2,162,688, 2,228,224)`, to both the accessed and dirty sets. No regions were removed and persistent-region sets were unchanged. The overflow metadata region implicated in the previous candidate was absent. The measured charge is 80,000 instructions for each added accessed/dirty region. These traces identify physical regions, not individual object ownership or pre-body phases.

[Comparison](comparison.json), [native comparison](native-comparison.json), [candidate samples](candidate.json.gz), [native samples](native-trace.json.gz), [raw host responses](native-http.json.gz), and [provenance](provenance.json.gz) preserve the evidence. [Qualification](qualification.json) records artifact/source identities and counts. All 428 candidate source inputs and 72 native-trace inputs stayed unchanged; before/after artifact and runner/server hashes match. The actual owned server PIDs were terminated and recorded. The full control samples are reused from the existing packet rather than duplicated here.
