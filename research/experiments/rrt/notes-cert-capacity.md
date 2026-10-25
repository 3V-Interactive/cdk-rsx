# Certification callback-capacity subscription

This isolated candidate starts at selected main `2843c959`. Rechain's single IC
driver combines certificate publication with optional archive maintenance. Its
readiness reads shared callback capacity only when `ArchiveConfig` is present;
certificate-only readiness depends on the publisher deadline. Register that
driver with `capacity = controller.config.is_some()` so callback permit changes
do not invalidate a certificate-only driver's known readiness. The registration
body moved into private `Controller::register` so tests exercise the actual
startup path. Startup order and Weak ownership are unchanged.

Archive-enabled registration still subscribes, keeps its eight-unit permit
requirement and fresh root selector, and continues to defer uncertain inline
work. Certificate deadlines still become Control readiness at their original
time. This does not transplant heap HRRT's general inline refresh into a live
RRT Store scope, change scheduler policy, call a user handler, or add a second
Store acquisition. Motoko separates these drivers: TipCertification subscribes
with capacity false; ArchiveManager subscribes with capacity true.

Full native+wasm locked/offline metadata resolved both workspaces before freeze.
All 15 Rechain library tests passed, including two actual-registration cases:
certificate-only permit acquisition/release allows unrelated inline work before
the saved certificate deadline and still defers due Control; archive maintenance
continues to reconcile blocked/released capacity outside a deliberately unavailable
root selector. Existing cleanup, archive retry and creation reconciliation tests
also passed. The first compile failed only because a new test imported
SchedulerSettings from `wire` instead of the crate root; its log is preserved,
and the corrected test/source guard passed. There was no IC work in that attempt.

Native evidence is under
`/srv/shared/code/icrustmem/rrt/tmp/perf-round8/rrt-cert-capacity/`.
The matched full heavy16 pair completed on frozen runtime `197e770c`.
The canonical build passed in 143.80s, native fresh DID exactly matched the
selected control, and all 564 committed inputs stayed unchanged. The actual
measured host files were byte-identical to the reused control's embedded sources.
There was no mask, extra workflow, forced GC or control rebuild. Reused Wire
verifier SHA256 was `5f750df43b8bc40eabdd0156a67ceabcaa5b569a792396af7e2a8f289b223b23`.

Both ordinary and observer runs completed 18,000 roots, 19,200 workflows,
594,000 visits, 202,800 attempts, 27,600 business blocks and 360,000 wire items.
All 1,024 canonical samples, sixteen final certified prefixes through 1,724,
callback closure and zero transport/scheduler tails/traps passed. The normal
publication tail ran certificate work; it did not add business work. Whole-entry
instructions include that tail and the original returning-entry observer.

| Metric | Selected cached-Wake control | Certificate-capacity candidate |
| --- | ---: | ---: |
| Complete-entry instructions | 534,809,567,869 | 532,850,053,974 (−0.3664%) |
| Ordinary cycles including tail | 1,257,442,104,838 | 1,252,506,897,069 (−0.3925%) |
| Primary + publication rounds | 85 + 1 | 85 + 2 |
| Physical batches | 2,558 | 2,466 |
| Admission-to-completion p50 | 32.4s | 31.2s |
| Admission-to-completion p95 / maximum | 44.4s / 47.4s | 45.0s / 48.0s |
| Post-tail logical Wasm memory, all16 | 17,829,986,304B | 17,833,132,032B |

Initial logical Wasm memory was the same 17,235,443,712B; the candidate ends 3MiB
higher across sixteen canisters. These are management logical allocation totals,
including the retained reservation, not live payload or resident RAM. Instructions
improve slightly but completion/certification and upper latency do not. The parent
keeps this candidate **unselected**; no reruns or production merge follow. Its
source still identifies a real irrelevant subscription and may be explicitly
included in a later measured composition, rather than silently adopted.

Compact evidence under the shared output folder above:

- `canonical/process-receipt.json` and `frozen-inputs.json`: checksum+content-fresh guarded native/Wasm build; copied tools and released target locks.
- `fourcans-outer/manifest.json`: observer Wasm SHA256 `8cf5a60df789f2266741e1b3f73f3b8533a6b72c7afb0108d7cd59f433e3485c`.
- `full-ordinary-16/heavy-*.json`: untouched raw SHA256 `a991f9d0875a03c5519200165e4e14f2548ffc9a0069f0a65b2848382f7abf3b`.
- `full-observer-16/heavy-*.json`: untouched raw SHA256 `617dc4f444ef2d775d72ca0dd40fb29cd2b92e6d6f848da17502a1782ecf9417`.
- `full16-audit.json`: recomputed primary+tail entry deltas, workload, closure and comparison; SHA256 `ffdaefec1f4cac7cdba21d8824e0973542717d85fcd9ced5830b099378d136a1`.
- `source-independent-review.json`: independent source/native PASS; independent full16 PASS is `independent-heavy16-review.json`, SHA256 `8780bb869f1a8c55d9e857583947b1e4c7ad1f0a60d743910a1bd3923bd3ed45`.

A local postprocessing attempt reused two zero-tail diagnostic assumptions: it
expected primary certificates already final and all scheduler counters unchanged.
The actual normal publication tail advances certificate prefixes and scheduler
turn/step counts, as it should. The corrected audit compares final certificates,
keeps business/transport fields identical and accounts for those scheduler turns.
The failed audit receipt is preserved; raw measurements were not changed or rerun.


The independent audit found a small observer perturbation: ordinary/observer
rounds 29/30 differ by one admission and twelve visit placements. Final state,
85 primary rounds, packing, latency and publication tail agree. This report does
not claim exact ordinary/observer placement. Both tail entry series were checked
independently, rather than assuming a zero-cost publication tail.
