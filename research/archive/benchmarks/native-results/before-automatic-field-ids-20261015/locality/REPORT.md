# Interleaved map locality diagnostics

Three maps receive inserts in repeating A/B/C order. Each map has 4096 distinct even keys. Values are either 16 or 1,024 encoded bytes. The deterministic lookup trace uses the same keys in both cases. Missing keys are the intervening odd keys.

`affinity` is the public allocator path. `shared` is a diagnostic StoreWrite wrapper that creates the same groups but directs `alloc_in` to the global shared allocator. Both use the same split Map layout; this does not compare with the older inline-value implementation.

The assertions checked every hit's complete value, every miss, every key in the full scan, and zero collection bytes from another map. Each hit fetched exactly one selected payload allocation and exactly the encoded value bytes. Misses, contains checks and key scans fetched zero value payload bytes. Index byte requests and checksums were equal for 16-byte and 1,024-byte values.

## Requested bytes and address regions

Counts below are backing Memory::read requests. Metadata includes descriptor and allocation validation. Index and value counts identify collection-content reads after those checks. Distinct regions are the union of touched byte ranges during the complete workload; category regions can overlap and must not be added. `4K/op` sums distinct regions per operation then divides by operation count.

| Placement | Value bytes | Workload | Ops | Metadata B/op | Index B/op | Value B/op | Distinct 4K | Distinct 64K | 4K/op |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| shared | 16 | a_get_hit | 4096 | 684.00 | 2480.00 | 16.00 | 399 | 26 | 7.32 |
| shared | 16 | a_get_miss | 4096 | 561.00 | 2480.00 | 0.00 | 268 | 26 | 6.33 |
| shared | 16 | a_contains | 4096 | 561.00 | 2480.00 | 0.00 | 268 | 26 | 6.33 |
| shared | 16 | mixed_get_hit | 4096 | 684.00 | 2480.00 | 16.00 | 400 | 26 | 7.24 |
| shared | 16 | a_keys | 4097 | 7.76 | 43.26 | 0.00 | 261 | 26 | 0.19 |
| shared | 1024 | a_get_hit | 4096 | 678.00 | 2480.00 | 1024.00 | 1424 | 355 | 10.08 |
| shared | 1024 | a_get_miss | 4096 | 561.00 | 2480.00 | 0.00 | 214 | 33 | 7.16 |
| shared | 1024 | a_contains | 4096 | 561.00 | 2480.00 | 0.00 | 214 | 33 | 7.16 |
| shared | 1024 | mixed_get_hit | 4096 | 678.00 | 2480.00 | 1024.00 | 3106 | 785 | 10.11 |
| shared | 1024 | a_keys | 4097 | 7.76 | 43.26 | 0.00 | 208 | 33 | 0.19 |
| affinity | 16 | a_get_hit | 4096 | 684.00 | 2480.00 | 16.00 | 140 | 22 | 7.43 |
| affinity | 16 | a_get_miss | 4096 | 561.00 | 2480.00 | 0.00 | 74 | 18 | 6.25 |
| affinity | 16 | a_contains | 4096 | 561.00 | 2480.00 | 0.00 | 74 | 18 | 6.25 |
| affinity | 16 | mixed_get_hit | 4096 | 684.00 | 2480.00 | 16.00 | 401 | 28 | 7.43 |
| affinity | 16 | a_keys | 4097 | 7.76 | 43.26 | 0.00 | 74 | 18 | 0.19 |
| affinity | 1024 | a_get_hit | 4096 | 678.00 | 2480.00 | 1024.00 | 1292 | 353 | 9.92 |
| affinity | 1024 | a_get_miss | 4096 | 561.00 | 2480.00 | 0.00 | 82 | 24 | 7.04 |
| affinity | 1024 | a_contains | 4096 | 561.00 | 2480.00 | 0.00 | 82 | 24 | 7.04 |
| affinity | 1024 | mixed_get_hit | 4096 | 678.00 | 2480.00 | 1024.00 | 3107 | 789 | 9.91 |
| affinity | 1024 | a_keys | 4097 | 7.76 | 43.26 | 0.00 | 82 | 24 | 0.19 |

## Allocation after setup

Group-reserved bytes include space kept for future allocations in the same group. Values below are committed allocator statistics after all setup inserts; they are not additional read traffic. Reservation includes live grouped allocations as well as unused fragments; do not add it to allocated bytes.

| Placement | Value bytes | Backing bytes | Allocated bytes | Group-reserved bytes | Groups |
|---|---:|---:|---:|---:|---:|
| shared | 16 | 2138112 | 1633792 | 0 | 6 |
| shared | 1024 | 51998720 | 50985472 | 0 | 6 |
| affinity | 16 | 2138112 | 1633792 | 1769472 | 6 |
| affinity | 1024 | 51998720 | 50985472 | 51265536 | 6 |

## Scope and reproduction

These measurements do **not** count IC faults, disk reads, CPU cache misses, instructions, or cycles. Both retained and stable backends use this logical allocation layout, but their physical access costs must be measured on the IC separately. Tracing intentionally adds native bookkeeping, so no wall-time speedup is claimed. Each lookup uses a fresh read view; the full key scan uses one view and its cursor. Region overlap can be beneficial for mixed-map access and does not by itself prove a slowdown.

Setup transactions and reopening are excluded. Group reservation is reported separately in `allocation.csv`. A growing group may retain empty fragments until explicit trimming/reclamation; reservation is a cost, not free locality.

Run `./benchmarks/run-locality.sh` from `ver1/`. CSV files, environment, source fingerprints before/after build and measurement, and the copied executable hash accompany this report. The historical native benchmark results remain snapshots of their recorded sources.
