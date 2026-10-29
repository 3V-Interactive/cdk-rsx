# Heavy16 — published IC Wire 0.7.21

SDK `752637b4f8db93287b2abaa742e3036bb0360acd` replaces its local codec fork
with the published crate. Frozen harness `bfd3d926` and all seven workload
graphs match the [qualified control](bench-2026-10-28-compatibility-tooling.md).
PocketIC SHA-256:
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

Both candidates passed the full artifact/source/work audit. Each completes
18,000 roots, 1,200 children, 594,000 steps, 202,800 attempts, 180,000 endpoint
messages, 27,600 dispatches and 360,000 wire items. Each verifies 1,024 sampled
blocks, with zero ingress rejects, traps or reoffered frames.

Totals below cover replicated execution **through the maintenance tail**.
Discarded query instructions are retained separately in the evidence. This is
one matched capture per candidate, not a statistical latency study.

| Metric | Nyxus control | Nyxus published | Hylix control | Hylix published |
| --- | ---: | ---: | ---: | ---: |
| Complete instructions | 91,443,118,419 | 91,522,889,570 | 368,554,918,082 | 370,092,109,319 |
| Instruction change | — | +0.0872% | — | +0.4171% |
| Heap page-access instructions | 47,635,120,000 | 47,527,440,000 | 53,246,880,000 | 52,755,120,000 |
| Complete simulated duration | 29.4 s | 29.4 s | 36.6 s | 39.6 s |
| Root p95, receipt → completion | 12.6 s | 12.6 s | 26.4 s | 27.6 s |
| Workflow p95, admission → completion | 11.4 s | 11.4 s | 25.2 s | 27.0 s |
| Physical calls | 2,434 | 2,434 | 2,160 | 2,080 |
| Fleet Wasm memory bytes | 269,484,032 | 269,484,032 | 269,484,032 | 269,484,032 |
| Fleet stable memory bytes | 0 | 0 | 245,039,104 | 239,403,008 |
| Complete cycles | 364,593,148,838 | 364,752,691,140 | 914,959,914,759 | 917,787,254,905 |

Nyxus is close to the control, with unchanged measured latency. Hylix performs
the same work with fewer calls, page fees and stable bytes, but takes more
instructions and finishes 8.2% later in this capture. This adoption is not a
performance improvement. In particular, lower page fees do not establish lower
total instruction cost or latency.

Candidate prepared Wasm hashes:

- Nyxus: `9d8a65c8ec4417d0aec5d0cbef6d32eb5dfb4f5e6c9491158589a9f484f222da`.
- Hylix: `88c54de28b0a32d59f66768158028c74223bd0b3b2e3fde9115f035284b91665`.

See the [integration and evidence packet](../../experiments/2026-10-29-published-ic-wire/README.md)
and its [exact comparison](../../experiments/2026-10-29-published-ic-wire/comparison.json).
The performance comparison isolates the codec on the frozen application source;
it is not a qualification of every subsequent Rechain application change.
