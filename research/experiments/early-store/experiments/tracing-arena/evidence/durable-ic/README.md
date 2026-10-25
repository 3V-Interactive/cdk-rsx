# Retained arena lifecycle proof

Frozen source `879bad5d` passed 25 native checks and nine actual PocketIC lifecycle checks. All 338 canonical source inputs stayed unchanged; three fresh canonical builds took 25.564 seconds total, emitted equal Candid interfaces and distinct Wasms. The actual run took 3.152 seconds and issued 66 explicit budget-one collection calls.

The fixture proves shared aliases/cycles, full collection and stale generation denial, read-only queries, changed-binary KEEP during partial grey marking and nonzero sweep, same-size trace-plan contract rejection before typed access, old-binary operability after rejection, and atomic late-endpoint rollback after object free/reuse and collector mutation. Each active KEEP compares the full image digest and all 27 saved diagnostics. Independent source and actual-result reviews are included.

This is one typed root-attached Store resource containing a fixed 512-object arena; internal objects have no Store resource or edge ledger. The fixture is not an RRT performance result or a 500 GiB, generational, dynamic-growth, general safe publication API, or old per-object weak-death qualification. The native escaped-handle rollback case remains unqualified; the actual IC trap restores the owning application heap with its saved arena.

`receipt.json` pins the source, raw results, artifacts and every archive member. `actual.tar.gz` contains the three canonical Wasms/interfaces/receipts, frozen input hashes, native logs, typed lifecycle runner and raw result. Source is reproduced from the commit; no duplicate checkout is archived. The unchanged native v1 packet remains in the parent evidence directory.

User steering stopped the proposed all-GC churn benchmark before implementation/build. The next experiment must integrate this lifetime model into the actual matched heavy RRT workload; this packet makes no instruction-speed claim.
