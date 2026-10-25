# Reuse decoded descriptors inside Write ownership machinery

`e210258b` is a performance candidate on selected cache 306, with Reactor 1ee and
no result-pool/compact-value changes. It reuses the existing Write descriptor
cache in private creation, graph, retirement, finalization and reclaim paths.
Raw-slot callers retain their structural and old-incarnation checks before live
admission; validated callers retain the original identity, owner, serial,
liveness and storage checks. It adds no cache footprint, public API, persistent
format, ownership pin or finalization boundary.

| Gate | Result versus selected 306 |
|---|---|
| Focused native | 127 tests pass; recycled pending slots, current cached bytes, wrong-owner structural error and bounded cleanup covered |
| Populated SDK |96 rows, 288 intervals, 2,568 calls; all behavior/memory exact; no positive instruction rows; heap/upstream exact |
| Four short |Whole instructions −1.8480%;18→19 rounds,465→475 batches; latency unchanged |
| Four full 8 |Whole instructions −2.2307%;187→185 rounds,3477→3411 batches; p50/p95/max97.2/106.2/108.6→94.8/105.0/107.4 seconds |

Both Four modes complete the exact matched work and drain every tail, with no
errors/rejections/traps; ordinary and observer placements agree in each pair.
Full 8 comprises 19,200 workflows, 594,000 visits, 180,000 deliveries, 27,600 blocks,
360,000 wire frames and 202,800 attempts. Whole-entry Counter0 falls from
956,011,275,696 to 934,685,201,634; ordinary cycles fall 2.0533%. The short scheduling
regression is preserved above rather than hidden by the favorable full run.

A test-only native count probe checks full cached descriptor bytes against the
backing memory while counting only real Store decoder calls. Ranked widths
1/8/32/64/128 reduce calls 60/711/3523/7666/16580 to 21/408/2330/5308/12250, with exact
final state and budget-one cleanup units. These counts prove the mechanism;
they do not assign the IC saving solely to those decodes. Four compilation took
173.48 seconds in the reviewed parallel canonical builder; 568 compiled inputs
and 20 harness inputs stayed fixed. The SDK's 356 source/config inputs stayed fixed.

The prior stale cache-page test was corrected separately in `f0016e3b`
(main `a75b7fdf`), with a noncolliding admission test and explicit full-key collision
case. Initial failures and setup errors remain in the archive. Sparse checkout
pruned initial ignored native probe outputs, so the small pair was repeated once
into shared ignored storage; the recovered counts agree exactly. No unchanged
IC workload was rerun for packaging.

The [receipt](receipt.json) pins the source, commands, raw rows, output hashes,
member hashes and limitations. The compact archive includes unique measurements
and reproducers, not duplicate qualified control binaries. Artifact paths in the
receipt remain immutable shared ignored outputs. Independent source review is
`ef80c018`; its exact receipt is included. Full 16, Chat and fresh actual lifecycle
qualification remain pending on whichever final composition is selected. There
is no Motoko parity or final adoption claim.
