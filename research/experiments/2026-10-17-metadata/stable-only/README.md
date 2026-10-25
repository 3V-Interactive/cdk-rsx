# Stable-only checked bounded-read fusion

This is an isolated refinement of the measured cross-backing candidate in the
parent directory, against frozen `acbb2d7`. It is pending combined qualification
and measurement; the earlier candidate's measurements do not qualify this binary.
No new format, allocator geometry, threshold or application option is introduced.

`Read::with_bounded_block_bytes` and `Write::with_bounded_block_bytes` first select
by the allocation address's existing storage tag. Retained addresses take the
previous checked block admission, min/max validation and exact-payload borrowing
path. Stable addresses take the reviewed fused path. Both retain ordinary owner,
incarnation, live-bit, descriptor and payload-kind checks. The retained guard is
a routing choice, not authority: normal admission still rejects wrong placement.

The motivation is specific to the IC stable first-read behavior. Retained memory
already borrows directly and has no equivalent stable read promotion to avoid.
The original candidate copied a bounded header and payload together for stable
memory, but also routed retained memory through that larger callback/admission
path. This refinement leaves retained reads on their previous flow. Shared header
decoding remains factored, so instruction identity is not promised without tests.

## Evidence and unresolved tradeoff

The [original exploratory screen](../../../archive/benchmarks/results/2026-10-17-fused-read/comparison/instructions.csv)
covered 22 cohorts with one trial each: 237 of 846 rows improved and 609 regressed.
Most regressions were small; full paged RTree traversal was the material outlier.
The separately [repeated 100k Map point measurements](../../../archive/artifacts/2026-10-17-performance-candidates/fused-read/points-comparison.json)
found these method-body medians:

| Stable Map operation | Original control | Cross-backing fusion | Change |
|---|---:|---:|---:|
| Insert one new key | 717,382 | 638,162 | -11.04% |
| Find an existing key | 288,970.5 | 210,825.5 | -27.04% |
| Find a missing key | 291,168 | 213,023 | -26.84% |

Retained Map medians regressed 0.09–0.46%. Stable RTree window searches improved
37.24% at 100k (1,260,104 to 790,881), while its complete search through pages of
256 results regressed 5.99% (450,668,918 to 477,648,751). That full traversal also
regressed 4.89% in retained memory. The 10k stable traversal regressed 5.17%.

RTree has an exact 400-byte node contract: minimum and maximum are both 400.
Therefore excess maximum-length read-ahead cannot explain this regression. Both
old and fused paths request 464 bytes in total, including the 64-byte allocation
header; fusion changes scratch from 400 to 464 bytes and changes callback,
admission and generated-code shape. The retained regression occurs without
payload copying. These are source observations and hypotheses, not measured
instruction attribution. The stable-only variant deliberately keeps the stable
point-search gains available and does not claim to solve the stable full-scan
tradeoff. The final combined suite must report it explicitly.

## Patches and tests

Apply `fused-stable-only.patch` and `fused-stable-only-tests.patch` to `acbb2d7`.
`delta-from-measured-fusion.patch` records the production-source difference from
the already measured candidate. The test patch adds the same authority and nested
borrow test with placement-specific cold windows: stable preflights include the
header, retained windows remain exact payloads. The baseline `storage_access.rs`
test is unchanged because its copying backend uses retained logical addresses;
its invalid-layout-before-scratch assertion still holds on that path.

Source review and final measurements are tracked by the parent optimization
round. Only the stable preflight changes the bounded scratch-allocation contract:
it can privately copy at most 4,032 bytes before rejecting an invalid header or
length, and never exposes neighboring bytes to the callback.
