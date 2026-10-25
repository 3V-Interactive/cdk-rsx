# Counted ownership: rejected short IC screen

The canonical short exact-work pair shows no performance win. The counted
runtime is rejected for now; no full, lifecycle or specialization-tuning gate
follows this result. The earlier native mechanism and 96-row SDK evidence remain
valid at their recorded sources and do not establish RRT improvement.

| Metric | Selected 87e control | Counted composite |
| --- | ---: | ---: |
| Complete returning-entry instructions | 100,180,282,363 | 100,369,338,971 (+0.1887%) |
| Ordinary cycle debit | 224,321,603,552 | 224,732,339,892 (+0.1831%) |
| Feed plus drain rounds | 18 | 19 |
| Wire batches | 503 | 508 |
| p50 / p95 completion latency | 7.2 / 8.4 s | 7.2 / 8.4 s |
| Maximum completion latency | 9.0 s | 10.2 s |

Both ordinary and observer placements/latencies agree within each artifact pair.
Every configuration key matches the corresponding selected control, including
timing, budget, admission, topology and callback limits. All four runs complete
exactly 1,920 workflows, 59,400 visits, 20,280 task attempts, 18,000 deliveries,
2,760 block dispatches and 36,000 offered data frames with no reoffers, errors,
traps or workflow/scheduler/transport/callback tails. The 512 canonical block
prefix checks and certificate positions match; that is not exhaustive body
verification of every block. This short workload is not a capacity estimate or
the full heavy acceptance workload.

Frozen composite `0a7c68d8` contains counted cleanup `32eeb066` plus separately
qualified const-SHA product `988761be` and mechanical consumer locks. The control
is the selected canonical `87e836c4` artifact. Its source also predates later
compile-only Memory-authority changes, comments and native test support. The
archive records all 18 changed common source inputs and the composite source
diff; RRT source is unchanged. Thus this is a candidate-level result, not isolated
instruction attribution to counted publication or narrow metadata writes.

Entry composition is also mixed: turn count remains 152; timer executors change
42→41, receives 503→508 and their reply callbacks 655→660. Receive work falls
22.8 million instructions while timer execution rises 103.9 million and turn
work rises 59.9 million. These are complete-entry changes with different work
placement; they do not isolate a metadata operation. The native diagnostic's
mostly-one deltas and unchanged new/last-edge count-one traffic remain relevant
limits on the original larger-multiplicity hypothesis.

The fresh canonical build took 152.464 seconds, with native interface and raw
Wasm stages overlapping (98.999 and 151.757 seconds). All 567 guarded source
inputs stayed unchanged; workers exited and canonical Candid/markers passed.
Observed wall time is separate from the IC run and is not a controlled attribution
of the build improvement to SHA alone. Canonical ordinary DID matches 87e.
The existing 16 harness/observer pins are unchanged. Whole returning-entry
Counter0 includes original receive/turn/timer/callback work and the existing small
observer overhead; scheduler-only round work is outside it. Ordinary cycles stay
separate. No no-op was subtracted.

`receipt.json` indexes a compact archive of four raw runs, exact configuration,
entry deltas, source snapshot/diffs, canonical metadata and process provenance.
Executed ordinary/observer Wasms remain immutable under main
`rrt/tmp/perf-round3/counted-ownership-*`; their paths/hashes are indexed rather
than duplicating them here. Keep or owner-archive those files before cleanup.
`audit.py` checks this packet and the recorded source/artifact references without
rebuilding or rerunning any workload.
