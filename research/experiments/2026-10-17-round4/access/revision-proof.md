# Bound field cache: revision proof boundary

Source audit baseline: `c2ae4fa`. This describes the candidate's required proof,
not a claim that the experiment has passed native or IC qualification.

The cache holds copied field bytes on one transient `Memory<R>` service binding.
It cannot retain a payload slice or pointer. Its module identity is fixed, and
each hit first admits that identity through the current reader: Store identity,
serial, active state and owner remain dynamic checks. The compiled field slot,
field range, current descriptor revision and transient Store instance determine
whether the saved bytes apply. Decoding still uses the selected field's codec.

Normal typed record construction gives the required root provenance:

- `Object::new` allocates its record through `alloc_initialized`
  (`object.rs:79–89`). Replacement reuses that record allocation or allocates a
  fresh one (`object.rs:267–308`). `ModuleRef` delegates to this engine.
- `set_meta`, `write_block` and `write_blocks` share publication, which computes
  the current revision plus one and ignores the caller's supplied revision
  (`storage.rs:2711–2847`). Kind and schema cannot change through publication.
- Fixed object writes publish a revision even for empty data
  (`storage.rs:3088–3107`). Allocation links and frees also advance revisions;
  freeing the current root clears it (`storage.rs:2491–2507`, `2578–2594`).
- Disposal/retirement advances revision; reclamation removes the resource
  identity (`storage.rs:2890–2893`, `2959–2965`, `3020–3027`). Placement is fixed
  when the resource is created. Typed upgrades create new resources.
- Pool slots finish allocation/free by publishing a revision
  (`storage/pool.rs:182–184`, `255`, `320`). Control promotion only affects newly
  allocated blocks, before a caller can observe them. Trimming a locality group
  changes free fragments and controls, never a live Object payload.

This is **not** the stronger claim that revision versions every bookkeeping byte
owned by a resource. Retention updates can rewrite a neighboring resource's
private reverse-edge links without changing that neighbor's revision
(`storage/graph.rs:240–246`, `327–337`). A caller can decode raw backing headers,
discover a private edge `BlockId`, and use raw `set_meta` to alias it as a typed
Object root. Such a fabricated representation defeats revision-only payload
caching. It is outside the existing trusted author contract: collection/kernel
infrastructure must maintain its representation and cache proofs; module privacy
does not sandbox deliberate infrastructure bypasses (`ver1/design/kernel.md:
214–216`, `703–708`, `1168–1173`). Root-address or incarnation comparisons would
not repair this case. The reviewer accepted this boundary without adding runtime
checks or changing the storage format.

Native snapshot restoration is a supported, separate issue. The existing test
host restores Store bytes while service objects may survive. Without a new Store
instance epoch, the sequence “cache B at N+1; trap restores N; write C at N+1”
could reuse B. The candidate must invalidate saved field bytes across Store
reopen/restore. The tests retain the same service and force exactly this retry;
they do not rebind it to conceal the problem. IC rollback qualification remains
the measurement owner's responsibility.

`bound_field_cache.rs` is the isolated source for `tests.patch`. It tests actual
generated getters and setters, both placements, independent field slots, cold
dynamic service binding, per-call descriptor admission, skipped warm payload
reads, raw payload publication, root replacement/free, retirement and slot
reuse, wrong owner/Store, reopen and rollback/retry.
