# Descriptor cache SDK cost review, 19 October 2026

Frozen descriptor candidate `5388e6d2` remains **unqualified for adoption**.
Its RRT improvement and passing safety gate do not waive the SDK heap regression.
No measurement is rerun and no tracking charge is subtracted in this review.

| Matched evidence | Control → candidate | Interpretation |
| --- | --- | --- |
| Full heavy eight, whole-entry instructions | 1,196,059,712,206 → 1,057,611,080,292 | −11.5754% |
| Full heavy eight, feed plus drain rounds | 217 → 195 | +11.2821% drain throughput |
| Full heavy eight, batches | 4,610 → 3,996 | Exact work and zero tails |
| SDK retained / stable summed instructions | −0.5480% / −0.2689% | Improvements in this screen |
| SDK heap summed instructions | +1.0584% | Performance gate fails |
| Warm-cache actual IC lifecycle | 17 checks pass | Safety evidence only |

The full RRT comparison preserves 19,200 workflows, 594,000 visits, 180,000
logical deliveries, 27,600 blocks, 360,000 frames and 202,800 attempts. Ordinary
and observer placements/latencies agree; callback counts close with no cleanup.
The ordinary −10.8970% cycle debit is a separate metric. Existing block samples
and the retained certificate-prefix boundary remain unchanged.

The [SDK packet](performance/write-descriptor-cache-sdk-app-screen-2026-10-19/receipt.json)
has 96 case/size rows and 288 three-trial intervals. Independent replay verifies
identical actions, outcomes, inspections and reported memory, plus every
whole-wrapper/no-op counter delta. Ten heap case/size pairs regress, all at
N=100,000. Each repeats exactly the same increase in all three trials, in
multiples of 80,000 instructions. Their no-op deltas are all zero. Transfer
success and rejection each add 240,000 instructions; duplicates add 80,000.
This fixture has no separate body timer.

## Metering fact and remaining hypothesis

The pinned PocketIC 16 replica revision is
`fc21803c3c3a8dd452b3b58b959751c41fecb89c`. Its
[subnet configuration](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/config/src/subnet_config.rs)
sets 5,000 instructions per OS-page touch. The
[deterministic tracker](https://github.com/dfinity/ic/blob/fc21803c3c3a8dd452b3b58b959751c41fecb89c/rs/memory_tracker/src/deterministic.rs)
accounts for all sixteen 4-KiB OS pages in a 64-KiB tracked region, charging its
first access and first write separately. One such event therefore costs 80,000
instructions. These are metered execution charges, not fixed cycle fees or a
Wasm `memory.grow` charge. The three pinned source files were fetched again and
match the earlier archived bytes.

The quantization supports a tracking explanation; it does not identify the
changed addresses. Equal logical memory capacity does not imply equal accessed
or dirty regions. An earlier no-op update does not pay a later update's charges.

Even the heap benchmark installs normal root/module records, so allocating the
cache before heap population is possible. The 18,432-byte boxed array can change
allocator placement despite business heap endpoints bypassing `root::with`.
The ordinary general allocator's base is fixed at `STATIC_LIMIT + 32 KiB`;
`__heap_base`/`__data_end` do not set that origin. Its size-class calculation maps
an 18,432-byte, alignment-eight request to a required 20,480-byte extent,
including header/alignment allowance and rounding. Capacities 32 and 16 request
9,216 and 4,608 payload bytes, requiring 10,240 and 5,120-byte extents. These are
source-derived allocation requirements, not observed address deltas.

The SDK agent owns the general capacity tradeoff screen. If necessary, a
controlled diagnostic can expose public heap-map value addresses and tracking
region IDs through an ordinary query, with the same change on both sources.
Retain the original measured artifacts. Such leaf addresses do not enumerate
intermediate B-tree traversal regions; they support rather than prove complete
tracking attribution. Do not introduce padding, workload-specific cache policy,
a custom runtime or a parser to manufacture parity.

The [independent review receipt](qualification/descriptor-cache-sdk-ic-cost-review-2026-10-19.json)
pins source facts and raw audit locations. The [warm-cache fixture](../../ver1/research/experiments/descriptor-cache-ic/README.md)
qualifies rollback, collisions, serial reuse and KEEP on the frozen source;
performance selection still requires the SDK regression to be resolved.
