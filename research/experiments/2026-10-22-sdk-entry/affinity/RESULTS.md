# Winning-only allocation-priority candidate

Parent selected af832 for integration with explicit tradeoffs, pending actual final combined qualification. It is a promising optional Nyxus placement policy; its standalone strict no-regression status remains **REGRESSION**. No Main source was changed by this agent.

The candidate has one policy: GlobalHeap<2,1> remains transient/fixed lane0 and ignores hints; retained NyxusHintedHeap<3,2> keeps three slab origins but only two page-bin groups, separating write-hot from shared default/read-mostly allocations. The u8 priority defaults128 and affects future small allocations only. Direct runs stay headerless/unbanded, and allocation provenance controls free/resize independently of the current scope. No A/B features, compatibility adapter, persistent standard objects or whole retained-arena reset remains in product.

Same-artifact uniform128 versus hinted0/255 fixture:22 measured/diagnostic rows and4 lifecycle checks (2traps+2KEEP) pass. Complete read/query and later reads tie; mixed instructions−7.478%, pressure−4.497%, clone−18.408%, post-KEEP mixed−6.076%; churn adds200instructions (+0.00587%). Store capacity remains6provider pages for both intents, with Global placement/counts unchanged. All operation instructions, page unions/fees, latency, allocation pressure, clones, rollback and post-KEEP measurements are in FIXTURE.md and fixture-comparison.json. Query dirty tracking is unavailable, and the mixed profile/reference pair uses adjacent mutating states; neither is presented as a stronger proof. PNGs and pointer snapshots were visually inspected.

Both unchanged maintained RRT/RRts lifecycle gates pass5checks each: actual heavy graphs/typed block bytes, drained KEEP state/history preservation, fresh work after KEEP, pending-work rejection without state loss, and original wait continuing before later successful KEEP. Both complete Heavy16 raw audits pass exact work:18000roots+1200children,594000steps,202800attempts,180000endpoint messages,27600dispatches,360000Wire items,1024verified canonical blocks,7byte-identical graphs, zero ingress rejects/traps/reoffers. Different physical batching is measured, not reduced logical work.

| No-hint Heavy16 metric | Nyxus c865→af832 | Hylix c865→af832 |
|---|---|---|
| Complete replicated instructions |93,250,369,865→93,343,035,937 (+0.09937%)|371,741,160,372→369,143,220,456 (−0.69886%)|
| Heap page instructions |48,714,400,000→same|53,196,480,000→52,237,520,000 (−1.80268%)|
| Complete cycles |368,207,651,730→368,392,983,874 (+0.05033%)|920,563,758,761→915,017,015,376 (−0.60254%)|
| Primary+tail rounds |48+1→48+1|65+2→66+1 (67total both)|
| Workflow p50/p95/max ms |4800/11400/18600→same|21600/28800/33000→21600/28800/31200|
| Physical calls |2434→same|2066→2026|
| Wasm capacity bytes |269,484,032→same|269,484,032→same|
| Stable capacity bytes |0→same|274,530,304→279,314,432 (+4,784,128;+1.74266%)|
| Complete discarded/query instructions |10,155,703,833→10,155,355,189 (−0.00343%)|17,071,872,831→17,420,928,877 (+2.04463%)|
| Complete discarded/query heap fees |9,328,880,000→same|13,879,360,000→14,228,880,000 (+2.51827%)|

Nyxus strictly fails CPU/cycles non-regression. Hylix strictly fails stable-capacity non-regression despite lower replicated instructions/fees/cycles and improved maximum latency. Capacity is grown IC memory, not live bytes or host RAM. Discarded totals include the benchmark's actual query observations; counts/state differ with scheduling and are not a controlled same-state per-query latency comparison. Complete/primary/query/function metrics remain in the two machine comparisons; raw callback table-index labels are not semantic one-to-one function identities across modules. No pooled engine mean conceals these costs.

Old c865→af832 attempted KEEP rejected at actual manual Fourcans catalog admission before original restore. The official artifact/WABT/DWARF and observed blocks explain the generic unreachable; exact old module/state/full typed history assertions passed afterward. The longer gate failed later when a further old-code KEEP hit the server install-rate limit, so fresh post-rejection heavy work did not run. Raw compared values were not serialized before that later exception. ABI-OBSERVATION.md/JSON preserves these bounds and every original failure; it is not a whole-gate PASS. Old-code query execution after rejection did continue.

Source/native331checks/docs/IC peer pass. All1259native input hashes remain identical; final canonical guards check8316/12267/12199files. Product/fixture/docs incremental patches and portable-input caveats are in INPUTS.md/PORTING.md. Parent owns integration with the independent bulk Global reclamation candidate and its new Main artifacts; none of these measurements qualifies that combined binary. All owned servers and target/native/actor leases are released.
