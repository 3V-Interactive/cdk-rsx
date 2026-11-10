Round 2 independently passes. `audit_round2.py` reads the frozen
`playground/gc-20261031/round2-001` evidence without building Cargo or contacting
a server. Its `audit_round2.json` SHA256 is
`d3c726f6025245f1dfa367e5aff6da5a84816ccc9a15f0a500bf53858e385f35`.
Earlier audit scripts, receipts and result archives remain unchanged.

Each of three primary images has 79 body rows, 79 empty-harness rows and 52
blocked OT/full-protocol rows, with two samples per measured row. All 1,917
primary and five separate instrumented traces pass hash, complete-accounting,
source-rule, cycle and page checks. The three runs compare 125,754 individual
native checksums. JSON, JSONL and all 210 CSV rows per image agree exactly.
Each artifact verifies 10,665 archived source files and 10,672 debug-source
files; the SDK source closure is identical across this round's images.

| Image | Prepared Wasm bytes | SHA256 |
| --- | ---: | --- |
| Scalar | 446,084 | `b3469be648223ecde01b528a7d4a64c426705e991b224691e3b3952719ec9f50` |
| SIMD/XOF4 + batched AES64 | 478,498 | `eef1e7e11d15941741a67d46048310baeaf1f4a25168b4758926b9fb5a31acb3` |
| SIMD/XOF4 + AES32 | 468,898 | `47e2b08c4b5c47097ee86c8f2801cdf67c01a9353a72591c3e2fb56408287e11` |

Every primary image and the separate instrumented image match the complete
64-case BLAKE3, 44-case game-PRG and 32-case AES byte probes: 241,972 exact
output bytes across four images, plus canaries and exact positions/acceptance.
The audit independently anchors the saved native game reference with JS
BLAKE3 derivation and a Python ChaCha interpreter, first checked against all
88 pinned Botan vectors (11,572 bytes). Node/OpenSSL independently matches all
32 AES probe cases (1,168 bytes), including FIPS197. These checks execute
outside all timed regions. The instrumented image verifies 28/14 hashes,
eight XORs/NOTs and seven ANDs per equality query for Alice/Bob as applicable.

All body, prelude, check, page and checksum values repeat exactly. The sole
whole-message difference in each primary run is the fixture-ID 126→128 Wire
varint boundary: one extra request byte and 45 instructions. Raw body,
separate empty harness, whole-message and page charges remain distinct; no
estimated fees replace the saved ledgers. Wall time, peak live heap, transport,
framing and rounds remain unmeasured. Blocked OT/full-protocol rows have no
invented cost or successful sample.

The 46 frozen GC populations preserve every native output from the prior
qualified round. The two-word GF-double replacement saves 210 instructions
per operation at every measured batch: at N=1000, body 384,343→174,343 and
whole 1,781,005→1,571,005, with page fees unchanged. The historical comparison
is between complete qualified artifacts; it does not isolate all source-level
causes of whole-message changes.

| N=1000 stage | AES64 body | AES32 body | AES64 whole | AES32 whole |
| --- | ---: | ---: | ---: | ---: |
| AND garble | 10,623,339 | 18,102,337 | 50,560,583 | 55,587,581 |
| AND evaluate | 9,334,337 | 8,721,335 | 10,733,054 | 10,120,052 |
| Equality garble | 99,160,345 | 151,513,343 | 171,939,033 | 220,001,031 |
| Equality evaluate | 67,135,335 | 62,844,333 | 73,668,532 | 69,377,530 |

AES32 improves evaluator costs while increasing garbler costs. These results
support retaining the existing batched AES64 default. The new scalar ChaCha
profiles also do not beat the selected BLAKE3 path in the measured shared-session
secret32 or 1 MiB fill cases. Their rows retain distinct profile/context IDs,
null GC suite IDs and `gc_suite_compatible: false`; their different byte
contracts are never represented as frozen-GC compliance.

Source review finds no blocking issue in AES32 or the experimental PRGs.
Final pins are chacha20 0.10.2 and cipher 0.5.2; exact provenance and licenses
are checked. Nonces injectively encode query/purpose, and every nonempty fill
checks its complete 2^38-byte IETF limit before writing or advancing state.
Full and partial final blocks, terminal empty reads and unchanged-buffer
rejection pass in actual Wasm. Keys, schedules, KDF temporaries and cached
keystream have private wiping owners without Clone/Debug/serialization;
compiler spills, registers and caller-owned copies remain outside that
source-level guarantee. ChaCha8/12 remain explicitly experimental choices:
[RFC8439](https://www.rfc-editor.org/rfc/rfc8439.html) specifies the 20-round
IETF construction. Fixed-key GC concrete-security and malicious-GC limitations
remain as recorded in `primary-source-review.txt`.
