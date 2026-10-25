# Independent review of the typed-root IC upgrade gate

**PASS for the closed nested fixture.** The [archived actual-IC receipt](../2026-10-20-minimal-upgrades/ic-evidence/result.json)
passes all 13 checks on the pinned PocketIC binary `1fc9e6f5`. The final run is
`ic-run2`, 2026-10-20 04:18:47–04:18:49 UTC. Its SHA-256 is
`474443dc736a4aa7ea7d3b3e2fbb46278764b15ce80b91c43d1916f4abfeda44`.
The [review receipt](newminimal2-upgrade-ic-review.json) records exact artifact,
runner and source hashes. This review performed no build or additional IC run.

All four manifests independently pass `verifyBuild`: 603 recorded hashes each.
All 592 source pins in each match frozen commit `e8b99fba`. The build uses matching
Wire/Wasm features, locked dependencies, content/checksum freshness,
`-Zbuild-std=std,panic_abort` and canonical `--typed-root` preparation. The feature
assertions require exactly V1, `business-two`, `revision-two` and
`incompatible-layout`; business changes produce distinct raw and prepared Wasm.
The archived manifests and receipt match their original files.

The negative cases exercise real mutations. The ordinary trap follows a
4,096-element retained append and a leaf update. The conversion trap has the
expected certified message and `root::upgrade` backtrace; source places it after
leaf and branch conversion and reattachment. Both restore the old snapshot, and
subsequent successful appends exercise its allocator and services. Skipping old
shutdown rejects after repeated successful KEEP calls. The incompatible feature
adds a root field, so it changes the compiled physical graph rather than merely
changing an artifact label. It rejects while the same-layout business control
succeeds. Both rejection cases preserve the old actor state.

Source order is correct: raw bootstrap and consumed clean marker precede fresh
static replay, then the allocation-free closed-catalog hook runs before
`Image::reopen`. The successful lifecycle publishes the target digest only after
root conversion and runtime installation. Actual rejection messages are
`unreachable`; source review establishes their guard ordering, without claiming
an instruction-level observer for the rejected startup.

V1-to-V2 conversion preserves the root Vec address **2240544** and the retained
leaf Vec address **2236448**. Before/after snapshots retain value 161, length 156
and checksum 15333124441841173413; the 2,048-byte leaf keeps checksum
3672178547022291732. These checksums were independently recomputed from the
successful input sequence. Only the expected schema/business and added fields
change. Source moves the existing Vec/Rc payloads. Two further V2 KEEP calls,
continued mutation, child ownership probes and a fresh V2 installation pass.

Repeated KEEP retains exactly two leaf Rc owners: one saved owner and one rebuilt
inventoried TLS alias. The old-code inventory drops that alias and explicitly
breaks a transient Rc self-cycle before static reset. This pairs with the final
SDK inventory/default-Global allocation check; it does not claim to reclaim
arbitrary forgotten values or strong retained cycles.

Qualification covers this bounded fixture, complete declared catalogs and full
drain. Payload observations use expected lengths/checksums and exact native
addresses rather than byte dumps. Branch V2's added scalar is assigned in source
but is not exported in the snapshot. Pending asynchronous work, whole-RRT parity,
Heavy16 performance and arbitrary Rust private-layout stability remain outside
this result. The [module](minimal2-module-review.md),
[allocator](minimal2-allocator-review.md) and
[teardown](minimal2-teardown-review.md) reviews provide the preceding source and
native evidence.
