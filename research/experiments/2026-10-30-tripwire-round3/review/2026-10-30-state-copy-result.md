# Detached publication result

Accept detached state publication as a standalone Heavy16 performance result.
The candidate saves 546,379,656 complete instructions and 1,092,759,312 cycles,
with identical work, physical entries, traffic, page charges, latency and grown
memory. Composition with receive still needs its own exact artifact and run.

The frozen pair is factory `8567ee73` / unchanged SDK `ca57c291`, installed Wasm
`b1cef1bcdcc3d18d725e811049d5615ec5d2a3911d816deadf773eb0c80073a5`.
[Canonical audit](state-copy-canonical-review.json) rehashes all 998 source
payloads and 24 outputs. Only `engine.rs`, its private commit helper and its
tests differ. Installed size is 3,660,004 bytes, +10,824 (+0.296615%) against fresh
control, within the requested approximately 2% budget.

[Source proof](state-copy-source-review.json) checks all existing-row guards and
lookups precede mutation, exhaustive field coverage, whole Task ownership,
identity/sort position and immediate release of displaced owners after guards.
Fresh insertion and missing-row reinsertion remain. No memory version,
persisted representation, graph, retry identity, uncertainty, timer or physical
accounting change is made. Native qualification separately reports 188 passing
checks, including held-loan errors, post-guard Drop, missing-row insertion,
reentrancy/recovery/migration and all seven application graphs.

[Independent raw audit](state-copy-raw-audit.json) verifies all 1,648 shards and
44,252 rows with zero cycle residual.
[Matched comparison](state-copy-matched-comparison.json) establishes:

| Complete finished replicated measure | Candidate | Change |
| --- | ---: | ---: |
| Instructions | 81,770,459,808 | -546,379,656 / -0.663752% |
| Included page instructions | 42,200,160,000 | 0 |
| Cycles | 343,327,078,616 | -1,092,759,312 / -0.317275% |

The entire saving is the timer executor's non-page remainder. Other entry roles,
all page events, calls/bytes, captured pricing/configuration, 29.4-second model
time, latency summaries and grown Wasm/stable capacity match exactly. The cycle
saving is twice the instruction saving under unchanged fees.

[Deployed Wasm inspection](state-copy-and-flat-static-review.json) finds zero
`memory.copy` or `memory.fill` sites in the new fanout `save_node` and
`save_execution` bodies, versus the control's whole-row copies. The candidate
bodies are 1,168 and 868 bytes respectively. Missing-row clone/insertion remains
in called slow helpers, and unrelated reads/creation can still copy complete
rows. This is compiled evidence for the intended change; no candidate profile
assigns every saved instruction to an individual copy site.

The [local exact compiled catalog probe](compiled-catalog-repeat-probe.json)
also computes the same `5f69e9fc…41cfc030` digest for control, state-copy and
boxed streaming. Each admits its own and control's saved digest, restores its
stack and invokes no IC import; each raw admission operation sequence matches
its installed counterpart. This corroborates the unchanged persisted contract.
It is a pure local hook diagnostic, not an actual IC KEEP/recovery test or a
waiver of physical-handler/application drain rules.
