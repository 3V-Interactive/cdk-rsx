# Independent review: heartbeat at 500M

**PASS for the isolated experiment.** The recorded work, complete execution accounting,
source/artifact identity and observed closure agree. This adds a runtime-parameter
measurement, not production selection or new recovery qualification.

The heartbeat Wasm is unchanged from the [1.5B experiment](../ic-review.md):
`e18ec43f207b6199d901a330c1a89ad1098dacf880a29121c2ef2a878c018555`,
built from `d52a47897b58b1b2f4145ee74cdf679e31737c27`.
The same manifest, 43 committed host-source hashes and pinned custom server
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`
match. The two heartbeat invocations differ only in numeric budget and output
directory; the timer control uses the same effective 500M configuration.
The process exited 0 with unchanged guarded inputs. Build/native evidence is reused.

| Complete workload | Timer 500M | Heartbeat 500M | Heartbeat 1.5B |
|---|---:|---:|---:|
| Instructions | 387,047,832,983 | 385,831,216,188 | 370,417,052,674 |
| Included heap-page component | 70,438,560,000 | 68,704,560,000 | 53,075,200,000 |
| Observed cycles, separately | 957,056,854,988 | 955,395,138,978 | 908,317,234,699 |
| Primary + maintenance rounds | 61 + 1 | 81 + 1 | 68 + 1 |
| Peer calls / scheduler turns | 2,531 / 726 | 3,392 / 695 | 1,933 / 448 |
| Root latency p50 / p95 / max, seconds | 19.8 / 26.4 / 30.0 | 33.6 / 40.8 / 42.0 | 16.8 / 24.6 / 34.8 |
| Wasm capacity after drain, bytes | 655,753,216 | 626,458,624 | 684,064,768 |

Heartbeat 500M saves **0.3143% instructions** and **0.1736% cycles** against timer
500M, but takes **32.2581% more simulated time**. Against heartbeat 1.5B, it costs
**4.1613% more instructions**, **29.4476% more heap-page instructions** and
**18.8406% more simulated time**. The included page component rises by
15,629,360,000 while the remainder falls by 215,196,486 instructions.
The remainder includes other IC/Wasm costs; it is not pure CPU.

All 48 compressed traces across the three arms independently match their hashes
and sizes. Every range is sorted, disjoint and in bounds; dirty regions are a
subset of accessed regions and each row satisfies `80000 * (A64 + D64)`.
Final archives reproduce all per-file/API totals and primary sequence prefixes.
All finished replicated APIs are counted; query/composite/inspect rows are separate.
The candidate has 25,488 replicated entries and zero recorded errors. Its included
maintenance tail is 16 heartbeats, 15,240,705 instructions and 110,481,410 cycles.

The candidate breakdown is 704 heartbeats (333,964,715,771 instructions),
18,000 start updates (19,007,650,117), 3,392 receive updates (24,107,901,138),
and 3,392 reply callbacks (8,750,949,162). No timer pump or `reactor_turn` entry
appears. The largest heartbeat is **505,336,103 instructions**, sequence 25341;
39,200,000 of those are included heap-page instructions. The 500M scheduler
threshold is cooperative: completing a step, executor polling and teardown can
overshoot it. This is not an IC hard cap or proof of a DTS pause.

All 18,000 requests, 19,200 workflows, 594,000 visits, 202,800 attempts,
180,000 endpoint messages, 27,600 blocks and 360,000 wire frames match.
There are no rejected requests, observed traps or reoffered frames. The 1,024
canonical samples pass and all sixteen final certified tips are 1724.
Workflow/transport queues, physical calls, callback permits, cached pending work
and observed Store debt are empty. Every ingress accesses and dirties exactly
its expected one PageLog payload region (371/371/371/12 records per canister
in Wasm regions 36/37/38/39); its other whole-entry pages remain counted.

These are single matched runs. Root latency includes the durable request queue
but excludes waiting in the IC ingress queue. Memory reports logical Wasm capacity,
not live bytes or physical RAM. The tracer omits aborted DTS attempts and exposes
no pause count. Custom binary-to-source correspondence remains user-reported.
The prior source/native review supports the synchronous controller design, but no
new actual heartbeat trap-injection or KEEP test is claimed. Prior warmed idle
cost is separate and is not subtracted. The parent README and summary agree with
this review. Exact checks, raw hashes and comparisons are in
[independent-review.json](independent-review.json).
