# Rejected direct scalar BLAKE3 user derivation, 2026-10-25

The direct scalar experiment passed native differential tests but lost its
actual IC comparison. Its APIs, tests and benchmark cases were removed from
the supported source. The generic `Blake3UserKey` implementation remains an
intentional algorithm reference and benchmark control. The direct four-user
SIMD implementation is the measured winner for the N100 fixed-domain workload.

All rows below derive standard
`BLAKE3.derive_key("rsx.user-key.v1", secret32 || canonical_id32)` for exactly
100 users inside one call. Raw synthetic preexisting secret material and IDs
are staged; every complete 32-byte output is retained and checked. X25519
agreement is outside this measurement. Three calls per row passed with identical
instruction totals, using the same staged population rather than new cohorts.

| N100 case | Whole message | Body | Heap page instructions |
| --- | ---: | ---: | ---: |
| Generic fixed-domain scalar control | 592,647 | 171,954 | 400,000 |
| Rejected direct scalar | 681,837 | 261,144 | 400,000 |
| Matched-layout generic four-user control | 573,467 | 152,774 | 400,000 |
| Direct four-user SIMD | 522,918 | 102,225 | 400,000 |

The scalar experiment costs 89,190 more instructions than its control. The
matched SIMD comparison saves 50,549 whole-message instructions, or 8.81%, with
equal page charges. The earlier cross-artifact total of 652,806 versus 522,918
also includes artifact layout changes: fixed-public generic controls dropped
from 480,000 to 400,000 page instructions. That entire reduction cannot be
attributed to the direct SIMD helper. No page or control subtraction defines the
reported ranking, and no N500 or native timing result is inferred.

[prototype.patch](prototype.patch) preserves private source commit
`55aec357ea0a6fb35483c0c1dab8194981b00b51` against `ad39176b`, including its
scalar tests and accompanying derive-only API cleanup. It is historical source,
not a patch to reapply to the current supported API. Before IC measurement,
17 hash tests and four fixture tests passed, including every input bit,
exact100 full outputs, changed second-call inputs, and scalar/group tail cohorts.

[evidence.json](evidence.json) preserves normalized measurements for all 15
rows and 45 successful sample calls, page regions, operation counts, source
hashes and artifact pins. Its local raw evidence reference is
`crypto/bench/results/blake3-direct-r3-100-20261025/results.json`, SHA-256
`67cb7d1ff12e515459ebce0c8be28f4dc76ac45ac1ecc34d11c3063304f2af2a`.
The installed Wasm SHA-256 is
`e9e12b526edd2426ea982aec7d9cceb5b8ab805d87c40063474fa9000882e4a5`;
the canonical manifest SHA-256 is
`47eb4585ee1fd320e980953f9fb80855aaec5631ea9d67c2db6979b15783105c`.
The source archive SHA-256 is
`f548f9b7025709f126f32ba494e2b92e88d6afab46102beb791ea353312cab8e`.
Build-reported root HEAD is `9e0481d2930381d9888da50e76264aa315b3ad21`;
it does not assert a clean tree. Exact Wasm and archived sources identify the
measured implementation. The final cleaned artifact requires its own qualification.

The scalar schedule and ARX expressions were adapted from pinned BLAKE3 1.8.7
under `CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception`. Licenses remain
in [the vendor directory](../../../algo/hash/vendor/blake3). Source identities
and local changes are retained in the patch and evidence. See the
[current user-key contract](../../../algo/hash/USER-KDF.md) for the supported
fixed-domain SIMD API, scalar-tail policy and caller-selected application domains.
