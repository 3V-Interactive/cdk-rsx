# Existing decoder helpers: annotation-only candidate

[`outline-decoder-core.patch`](outline-decoder-core.patch) changes exactly two
attributes in Candid `src/de.rs`: `unroll_type` and `add_cost` change from
`#[inline]` to `#[inline(never)]`. Their signatures, bodies and call sites remain
identical. Apply it after [`outline-map-state.patch`](outline-map-state.patch),
to a writable experiment copy of `candid 0.10.38`. It does not require the
sequence/enum candidate.

The map-applied source used as this patch's base has SHA-256
`658b3530bf0bd36853518dcdd9e676f2cd87432f2011f812612dd52451e9ad62`.
The result has SHA-256
`3ccf93784bedf5a466ba7731973daa3c74f789c1a1a9629beb28518db86265e1`.

```sh
# Run from the writable Candid copy; candidate_dir names this directory.
patch -p1 < "$candidate_dir/outline-decoder-core.patch"
```

## Motivation and expected tradeoff

The map-only result in
[`artifacts-map/distinct-128/size.json`](../artifacts-map/distinct-128/size.json)
is 8,732,806 total bytes and 7,770,335 replica code bytes, compared with baseline
10,413,682 and 9,328,357. Large repeated bodies remain: the largest recorded
survivors are `Envelope::visit_map` bodies of 16,254 bytes each.

`unroll_type` at `src/de.rs:540` and `add_cost` at line 562 are already
non-generic helpers. However, both explicitly request inlining and are called
throughout generic primitive, option and composite decoding. Marking them
`inline(never)` tests whether keeping this shared work out of the specialized
visitors materially reduces their size. It is a smaller intervention than
changing derives or introducing a different decoding interface.

The cost is extra calls and potentially lost constant propagation, register
reuse or elimination of unused quota paths. `add_cost` is particularly frequent,
including paths where quotas are disabled, so instruction cost may increase even
if the code shrinks. Size, successful/failed decoding results, consumed quotas
and matched PocketIC instruction measurements decide the result; no speedup is
claimed in advance.

## Semantics retained

Because only optimization attributes change, all existing statements and their
source order are retained. In particular:

- `unroll_type` resolves the expected type before the wire type; only variable or
  knot types incur its corresponding charge and depth-checked trace.
- `add_cost` applies the 50-fold saturating penalty to decoding quota only for
  untyped/skipped values. Skipping quota retains its original unmultiplied cost.
- Decoding quota is checked/decremented before skipping quota, including when
  the latter check fails; failure messages and error classes are unchanged.
- No quota check, type check, reference clone, type assignment or error boundary
  is removed or reordered. No recursion guard, visitor lifetime, `Compound`
  cleanup, optional recovery logic or fast-path flag changes.
- No helper is made generic, no state is added, and encoding code is unchanged.

Preparation first applied the patch to an ignored scratch copy and compared it
byte-for-byte with the expected result. It applies cleanly and passes
`rustfmt --check` using the workspace's pinned tools. The subsequent measured
candidate applies the same patch to the experiment's vendored source; its source
hash and results are recorded separately from the map-only run.

## Other boundaries observed, not changed

There is no clearly superior two-attribute alternative established by this
inspection. The existing sequence/enum preparation patch remains a separate
candidate. `read_len`, `borrow_bytes` and the LEB128 readers also request inlining
and feed generic methods, but they are hotter small-value paths and need their
own measured justification.

`recoverable_visit_some` at `src/de.rs:801` includes generic optional-visitor
work around a full deserializer snapshot and restore. The snapshot/restore
portion is type-independent and may be worth attribution if it remains large,
but extracting it would be a broader semantic change than these annotations:
it must preserve failed-subtype-only recovery, current quotas, recursion state
and cleanup. The current candidate does not touch it. The shared encode/decode
type-construction costs documented in [`attribution.md`](attribution.md) also
remain a separate source of code size.
