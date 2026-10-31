Accepted: the final compact-prefix, four-block XOF and batched AES sources pass
review, and the matched final scalar/optimized IC receipts pass independent
verification. [The auditor](audit_final.py) and [complete receipt](audit_final.json)
read saved artifacts only; this review compiled no Cargo target and started no
server. Earlier baseline artifacts and audit files remain unchanged.

`PreparedDeriveKey64` preserves the standard derive-key computation. It obtains
the ordinary context-derived starting CV, compresses the first 64 material bytes
at counter zero with `DERIVE_KEY_MATERIAL | CHUNK_START`, and retains that
non-final CV. Its nine-byte suffix becomes the final block, at counter zero with
`DERIVE_KEY_MATERIAL | CHUNK_END`; `OutputReader` adds `ROOT`. Omitting
`CHUNK_START` on this second block is correct. These flags and feedforward rules
match the primary [BLAKE3 specification](https://raw.githubusercontent.com/BLAKE3-team/BLAKE3-specs/ac78a717924dd9e6f16f547baa916c6f71470b1a/blake3.pdf).

The compact owner contains the 32-byte secret CV and public backend tag, with a
compile-time size ceiling of 40 bytes. Its fields remain private, it has no
Clone/Debug/serialization, and Drop wipes the CV. Construction wipes the
temporary full hasher; GC wipes the 64-byte seed/session material. `PrgSession`
contains this owner directly and has no full-hasher cache fallback. The cold
`Prg::new` path retains its original stream contract. Query/purpose reuse repeats
bytes, as documented. The new vendor capability is default-off and enabled for
GC; existing default BLAKE3 dispatch remains unchanged. The four-block XOF
math, public counter carry, tail handling and bounded stores retain the findings
of the [earlier source review](prg-optimization.md). Its module path is explicit.

The AES path passes four independent framed hash inputs to one four-block
encryption. Evaluation passes two real inputs and two public zero dummy blocks;
only the two real hashes count. Candidate labels retain the same paired tweaks,
including full-width `2*g` arithmetic. Inputs, all four AES blocks and returned
hash cohorts have explicit wipe owners. Selection, comparisons and established
AES arithmetic remain independent of secret values. Backend registers and
compiler-created copies retain the documented erasure limitations. No new
cryptographic construction or malicious-GC claim is introduced.

The final audit verifies:

- Two complete 46-population runs: 46 body rows, 46 harness rows and 52 blocked
  rows each, with two actual samples per measured row. All 144 CSV rows and
  nested fields match JSON in each run.
- All 746 primary traces and three separate instrumented traces: exact module
  identity, complete instructions, page-region charges, slice totals, cycle
  debits/refunds and scheduler ledgers. No lost or truncated executions occur.
  Raw body, whole-update and page costs remain separate and include actual fees.
- 28,676 native/Wasm output-checksum comparisons per primary image, the
  1,024-pair equality probe in all three images, and exact logical counts of
  28/14 hashes, seven ANDs and eight XORs/NOTs per party per equality query.
- In every image, 64 bytewise XOF cases compare all 40,875 returned bytes with
  native outputs. Hash/keyed/derive-key modes, all listed output lengths,
  chunked/one-shot fills, offsets 0–31, a four-block low-word counter carry and
  positions ending at `u64::MAX` pass, with intact canaries and exact end
  positions. Compact-prefix construction also has native full-byte equivalence
  tests and target checksum checks. This distinguishes backend byte coverage
  from the separate compact-prefix tests.
- Every canonical output and all 10,526 archived source files and 10,533 debug
  source entries per image; the SDK source closure matches across the primary
  pair. Generated codecs and factory adapter bytes are exact, with only the
  recorded artifact-helper import remap. Qualified normal13 binary/catalog
  identities and clean owned-session shutdown match their receipts.

The scalar artifact is `d8700b83f61ff9b40a7eae581d8a9c0c3a7812662df8bf225d5fc09a5142e858`
(386,706 bytes). The selected artifact is
`d39a7c0bfcc86be1db9dd7f4535e35d6e7eff0582bf4b66c25baa8737d86fcdb`
(418,585 bytes), adding 31,879 bytes. Its features are `prg-simd`, `prg-xof4` and
`batched-aes`. The instrumented image has separate identity
`ed6a62b9dde3f037246d8a6c881e9c2dd4ae110c302d1ab8137bee007019d6d7`
and emits no primary performance rows.

Representative actual costs from the matched pair:

| Population | Scalar body | Selected body | Scalar whole | Selected whole |
| --- | ---: | ---: | ---: | ---: |
| AND garble, N1000 | 34,743,339 | 11,347,339 | 106,388,583 | 51,992,583 |
| AND evaluate, N1000 | 17,261,337 | 9,511,337 | 18,660,054 | 10,910,054 |
| Equality garble, N1000 | 276,114,345 | 104,228,345 | 404,382,108 | 178,055,033 |
| Equality evaluate, N1000 | 122,624,335 | 68,183,335 | 129,157,532 | 74,716,532 |
| PRG fill, 1 MiB | 39,276,989 | 15,774,483 | 81,522,264 | 58,019,758 |

These are measured function-stage costs for the combined selected image, with
page fees included. Every repeated body/prelude/check/page counter is identical.
The sole whole-update variation is `prg-secret32` N100: fixture ID 126 becomes
128, adding one Wire byte and 45 instructions. Integer medians floor the
half-instruction midpoint while retaining both exact samples. Network payloads,
framing, rounds, qualified wall time, peak live heap and the 52 unavailable
OT/full-protocol costs remain null. Dynamic instruction profiles were not
captured; complete ledgers and source archives do not imply per-block source
attribution or qualify a complete private protocol.
