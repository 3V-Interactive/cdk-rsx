# Fresh phase-four coarse IC attribution

This packet profiles exact adopted phase-four production `e44b8efd` with selected
diagnostic-only synchronous probes. The fresh canonical build keeps all **551
captured inputs unchanged**, generates its current native Candid interface and
passes all six canonical output hashes plus observer inspection/Candid checks.
It is not a runtime optimization candidate or a full-heavy diagnostic run.

The unchanged short workload completes **1,920 workflows, 59,400 visits, 18,000
logical deliveries, 2,760 blocks and 36,000 frames**. Every application,
transport, physical-handler and callback tail is zero, with no rejection,
failure, trap or cleanup callback. All 767 SDK callbacks close 568 peer calls
and 199 continuations; all 22 timer pairs close. All 16 before/after snapshots
have stack depth and overflow count zero.

| Same exact short work | Whole-only phase four | Coarse diagnostic |
| --- | ---: | ---: |
| Complete returning-entry instructions | 109,746,636,650 | 122,413,184,274 |
| Feed plus drain rounds | 20 | 21 |
| Physical batches | 525 | 568 |
| Returning entries | 3,324 | 3,446 |
| Completion latency p50 / p95 / maximum | 9.6 / 10.8 / 10.8 s | 9.6 / 10.8 / 10.8 s |

The **11.5416% instruction delta** includes probe bookkeeping, code-generation
and changed placement. It is not a constant per-call cost to subtract. Exclusive
spans total 94,843,446,695 instructions; the unprobed remainder is 27,569,737,579
(22.5219%). Inclusive rows overlap and must not be added.

The [receipt](receipt.json) includes all 20 nonzero categories, exact callback
and work counts, endpoint means, snapshots, source/build identities and an index
of archived evidence. `result.json.gz` preserves the raw result and embedded
harness source. `source.json.gz` preserves the complete diagnostic source.
`artifacts.tar.gz` preserves canonical and observed Wasms, current DIDs, hash
manifests, metadata and the observer proof. The source patch, patch script,
bounded lockfile delta, build log and original preflight failures remain intact.

The synchronous accounting/mask/query-suppression module is **byte-identical**
to the archived qualified profiler, including its five existing tests. No
unchanged accounting test was rerun. There are 28 selected hook sites using the
existing 58 labels; unselected rows are zero because they are uninstrumented.
MetadataRead now includes `descriptor_field` and public `meta`; ReferenceCollect
includes replace/add/remove. Same-category nesting is accounted disjointly.
Cell categories include unprobed Native lift/lower. Physical-byte units are zero
by design in this coarse pass. These boundaries differ from the historical
prepared-priority fine profile; category shares cannot be compared directly.

The canonical build takes 623.637 host seconds: tool 0.16 s, native 4m26s and Wasm
5m55s, with 16 jobs, both content-freshness settings and no package/target lock
wait messages. Native/Wasm feature equality and the fresh descriptor are kept.
Diagnostic dependencies add only executor→Store and Store→sys to each lockfile;
all resolved package entries/checksums otherwise remain unchanged. The first
locked preflight caught those missing edges before compiling; an offline full
metadata attempt then requested unused `r-efi`. Both setup failures are archived.

Measured IC execution takes 12.837 host seconds and the enclosing process 17.677
seconds; simulated time is 12.6 seconds. These scopes remain separate from build
time. The [research interpretation](../../phase4-coarse-profile-2026-10-19.md)
keeps source facts, diagnostic evidence and optimization hypotheses distinct.
