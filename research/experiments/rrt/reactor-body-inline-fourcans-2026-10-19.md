# Reactor body policy: matched Fourcans results

The isolated body policy reduced complete full8 instructions by **19.7031%** and ordinary rounds from **174 to 152**. The short workload had lower instructions but took one additional round. This evidence selects the mechanism for the final composed gate; it does not qualify the later compact-value composition.

The candidate is the exact production change from `7e7f9601`, `584133b4` and `44babe7b`, compiled at `bb90e18b` on selected `8b239b71`. Bodies use a 256-byte inline bound while routes and operation identities retain their 32-byte policy. Private Incoming, Completion and Publication records use the existing typed `IndirectMap`; the compact B-tree index avoids widening its leaf allocation class. There are no changes to wire types or bytes, scheduling, budgets, limits, ACK prefixes, retries or timers. The held saved-wire, writer, descriptor and compact-value experiments are absent.

| Matched workload | Whole returning-entry instructions | Ordinary cycles | Ordinary rounds | Ordinary batches |
| --- | ---: | ---: | ---: | ---: |
| Short: selected 8b | 82,209,534,985 | 188,139,090,845 | 18 | 470 |
| Short: body policy | 66,969,339,875 (−18.5382%) | 157,321,320,065 (−16.3803%) | 19 | 430 |
| Full8: selected 8b | 900,225,108,868 | 2,018,559,070,368 | 174 | 3,545 |
| Full8: body policy | 722,852,821,736 (−19.7031%) | 1,655,206,608,623 (−18.0006%) | 152 | 2,935 |

The short p50 improved from 5,400 to 4,800 ms, but p95 and maximum each increased by 600 ms, to 8,400 and 10,200 ms. Full8 improved p50 from 89,400 to 77,400 ms, p95 from 98,400 to 85,800 ms and maximum from 101,400 to 87,600 ms. Ordinary and observed placement, rounds, batches and latency matched within each arm for both workloads. Instructions include all observed returning entries and matched observer overhead; cycles and latency come from the ordinary artifacts. Independent PIC processes ran concurrently, so their wall times are not a serial iteration comparison.

Both arms used the same eight-canister configuration, 600 ms rounds, 500,000,000-instruction turn budget, concurrency 4,096, 40 callback units, 1,024 items, 1,900,000-byte batches and the same offered load. Short uses three arrival rounds; full8 uses thirty. Full8 performed exactly 19,200 workflows, 594,000 workflow visits, 180,000 endpoint deliveries, 27,600 blocks, 360,000 frames and 202,800 task attempts. All expected prefixes, per-canister counter sums, callback closure and logical/physical tails passed, with no trap or rejection. Short performed one tenth of that work. Controls are reused by exact hash from the selected qualification, without saved-state reuse across layouts.

The canonical native interface and Wasm stages overlapped: native 94.045 s, Wasm 146.470 s, total 147.240 s. All 565 frozen inputs remained unchanged, and the freshly generated DID exactly matches the selected control. Candidate ordinary Wasm is `41130bb38ed68feb9233d3ccaceb0e3df085c9e763108be414f6865b5d024711`; the observer is `e23ddd35d5cf021badcafdc399006f00634e72168f31cc9c0587407f67b5c78e` and preserves original function bodies. The packet records build settings, canonical markers, harness pins and independent short/full8 audits.

The [tiny IC results](reactor-body-inline-tiny-ic-2026-10-19.md) remain material limits: 128-frame 32-byte bodies regress by 10.4–12.5%, 304-byte bodies by 4.7–5.3%, and 65 KiB bodies by 0.18–0.29%. The 48- and 198-byte batches improve by 70.2–72.7%. These are single matched mechanism trials, not an arbitrary-workload guarantee. Fourcans' ordinary dispatch and observation replies fit within 256 bytes, but no frame-size histogram was inferred from block or success counts. Native allocation reductions and singleton overhead are recorded separately in the [geometry and native report](reactor-body-inline-native-2026-10-19.md); these Four measurements do not establish a heap-footprint claim.

The final composition adds compact values and preserves the selected pooled outcome map. Its frozen source is `623f8d6b`; it requires its own SDK comparison, Four8/16, Chat, changed-binary KEEP, separately attributable old-layout rejection, large fallback/alias, rollback and partial-join gates before integration. No body-only Chat or full16 build is needed for this decision.

The compact [qualification receipt](qualification/reactor-body-inline-fourcans-2026-10-19/receipt.json) pins all candidate raws, commands, canonical metadata and audits. Existing controls remain referenced by hash rather than copied again. This is a research-only packet and does not change production sources.
