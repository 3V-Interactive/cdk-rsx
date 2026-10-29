# Independent final-storage runtime review

Status: the exact storage cohort passes independent audit. All 180 upload
traces, payload digests, retained full-byte verification proofs, lifecycle
receipts, source archives and summaries were checked. No blocking finding
remains. The reviewer ran no Cargo, builder or server and edited only review
notes. No Heavy16/RRT result is qualified here.

Accepted result:
`/dev/shm/tripwire-path-20261029/results/storage1/result.json`, SHA256
`bf01ff5a86f8f9de8920c56dac5c2440176e60bbab9303a2cfda5e7db30c4991`.
This is **20 first-insert observations plus 160 replacement uploads**, with two
excluded startup uploads. All first inserts remain separate from the eight-call
replacement means. First-insert means ID 7 was absent, not that the provider,
allocator or codec was globally cold.

## Exact source and artifact cohort

Both images use SDK
`fe0bd48d72c939c81a5babd545b6d72027561d87`. All 378 captured SDK source records
independently match that Git commit. Each manifest verifies 397 original source
records and 18 outputs; all 36 output files and both embedded archives pass
length/SHA256 checks. The two source sets and archive bytes are identical.
Archive SHA256:
`c8d20badf2e00bd79eead48c1bbbbcca5c749b85fecb42179489f6edc972a45b`.
The factory receipt commit is
`c09ceced2ad9475122d36ce0e414b52992c235d1`, separate from the SDK pin.
Compiler target, toolchain, flags, profile and preparation tool match between
images: canonical wasm64, nightly-2026-10-15, opt 3, thin LTO and one codegen unit.

| Image | Prepared bytes and SHA256 | Raw bytes and SHA256 |
| --- | --- | --- |
| Wire | 404464; `426bbb6666ccd8cd1f7e3ca3dae26ebc670740f91be8cb97284403fa91fa1efe` | 396454; `4234a8f963c0f32b2b55c06990cdf79f7238873a865738a7309b583fb3480759` |
| Tripwire | 402115; `e55a47b3bafa8c7d7405f1ee855e27d48915fa259e06f03c536ce639181e6289` | 397063; `34960a0f89749aecba29e489a0d98361952dc0a1bde84583365984220b513556` |

The image manifests hash to
`7cd45280d3f4154f4d798c3f953d86b5c78c3a75e27b22768076b3f75711d350`
and `c45ee397fcbb4da84f90b4fc4968bafdfe66c9cc04ebb153b7bbdd43b082b560`.
These are matched upload images, not an empty-control codec-size comparison.

The archived host runner precedes a pre-run correction. Its SHA256 is
`e35d73e6483aad13c39645669e31b9d6711f1b9fa255e53295eb6060e79bdc06`;
the actual runner is
`618798c5709d1cd8ba3937efdebf70970c5644d91b187dbc3da05e123e75a72e`.
The entire archived/live diff is record-prototype normalization at both decode
boundaries and expansion of the host import receipts. It preserves values,
extra fields and byte contents, and changes no producer or guest work. The
actual `sources.json` checks all 17 host files, including the normalizer,
indirect Wire runtime modules and package locks. All pins match. No guest source,
artifact or old receipt was rewritten to conceal this host correction.
`sources.json` SHA256 is
`f25d07c8fc5bfc28405334e9b3e3124586a0a2ca4645427fef56e77b14a14024`;
native layout SHA256 is
`69d67ae4ad955dda2e0244e7fb1b17ceabe59c95c78f8f7c9b8c486e4d66484e`.

## Trace and stored-byte audit

Every raw trace and receipt was checked, not a sample: exact raw/gzip lengths and
hashes, expected installed uncompressed module hash and update method, complete
instruction/memory details, one committed physical attempt and slice per upload,
slice/round/row/summary agreement, cycle debit, no dropped or truncated records,
and no captured observer queries, inspections or discarded attempts. The 180
ingress identities are distinct and use one server generation. All range bounds,
ordering and dirty containment hold for heap and stable coverage. `rows.ndjson`
equals the result's row array. All 90 schedule records, 20 first-insert records
and 20 replacement summaries with exact mean/min/max fractions were recomputed.

The session binary and catalog receipts verify PocketIC 16.1.0 SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The 180 updates total **733947090 complete instructions**, including
**351120000 heap-page instructions**. Raw trace JSON totals 95809978 bytes;
gzip captures total 10898052 bytes. There are 2227 accessed and 2162 dirty heap
regions, and 504 accessed/504 dirty stable coverage regions. Every heap fee
equals `80000 * (heap accessed + heap dirty regions)` and is included in total
instructions. Stable coverage is not multiplied by that heap formula. Whole
instructions include stable API, copy, allocation, cache, flush and retirement
work; the heap component is not a complete stable-storage fee breakdown.

All 180 request digests and all 180 expected reply digests were reproduced using
the declared patterns, native Tripwire descriptors and artifact Wire codecs.
The two startup request/reply pairs also match. Recomputing every readback
receipt verifies 828 contiguous query chunks covering **48514176 stored bytes**.
Each chunk is at most 65536 bytes, with the exact expected offset, size and
SHA256; the hash of concatenated chunk bytes matches each complete pattern. The runner
also checks `found`, total stored length and every returned byte before retaining
these compact receipts. Query calls finish outside captured upload intervals.
The proof covers the specified patterned inputs, not all possible application
payloads; raw readback replies are represented by their retained hashes.

All 42 retained management-status byte captures passed hash checks and were
independently decoded with the official Candid library. Installed module hashes,
accounting values and the 40 row-linked first/final memory observations match.
Those observations are capacity/accounting snapshots after calls, not peak live
allocation, host RSS or a proof of allocation attribution.

## Ownership, lifecycle and scope

The two private owners retain real values in a Nyxus Map and Hylix Map. Nyxus
Tripwire adopts the exact allocator-selected final Vec through `from_std`; Wire
copies its decoded Global body into retained allocation. Both Hylix paths use
the same `Blob::from_reader`, 4096-byte workspace and existing cache/flush path.
The source-boundary review confirms that IC argument copies target heap; Hylix
therefore uses heap scratch before stable writes. Uploads perform no checksum
or full verification scan. Displaced Hylix Blobs are retired explicitly and
Nyxus Vec ownership releases displaced buffers. No Minima upload is measured.

The retained lifecycle records contain exactly three checks for each codec and
engine: same-artifact KEEP, intentional trap after the Store frame completes,
and business rejection preserving the old owner. All 12 checks reproduce the
last committed payload's complete readback hash and its 192 chunk receipts,
covering another 12582912 bytes. Intentional replacement request hashes also
match. The reviewed runner performs the actual KEEP and verifies the deliberate
trap error before accepting those records. These checks are outside the 180
upload traces; there is no separate raw lifecycle execution-trace stream.
They qualify same-candidate retention/rollback, not historical migration,
cross-codec upgrade or a new workflow/application protocol.

The SDK's additional 14-line `BytesView::slice` implementation was also reviewed:
checked subtraction rejects reversed ranges, child end stays inside the parent,
checked offset addition preserves the original source extent, lifetime and
declared maximum. Selecting a child copies/allocates nothing. Tests cover nested,
empty, invalid and owned child ranges. This fixture does not call that method;
its presence does not qualify the separate Heavy16/RRT port.

Native fixture logs independently show one pass for each codec feature. The
initial E0689 ambiguous-integer compile failure and its corrected fixture are
preserved separately. The SDK constructor/initialization proofs are documented
in `code-review.md`; native correctness and IC performance remain distinct.

## First inserts and replacement costs

Complete instructions; replacement means use all eight recorded calls:

| Engine | Body bytes | First Wire | First Tripwire | Replacement Wire | Replacement Tripwire |
| --- | ---: | ---: | ---: | ---: | ---: |
| Nyxus | 32 | 729189 | 728685 | 729502.75 | 728998.75 |
| Nyxus | 4096 | 824446 | 813349 | 744526.75 | 733429.75 |
| Nyxus | 32768 | 1454313 | 1227417 | 1314796.75 | 1087900.75 |
| Nyxus | 262144 | 3459049 | 2133401 | 3339623.25 | 1993884.75 |
| Nyxus | 1048576 | 10445018 | 5626265 | 10325669.5 | 5486869.25 |
| Hylix | 32 | 857065 | 857667 | 824780.25 | 825380.25 |
| Hylix | 4096 | 891074 | 880595 | 871677.25 | 861166.75 |
| Hylix | 32768 | 1900643 | 1276896 | 1921301.625 | 1347554.625 |
| Hylix | 262144 | 6341958 | 4884939 | 6436656.75 | 4369637.75 |
| Hylix | 1048576 | 21249883 | 15267076 | 22536079.875 | 15032832.875 |

At 1 MiB, Tripwire replacement means are **46.86% lower for Nyxus** and **33.29%
lower for Hylix**. Heap fee means fall from 6120000 to 3380000 for Nyxus and
8720000 to 3200000 for Hylix. These heap reductions are part of the complete
costs, not added savings. Hylix at 32 bytes regresses by 600 instructions
(0.07275%); the small Nyxus improvement is only 504 instructions (0.06909%).
All min/max values remain retained; allocator/cache history causes visible
variation, so a favorable individual replacement must not replace the means.

This evidence supports final-allocation Nyxus ingestion and bounded-scratch
Hylix ingestion for the exact SDK, owners and upload cohort. It is neither a
universal codec score nor concurrent throughput, peak-memory, Minima, financial
workflow or Heavy16 qualification. The older compute runs retain their own
separate SDK pins and audits.
