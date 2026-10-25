# Lazy descriptor-cache groups

Isolated trial from `a44f211a`, with the host-only runtime-root fix `410c0310`.
The rejected occupancy-mask candidate disproved a large constructor-copy or
empty-tag-loop explanation for the four Cell/Blob population regressions.
This trial changes physical allocation demand while preserving the exact
64-index direct-map and full-key collision policy.

The eight-byte outer cache lazily allocates an eight-pointer directory. Each
pointer lazily owns eight ordinary `Option<(key, Descriptor)>` entries. There is
no new unsafe code, pressure rule, eviction policy, persistence format or warmup.
The original dynamic identity/owner/liveness validation and cache invalidation
remain unchanged. All groups are released through ordinary safe Rust ownership
on startup reset or Store drop.

Source-derived transient allocator extents, before possible tiny-tail absorption:

| Allocation | Requested bytes | Rounded extent |
|---|---:|---:|
| Directory | 64 | 80 |
| Eight-entry group | 2,304 | 2,560 |
| Original 64-entry cache | 18,432 | 20,480 |

One used group totals 2,640 bytes; all eight total 20,560 bytes. This is not an
IC address or tracking-region measurement. The warm path adds one pointer
lookup, so full-capacity performance still requires measurement.

First gates: focused layout/partial-allocation/all-64-index/collision/lifecycle
checks, then the same four N100 Cell/Blob cohorts. No workload, prewarm or measured
interval changes. The 96-row populated application screen follows only if the
cold gate warrants it; no RRT build is scheduled here.
