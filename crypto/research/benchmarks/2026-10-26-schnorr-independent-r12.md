# Independent BIP340 verification — R12, 2026-10-26

The selected scalar verifier avoids its fresh-key normalization inversion using
a private shared-denominator table. Larger cohorts run separate exact equations
through Wasm SIMD128, scheduling additions across sixteen records to fill lanes.
Every signature keeps its own verdict, complete input/hint validation and full
nonce-coordinate comparison. No weighted aggregate or prior-call signer cache
replaces independent verification. SDK, signatures and Wire interface are unchanged.

## Actual IC instructions

FULL includes incoming Wire requests, preparation, verification, replies and page
fees. Body and page views overlap with whole instructions; never add them.
Inputs are distinct signers and 32-byte messages with checked public/nonce Y hints.

| Operation | Records/call | Before whole | Selected whole | Reduction | Selected body | Page fees |
|---|---:|---:|---:|---:|---:|---:|
| Separate updates, 100 distinct signatures: mean/call | 1 | 2,147,804.29 | 2,022,248.14 | 5.85% | 1,652,761.14 | 480,000 |
| Single-signature fixture | 1 | 2,161,754 | 2,039,363 | 5.66% | 1,669,876 | 480,000 |
| Independent equations, one call | 100 | 165,961,312 | 111,775,874 | 32.65% | 107,558,909 | 1,280,000 |
| Independent equations, one call | 500 | 826,291,434 | 547,276,863 | 33.77% | 529,327,506 | 1,760,000 |

The first row is **100 actual separate calls**, each checking a different
signature, after an unmeasured traced noop update. No crypto preparation happens
in that primer. Selected whole costs range from 1,967,396 to 2,059,104. The fixture
N1 and N100 rows each have three identical selected samples. N500 is one actual
capacity call on each artifact with identical 500-record requests, not an
extrapolation from N100. Their first 100 records match the N100 population.

## Selected implementation

The scalar table follows the isomorphic-curve/global-Z approach used by
[libsecp256k1](https://github.com/bitcoin-core/secp256k1/blob/v0.6.0/src/ecmult_impl.h).
Private coordinate types keep shared-denominator points out of ordinary affine
APIs. The final X **and** Y comparisons incorporate the denominator without an
affine conversion. The selected N1 path keeps the small G8 generator prefix.
The final N1 profile contains zero coordinate-field inversion entries.

`wasm-msm-simd` exposes caller-owned four-record and sixteen-record independent
workspaces in the [batch crate](../../algo/batch/README.md). Fresh Q tables share
one normalization inverse per group; accumulators and verdicts remain independent.
The dense scheduler fills four lanes from different records and term classes,
flushing before reusing an accumulator and before the next bit's doubling.
The N100 profile has **seven** dense-kernel entries and seven normalization
inversions, versus 100 inversions in the previous scalar loop.

The benchmark selects scalar below four records, quad for 4–15, and dense chunks
from sixteen when all records supply both hints. Separate non-inlined helper
frames keep larger workspaces out of N1. Malformed rows retain their errors,
later rows still run, and final scalar tails remain exact. Both SIMD routes are
used; the superseded scalar implementation was removed from runtime code.

Explicit Wasm64 workspace is 10,592 bytes for quad and 44,184 for dense; scalar
reports zero explicit bulk workspace. These exclude compiler frames, input/output
and descriptor buffers. Native debug sizes differ. Admitted non-control
independent requests report N checks, zero aggregate attempts and zero aggregate
terms/buckets; measurement controls perform no checks.

## Page costs and rejected candidates

At N100, the previous scalar loop touches two read-only and five writable
64 KiB regions: 960,000 page instructions. Quad reads two additional immutable
generator regions, reaching 1,120,000. Dense also reads/writes one more stack
region, reaching 1,280,000. These fees are included in the improvements above.
They are measured runtime regions, not 4 KiB native memory pages.

The first quad candidate cost 135,631,247 whole instructions at N100, an 18.27%
reduction. Dense improves that candidate by another 17.59%. At N4–8 its small-route
cost is less than 0.08% above the intermediate quad artifact but remains 11–17%
below the released scalar baseline. Four forced-inline annotations regressed the
N1 fixture from 2,039,358 to 2,152,024; those annotations were removed. Receipts and
source snapshots remain in the [experiment](../experiments/2026-10-26-schnorr-independent-r12/README.md).

## Other contracts and qualification

Aggregate W7 N100 remains a separate acceptance contract: valid calls cost
57,139,986 whole instructions. Its invalid/mixed calls improve to
164,451,436 / 164,443,907 because fallback now performs the faster independent
checks on all 100 records. W8 N500 remains 218,016,599. No aggregate soundness
claim follows from this independent-equation optimization.

ECDSA inverse-hint scalar/SIMD, strict Ed25519, BLAKE3 and X25519 controls reproduce
their previous whole instruction counts. HPKE sender/receiver setup gains one
read-only region from static layout: +80,000 instructions per 100 operations,
approximately 0.06%. Selected first-call costs are 137,621,279 / 133,277,709.
Their arithmetic and wiping paths are unchanged. No SDK/RRT runtime was changed
or newly qualified by this algorithm-only round.

The selected native workspace passes 333 tests with one existing ignored test.
All 17 final IC jobs pass, including malformed hints/scalars, invalid/mixed
equations, partial groups and a 136-call bidirectional Noble/OpenSSL matrix at
N1/3/5/100/500. The comparison campaign audits 594 complete traces and 337 timed
core calls; the selected Wasm accounts for 224 of those timed calls. All 21
owned servers closed. The [final audit](../experiments/2026-10-26-schnorr-independent-r12/qualification/qualification.json)
separates reused baseline controls, exact request populations and interop costs.
Source and emitted-code reviews cover exact equations, exceptional cases,
scratch ownership, full-coordinate checking, unchanged secret arithmetic and
X25519 wiping. This scoped review is not a general cryptographic or compiler
constant-time audit. All 354 Rust/Cargo and 460 compiled inputs match the selected
artifact at closure; subsequent changes are documentation and host evidence.

Selected Wasm: `4c5fe56cefa64a2a58582f2b20b065508e99b038648cf870a194338334b80295`.
Baseline: `b451c7c3eaf1b8520cead143bbce9a68f99b37da771ecae5dddcd6108acb7eb3`.
SDK: `33f54b62b46a6693ff6e193a752e052eaa124884`.
Compiler, features, PocketIC and compiled inputs are pinned in the
[build receipt](../experiments/2026-10-26-schnorr-independent-r12/qualification/build.json).
[JSON costs](2026-10-26-schnorr-independent-r12.json),
[complete tables](../../BENCHMARKS.md),
[bidirectional runner](../../bench/interop-README.md) and the
[preceding report](2026-10-26-crypto-r11.md) retain the other measurement scopes.
