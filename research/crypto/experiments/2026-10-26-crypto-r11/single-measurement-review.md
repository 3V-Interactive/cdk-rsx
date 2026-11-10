# R11 separate single-call measurement review — 2026-10-26

PASS: no measurement blocker found. Read-only source/artifact/trace review;
no source changes, builds, server calls or live-server actions were performed.

The two runs measure **100 physical updates, each carrying one different
P/R-hinted standard Schnorr record**. Their statistics are recomputed from all
100 actual rows per artifact. They are not a bulk100 cost divided by 100.
The selected artifact uses fewer whole-message instructions for every matched
record; its mean falls by 341,138.83 instructions, or 13.7061722%.

| Actual single-call statistic | Baseline | Selected |
| --- | ---: | ---: |
| Whole-message sum over 100 calls | 248,894,312 | 214,780,429 |
| Whole-message mean | 2,488,943.12 | 2,147,804.29 |
| Whole-message min / max | 2,426,261 / 2,549,171 | 2,096,354 / 2,180,772 |
| Body sum over 100 calls | 211,939,872 | 177,831,729 |
| Body mean | 2,119,398.72 | 1,778,317.29 |
| Body min / max | 2,056,774 / 2,179,614 | 1,726,867 / 1,811,285 |
| Page instructions, mean / min / max | 480,000 / 480,000 / 480,000 | 480,000 / 480,000 / 480,000 |

- Runner `crypto/bench/schnorr-single-calls.mjs:20` pins the corpus and validates
  its distinct population. Lines 39–46 select exactly one record and issue one
  `fresh_verify_schnorr` update with backend0 and control=false. I independently
  reverified all 100 signatures and both coordinate hints with the existing
  Noble validator, re-encoded every request, and decoded/validated every reply.
  There are 100 distinct public keys, messages, signatures and request hashes.
- All 100 corresponding baseline/selected request byte strings are identical,
  each 198 bytes. Each decoded reply has verdict `[true]`, zero item errors,
  `aggregate_attempts=0`, `individual_checks=1`, both supplied-hint counts1,
  zero aggregate workspace, no fallback and `prior_call_preparation=false`.
  Reply semantics match across artifacts after excluding the body counter.
- Lines 33–36 issue exactly one traced, excluded `noop` primer per run. Its
  archived endpoint is `fn noop() {}`; it performs no signature/key preparation.
  Each primer costs 163,211 whole instructions with 160,000 page instructions
  and is absent from the 100-row statistics. These are runtime-primed calls,
  not a claim about the very first update after installation. Host-side corpus
  signing/hint generation is outside the verifier measurement.
- The compiled `fresh_verify_schnorr` endpoint directly calls call-local
  `fresh_schnorr::verify`; backend0 runs `singles`. Archived baseline and selected
  hint-verification sources validate fresh input and form the challenge inside
  each call. The selected equation constructs its public-key table locally.
  No prior-call key/signature preparation or cryptographic result cache is used;
  immutable public generator/tag constants are not per-user cached preparation.
- Independently checked all 202 gzip/raw trace hashes against their receipts.
  Each trace contains one completed, committed, single-slice ingress update,
  with no discarded attempt, retry, profile, truncation, dropped instruction or
  missing memory detail. Execution IDs are primer1 then samples2..101. Whole
  instructions, attempt totals and page charges exactly match the saved rows.
  Page-region charges reconcile on every call; stable-memory charges are zero.
- `rows.jsonl` exactly matches `results.json.rows`; every reported count, sum,
  mean, min and max recomputes exactly. Whole-message instructions are the
  authoritative ranking. Body/page views overlap and must not be added or
  independently subtracted from the whole charge. No control subtraction or
  native wall-time claim was used.

Evidence is local and gitignored under
`crypto/bench/results/r11-final-separate-single-{baseline,selected}-20261026/`.
Both runs pin corpus SHA-256
`7ea88074ad0d67ec08049d27323a629f208d46a8b4514637eb2d15b1bafe2e42`
and interface SHA-256
`28a3944e69f322d8845c010678133ca1b2a682347f34e4985691ac44e707a079`.
The concatenated 100 request byte strings hash to
`513eca453511d3d7663d0e8ef2e7a4c5048e205e19f2b4c52d9a4cf7d1fe5d79`.

| Exact SHA-256 pin | Baseline | Selected |
| --- | --- | --- |
| Installed uncompressed Wasm | `ebf6d34aa79eca8f9b0de9f2c12d6f90939033c70efe5a2b8a1104372eb0848b` | `b451c7c3eaf1b8520cead143bbce9a68f99b37da771ecae5dddcd6108acb7eb3` |
| Canonical manifest | `5ea549b345add8b537ede283875f0f394fd77b6e1ca50efe93abe0d0917eea20` | `34b6b0eb7e85d0bcbcccb0d8de987b6aadc1a0abf5125df2d378e35e89c6e2f8` |
| Source archive | `478efe8157e4069638a681274355981129ba39b0519b93619c98ef6452ee003f` | `f9f8deb6e2cf0c1abf5da617d7cc579d6f6b9fba7f255390736bb0be32dc7c5d` |
| Results JSON | `6c5e4a825cabb0605ecadc65362356d0eb70c7219bfde89fa469a023699f0c46` | `437121c2506cd9d4a7519e85a7162c724faf8ffa4df70b28d5be521faa8756cf` |
| Ordered trace-hash list | `3669f5025861c8677358f6dbf1cac7db7cabb28ee5d265c0c440facd938a24f2` | `9eafe162e20d0a28bf7ea022811ead6467df42681cb36c37ce96da812e55088a` |

The trace-list pin hashes newline-terminated gzip SHA-256 values in order:
primer, single000 through single099. All canonical output files and all
10,404 baseline / 10,415 selected compiled-source entries were independently
hash-checked. The seven host-source receipt entries also match the reviewed
files; runner SHA-256 is
`e053ad0cf3603e49974a7182dd603af0ca556c97210d698c13be010a11b611e0`.
Both trace/session receipts identify server binary
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`;
catalog hashes match and both owned sessions exited cleanly. Build-reported
HEAD `f6d0b9ae25d4e7949636621399c9f5b791d33e56` is not a clean-tree claim;
the exact Wasm and archived source pins identify the measured implementations.
