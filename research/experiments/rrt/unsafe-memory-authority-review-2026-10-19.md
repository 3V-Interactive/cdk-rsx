# Independent review: backend authority without descriptor reuse

No source blocker found in the authority-only extraction. Reviewed patch SHA-256
is `1bef4f97412ad88c886f98dd8e343a3210328b584f0f3de074598de55372074d`.
All 33 changed Rust files exactly match the audited `5388e6d2` source. Neither
`storage.rs`'s descriptor-cache changes nor the new cache regression test is
included. The two documentation hunks describe authority only and retain the
current scope-local admission behavior. The [receipt](qualification/unsafe-memory-authority-review-2026-10-19/receipt.json)
records the exact base and every reviewed file hash.

This boundary is independently required by phase-four Store's existing
`control_bytes`: owned Rc byte copies remain cached between scopes, and managed
writes refresh those copies. A second mutable backend alias can bypass that
refresh even without decoded-descriptor reuse. Making `Memory` unsafe records
backend authors' lifetime-wide exclusive authority and faithful initialized-byte
obligations. It adds no lease, epoch, layout field or runtime operation. Ordinary
application root/module APIs remain safe; this prototype needs no old safe-trait
adapter.

The supplied Vec backing owns its bytes and clones independent snapshots.
HybridMemory owns both domain capabilities and preserves tagged routing/loans;
its shared getters cannot grant mutation under the new backend contract. The IC
adapters' existing unsafe constructors already require exclusive domains for the
capability's lifetime. HostedStore keeps those capabilities in the canister's
single Store between synchronous leases, while startup reconstructs transient
state. No safe public stable-write bypass was found in the SDK surface.

Current wrappers own a VecMemory or an inner Memory capability. Shared telemetry
and failure counters do not change payload bytes; I/O forwards to that owned
backing. The relocating test backend preserves logical bytes when its Vec moves,
and Store caches offsets/owned snapshots rather than backing pointers. Failed
mutations still require the existing host abort/whole-image restoration boundary.
Consuming `Store::into_memory` discards its caches before returning the backing.

Two fixture corrections are substantive: identity tests deep-copy their image
instead of cloning a mutable Rc payload, and the sparse tagged-address probe
reports a valid virtual length and stores every successful write. Header-only or
lending-only fixtures may panic on prohibited operations; successful reads still
return faithful bytes. The compile-fail example intentionally requires an unsafe
implementation. None of these changes relies on cache reuse.

This was read-only review, with no source edits, new benchmark or repeated SDK
suite. Root owns the focused standalone compile/doc/identity gate. The result is
not approval of the separately rejected fixed-cache performance candidate.
