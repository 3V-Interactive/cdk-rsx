# Interleaved map locality measurements

Run `./benchmarks/run-locality.sh` from `ver1/`. The runner keeps Cargo caches, binaries and outputs inside V1. The default matrix creates three maps with 4,096 entries each, by repeating one insert into A, then B, then C. It compares 16-byte and 1,024-byte values, with identical even keys and a fixed random trace.

The workloads are A-only successful lookups, A-only absent-key lookups, A-only contains checks, mixed A/B/C successful lookups, and a complete key-only scan of A. Every returned value and key is checked. Missing keys are odd numbers interleaved between stored even keys. Lookup read views are fresh for each call; key scans use a single cursor and read view.

The production `alloc_in` path is compared with a diagnostic wrapper that creates the same allocation groups but redirects `alloc_in` to ordinary shared allocation. This isolates placement while retaining the same Map algorithm and split index/value representation. It is not a timing comparison with the former inline-value layout.

The instrumented backing memory captures the exact successful requested byte ranges. A `StoreRead` wrapper classifies collection reads using the groups recorded during setup: index, value payload, or kernel metadata. Descriptor/block validation reads remain metadata. The wrapper verifies that each `read_block` finishes with a backing read of the exact requested length into the caller’s exact output buffer; it fails if this instrumentation assumption changes. No private header offset is duplicated in the benchmark.

Outputs include requested calls and bytes, distinct aligned 4 KiB and 64 KiB address regions for each category and their union, and summed per-operation region counts. Intersecting regions can belong to multiple categories: category totals are not additive. Read requests that stay in cursor or kernel caches generate no backing event. This is deliberately **not** a count of IC page faults, disk reads, native cache misses, or charged instructions. Retained and stable memory require separate IC cost measurements.

Assertions require zero B/C collection content for A-only reads, zero payload reads for misses/contains/key scans, and exactly one selected value allocation per successful lookup. Rendering also checks that index requests do not grow with the value length. Setup/growth and statistics collection are excluded from the measured reads; final allocator capacity and group reservation are reported separately. Group reservation includes live allocations plus unused fragments, so it must not be added to allocated bytes.

The runner records source hashes before/after building and measuring, a copy/hash of the actual executable, toolchain/environment details, and raw CSV. Concurrent source edits invalidate a publication run. The existing native results remain historical measurements of their recorded source snapshot.
