# First frozen tracing-arena native gate

The [receipt](receipt.json) indexes the final build, 18 passing tests and 30 fresh churn processes. [churn-final.tar.gz](churn-final.tar.gz) includes the exact native binary, source/dependency hashes, Cargo output, commands, raw rows and summary. It contains no copied production source tree; the experiment's parent commit pins the unchanged selected SDK implementation.

The source guard covers 301 Rust/manifest/lock/tool inputs before and after build, then again around the timed matrix. Cargo used the pinned compiler, six jobs, `CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true` and `CARGO_BUILD_FINGERPRINT=content` in the exclusively leased warm `contract-pair` target. Build and test compilation times are separate from measured work. The final ELF differs from the earlier development ELF; the final matrix was rerun rather than inheriting preliminary timing claims.

Reproduce with the environment and manifest in `build-receipt.json`, then run `churn-next {store|arena|heap} {1000|10000}`. The archived `run-churn.py` records five rotating fresh-process triplets at each size and checks every logical checksum. Its absolute paths describe the original run; choose a fresh result directory for a new reproduction. Each raw output is created exclusively to avoid replacing prior evidence.

All arms include setup, work and complete final cleanup. Arena objects reach zero, including a second cycle when active-cycle newborns float; Store returns to its measured two-resource empty-root baseline and zero retired resources. Reserved arena capacity remains warm. The geometry columns are different internal measurements, not total malloc/RSS.

Earlier development had an incorrect benchmark expectation that an empty Module used one kernel resource; measuring the actual empty baseline gave two. The failed smoke was retained in the ignored development output. Initial benchmark authoring also needed the native Option slot rather than assuming Option implements Retained. Neither changed production runtime behavior. The final binary and every archived run assert the corrected baseline and exact output.

This qualifies only the explicitly unsafe-author, native mechanism. It does not qualify stable64, KEEP, traps, query behavior, safe generated link publication, exact old weak-handle death or a generational/pacing policy. The 500 GiB tests cover descriptor arithmetic, not allocated stable storage. See the experiment README and INTERFACE for the boundary.

The [independent read-only review](independent-review.json) verifies all 73 archive members, all 301 source pins, 18 passing tests and every final timing/checksum/cleanup row. The follow-up source change only strengthens the unsafe TYPE_ID documentation; it adds no runtime instruction or metadata field. The exact measured source remains commit `24242a46`.
