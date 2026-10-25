# Small stable workflow node sets

Candidate based on combined control `c5750e15` (887,044,844,143 complete
Heavy16 instructions /145 rounds, artifact `0f7f0d31…`). Native Takt already
uses a small sorted live-node container. The stable port used a general B+tree
for the same normally singleton set. This experiment replaces that container
with a sorted stable Vec, reserving one row initially, geometric growth for
larger sets and retiring its empty buffer after the final removal. IDs retain
their full sparse u32 domain, ordering and inclusive/exclusive range semantics.

Stable Vec gains compile-selected `get_field`, using the existing typed Field
proof plus normal slot and provider liveness checks. Multikey searches decode
only node IDs; singleton access fuses key/payload into one full row read.
Physical reads can include allocator headers or prefixes; this does not imply
only four raw bytes per key or suppress first-touch charging.

Focused validation passes: seven stable-sequence tests and twelve Takt tests.
The counted 1,024-byte cold-field test checks zero unrelated decodes, eight
logical field bytes, 24 provider bytes including header, no writes and no I/O
for an out-of-bounds slot. Existing owner-count and sparse/range tests pass.

## Complete actual IC result

Frozen `de970fa8`, Wasm `0d301fad2a94fee39f941fb8b085be5c15384eed37fe0055b83ee3c312ffd329`, passes the canonical public Wire
check and complete unchanged Heavy16. The independent workload auditor passes
all exact counts: 19,200 workflows, 594,000 visits, 202,800 attempts, 180,000
endpoint deliveries, 360,000 frames and 27,600 blocks; seven identical JSON
graphs and 1,024 typed block samples. There are zero traps, rejects or reoffers.

| Complete metric | Combined c575 control | Sorted node Vec |
| --- | ---: | ---: |
| Instructions | 887,044,844,143 | 857,395,964,473 |
| Rounds including normal maintenance | 145 | 149 |
| Stable grown bytes | 375,586,816 | 284,426,240 |
| Wasm grown bytes | 269,484,032 | 269,484,032 |
| Admission-to-completion p50 / p95 / max | 69.0 / 79.8 / 82.8 s | 71.4 / 81.6 / 84.6 s |

This is **3.342433% fewer complete instructions** and
**24.271506% less stable capacity**, with four more simulated
rounds and the recorded latency tradeoff. Capacity is grown bytes, not live
allocation or RSS. Select for a second combined test with the independent Box
carrier and arena-prefix changes because the user prioritizes instructions;
none of these individual gains establishes an additive combined result.

Raw evidence stays in `rrt/tmp/stable-round3/nodes/`. The canonical build and
unchanged `rrt/tools/run-heavy.py` invocation use pinned PocketIC 16.1.0 binary
`1fc9e6f5…` at API42653, the ordinary 500M cooperative turn limit, 16 canisters
and all unchanged rate/batching/topology flags. The source/artifact guards pass
before this report-only update. No behavior, work or budget changes.
