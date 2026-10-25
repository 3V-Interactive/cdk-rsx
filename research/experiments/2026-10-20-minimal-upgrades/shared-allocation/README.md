The `std-rc-dst` example probes the actual retained `std::rc::Rc` slice and string
allocation graphs. It is expected to fail the current physical ABI gate: its
wide `NonNull<RcInner<[T]>>` and unsized private header are outside the admitted
recipe. Recognizing a slice element alone would not certify its header offsets,
length metadata, alignment or allocation/deallocation layout.

Run with the pinned compiler and a leased target:

```
cargo check --manifest-path research/experiments/2026-10-20-minimal-upgrades/shared-allocation/Cargo.toml --offline --example std-rc-dst
```

This source fixture does not weaken that gate or substitute a mirror of std's
private header.

The default executable instead certifies the actual source-owned `SharedSlice`
and `SharedString` carriers. It follows their thin pointer to the real sized
header and the exact zero-length array element type, including an element with
256-byte alignment. Their dynamic tail remains an explicit source-qualified
recipe. The Fourcans closed catalog hashes `srrt-arena/src/shared.rs` in allocator
policy v3, so changing allocation/count/drop algorithms also changes acceptance.

The candidate replaces two-allocation shared Reactor bytes/routes and Takt saved
request bytes/child arrays with these carriers. Rechain history payloads have
unique ownership, so they use retained Vec directly. Borrowed incoming origins
copy their operation bytes directly into retained storage. Request identities,
saved bytes, retry policy, child order and Wire schemas stay fixed.

Focused arena tests cover sharing and final drop, partial initialization on a
panicking element clone, over-aligned and zero-sized elements, moved nested
owners, UTF-8 and borrowed-string hashing. A negative doc rejects mutation through
a shared owner. The existing Reactor schema fixture compares six complete frame
forms byte-for-byte against public DTOs. All 156 affected native behavior and
negative documentation checks pass with 656 source inputs unchanged throughout
the final verification. Exact commands, hashes and raw logs remain outside the
worktree in `rrt/tmp/perf-round12/store-access/retained-payloads/`. The complete
matched Heavy16 and five application lifecycle checks now pass in the archived
[qualification](qualification/heavy16-audit.json). The isolated artifact uses
137.455B instructions / 52 rounds; the later access combination uses 131.499B /
51 rounds. Some savings also come from compiled static placement, so allocation
count alone is not the causal explanation. One allocation can still dirty more
payload pages when its count shares a page with immutable bytes.
