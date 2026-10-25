# Cold fixed-object fusion in write scopes

Baseline: `a86104512464a5c1f25e7bf1491f4347144469ce`, full measurement
`2026-10-17-041451`. Isolated proposal; no production edits or builds by author.
The rejected round-4 service field cache is not part of this candidate.

## Source-backed mechanism

Immutable `Read::read_object` already admits a cold small stable object by reading
its allocator header plus the requested field prefix in one backing window.
`Write::with_object_bytes` still admitted the object with a separate header read
and then fetched the field payload. Normal update service getters use this path.
The candidate gives Write the same bounded cold-read path through existing
`with_cold_object`, preserving the existing object-admission hit shortcut.

Only `storage.rs` changes. No persisted layout, new cache field, public API,
startup work or long-lived payload copy is added. Existing `object_reads` and
`block_reads` cache only admission facts. Retained accesses, warm accesses and
fields beyond the existing 3968-byte prefix limit still read their narrow payload.
The separate `object()` admission method remains needed by `write_object_bytes`.

## Authority and lifetime

A cold access still admits the exact descriptor identity, owner, liveness, kind,
schema and logical layout. The existing fused helper checks the independent live
allocation bit, block incarnation/resource, ordinary-block flags, full layout
capacity and requested range before exposing bytes. Allocation capacity may exceed
the logical layout, as before. No full arbitrary-size object is prefetched.

The object-cache hit is unchanged: payload bytes are always reread. Existing safe
root/metadata/free/retirement mutations invalidate admission; scalar and payload
writes remain visible without invalidating layout/root facts. An immutable borrow
of the Write frame spans decoding, so mutation cannot intervene between admission
and callback. Cache RefCell borrows end before the callback; the fused path adds
block/object entries only after successful decoding. Existing nested scratch
lending behavior is reused. No cache persists beyond the command scope.

## Expected scope and controls

This may remove one stable backing call and overlapping header/field access from
cold **write-scope** projections. A later collection access or write can still pay
the same mapping/dirty charge, so no fixed 80k saving is promised. Ordinary queries
and read-only access already use the fused path and are controls, not direct
optimization targets. The ~85k scope-entry floor still includes required current
catalog admission and its first retained region access.

The isolated test overlay extends the existing object-preflight fixture rather
than adding a new framework. It must establish ordered cold/warm ranges, retained
and distant-field controls, same-scope narrow/full-record mutation visibility,
root replacement, retirement/free/reuse rejection, nested callbacks and reopen.
Independent source/lifetime review and test-source review passed. The measurement
owner passed 126 native executions, including all eight object-preflight cases.
The ordinary 1,492-case screen is complete; see [screen-analysis.md](screen-analysis.md).
Final selection remains pending.

## Frozen inputs

- `source.patch`: SHA-256
  `0ff3563300564ee3ef73f4ed7d4bc12a810cf065d044e960b77db613afbdeb9a`.
- `tests.patch`: SHA-256
  `9a6b6cca970af68d253256d798f49c6dc52cdd75570bb3f65854b2488b50db61`.
- `source-baseline.json` and `tests-baseline.json` pin exact baseline/overlay files.

The eight test cases extend `object_preflight.rs`. Pinned formatting and combined
patch applicability pass. From the pinned `ver1` environment:

```sh
cargo test -p cdk-rsx-store --test object_preflight -- --nocapture
```

The measurement owner ran this fixture and existing binding/object/storage
coverage, followed by unchanged ordinary 100/100k catalogs on both placements.
No benchmark source or timing interval is changed by this proposal.
