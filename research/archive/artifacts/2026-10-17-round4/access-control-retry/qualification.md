# Binding-cache actual IC control

All 120 actual queries and four trap/retry/KEEP lifecycle cases passed on PocketIC 16 using four wasm64 artifacts. The baseline is `c2ae4fa`; the candidate is the reviewed bound-field cache alone. Both used identical fixture bytes and canonical compiler paths.

The cache increased strict cold scalar/handle query instructions by 1.48–1.67%, and dynamically bound single-field queries by 1.47–3.16%. Cold two-pass reads increased 2.53–5.32%; update-warmed two-pass reads improved only 0.80–0.99%. This control does not support accepting the cache as the general access path. [All 20 rows](comparison.md) preserve the separate workloads and three observations per row.

Queries carry unique nonces outside the counter interval. Each scenario starts with a fresh canister; its three queries share the same committed state. The strict handle control projects and black-boxes one handle; untimed payload checks verify correctness. Reported costs cover one `root::read`, not end-to-end latency. Memory figures are committed capacities, not temporary allocation traffic or peaks.

All four workers checked exact values, query discard, mutation-then-trap rollback, a different-value retry at the restored revision, same-contract KEEP rebinding and subsequent mutation. Retained checks cover logical state and capacities, not the complete Wasm memory image. KEEP here is reopening the same schema, not type conversion.

[Provenance](provenance.json), [execution/owned cleanup](execution.json), source archives, compiler closures and artifact manifests are preserved alongside [raw measurements](summary.json). The earlier `../access-control` attempt remains separate: compilation succeeded, then the final capture guard rejected Cargo's reordering of the renamed root package in the lockfile. The reviewed retry changed no package records, dependencies or fixture code.
