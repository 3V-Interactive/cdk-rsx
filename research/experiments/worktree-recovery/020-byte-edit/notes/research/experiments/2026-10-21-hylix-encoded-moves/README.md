# Hylix encoded insertion and byte moves

Candidate based on `a093354ca8ef32d26437b8cd1b004410ad8fbfcb` in the isolated
`encoded-moves` checkout. Native qualification only; canonical Wasm, full
Heavy16, populated-map and actual IC lifecycle results are pending central
qualification against the renamed Hylix baseline.

Map/Set insertion now retains one initialized encoded workspace per visited node.
Insertion opens a key/value slot by shifting the later child and value planes
before the key plane. Splits copy exact existing encodings into left/right and
parent planes. The node layout, capacity, ordering and allocation identities
are unchanged. Only probed keys and a returned displaced value decode; only a
new key/value encodes. Newly encoded spans are zero-initialized, including codec
padding. Existing-key replacement keeps its single-value write. Removal,
retirement and bulk conversion still use their necessary decoded working nodes;
the replaced insertion implementation is removed.

The new object-safe provider method is:

```rust,ignore
fn copy_bytes(&mut self, source: Block, source_at: u64,
              target: Block, target_at: u64, len: u64) -> Result<()>;
```

Its default checks both complete logical ranges and generations through the
provider before any write. It preserves observing read/write wrappers. Arena
checks headers once, then uses the checked physical WorkingSet path. A contained
same-segment move uses overlap-safe `copy_within` and dirties only destination
bytes. Other moves reuse at most 4,080 initialized stack bytes, copy backward
when required, release source reads before destination lookup and bound each
destination write to a segment. A write error, including a partial first write,
traps; a later read error also traps. Before mutation, invalid ranges/generations
return errors. No byte move retains, retires or decodes an owner. Queue growth
and Vec insert/remove use this operation; Vec insertion uses the existing bounded
record encoder for its new row. No module-state boundaries or Nyxus code change.

Native evidence is outside the checkout under
`/srv/shared/code/icrustmem/rrt/tmp/hylix-round1-20261021/encoded-moves/`.
Both complete SDK and RRts locked offline metadata resolutions passed without
`--no-deps`. All builds source `ver1/tools/env.sh`, use the pinned compiler,
checksum/content freshness, the exclusive native-b lease and MAIN's native target.

- SDK Hylix/Collections/Store suite with `working-set-profile`: 194 passing
  tests, including 27 doctests; no failures or ignored tests. Build: 10.96 s.
- RRts Common/Reactor/Rechain/Takt suite: 139 passing tests, including five
  doctests; no failures or ignored tests. Build: 26.14 s.
- New behavioral checks cover overlap and cross-allocation transfers across
  one-slot 512-byte segments, stale identities, whole-range preflight, query
  immutability, null zero-size copies and failure after the first write.
- New map checks cover deterministic codec padding and 1,024 scrambled inserts
  through multiple tree levels. Each insertion decodes zero existing values,
  encodes exactly its one new value and performs zero retain/retire events.
  Replacement decodes/encodes one value; retirement releases every owner once.
  Existing ordering, split/rotation/merge, nested ownership, shared counts,
  migration/conversion, rollback simulation and borrow-exclusion suites pass.

These operation counts establish removed materialization, not an IC instruction
or latency improvement. Storage wrappers using the default method continue their
checked read/write observation and may be slower than the Arena specialization;
forwarding a specialization must preserve those counters. The independent IC
review covers padding, complete preflight, overlap, source-pin lifetime and
partial-mutation failure behavior. Core cache-path integration must reconcile
its static `decode_header` helper and private WorkingSet indexing changes.
