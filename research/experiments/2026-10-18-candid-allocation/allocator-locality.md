# Rejected general allocator locality policies

Baseline is `b8e099dc`. Terminal-first candidate `b9d8d06b` changes only allocation
selection in `cdk-rsx-platform/src/transient.rs`; block layout, lifetime, alignment,
reallocation and coalescing stay unchanged. It prefers the fitting terminal free
extent and falls back to ordinary bitmap-selected free bins. No message reset or
new allocator metadata is involved.

The hypothesis was that Candid's temporary bursts would remain near one frontier
rather than use holes spread among live ordinary Rust map nodes. The native
locality/reuse test checks a short burst around 32 widely separated free holes,
then exhausts the frontier, reuses every hole and verifies live data and complete
recovery. Twelve native platform tests pass, including alignment, failed realloc,
all neighbor coalescing orders and randomized fragmentation. A separate mixed
lifetime test also passes memory correctness, but exposes a capacity regression.

## Matched native pressure model

This is a synthetic allocation trace, not a Candid replay. Two hundred population
batches each hold an 8-KiB argument while allocating 150 live 192-byte nodes. Then
10,000 calls allocate varying temporary sizes from 8 to 2,048 bytes, add one live
node every 16 calls, and retain an allocation for 256 calls every 128 calls. All
policies receive the identical trace. Afterward 30,625 nodes and two escaped
allocations remain. Every payload and complete eventual recovery are checked.

| Policy | Frontier after population | Frontier after 10k calls | Total free after 10k | Largest free extent after 10k |
|---|---:|---:|---:|---:|
| Original interior-first | 6,249,216 | 6,390,448 | 8,309,352 | 8,289,616 |
| Terminal-first | 8,083,200 | 14,249,744 | 8,309,392 | 430,320 |
| Prefer reusable bin head within 64 KiB of frontier | 7,161,600 | 10,883,640 | 8,309,368 | 3,796,424 |
| Same near-head rule; terminal preference only for requests ≤1 KiB | 6,249,216 | 8,128,544 | 8,309,360 | 6,551,520 |

The last two are host-only rejected experiments. Their locality decision uses
cached bin-head offsets, without reading distant block metadata. They reduce but
do not eliminate the drift caused by long-lived allocations pinning temporary
holes. Their source is not retained as another allocator implementation.

## Actual current wasm64 application screen

The independent benchmark lane ran the same populated 100k app workloads and
oracles before and after `b9d8d06b`. These are complete endpoint instruction means
in millions, including normal transport and cleanup:

| Control | Transfer before → after | Checkout before → after | Preview before → after |
|---|---:|---:|---:|
| RSX ordinary heap | 8.679 → 1.849 | 8.878 → 2.708 | 7.175 → 2.502 |
| RSX retained | 1.822 → 2.197 | 2.408 → 2.860 | 1.678 → 2.310 |
| RSX stable | 2.190 → 2.178 | 3.149 → 3.136 | 0.833 → 1.013 |

The allocator policy clearly affects the expensive heap workload, but this
candidate regresses retained operations and can destroy contiguous headroom in
longer mixed-lifetime use. It is **rejected for adoption**. The two bounded-window
variants do not justify another IC screen given their remaining pressure-model
regression. Fixed IC main-memory capacity alone would hide these allocator-slack
changes; the synthetic model makes that limitation explicit.

The independent codec-domain candidate is a separate experiment using the
original allocator within bounded domains. It requires its own capacity,
escaped-allocation, lifetime and full-call measurements; these results do not
qualify it.
