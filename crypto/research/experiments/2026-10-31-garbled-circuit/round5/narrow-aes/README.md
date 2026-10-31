# Round 5 narrow AES widths 1/2/4

Final chosen widths; earlier 1/2 checkpoint remains separately qualified. Fresh matched control and selected images each pass 91 bodies and 91 separate empty harness populations, with two samples per body/control. All 91 native outputs and 68 batch-probe records match round4. Both images include the BLAKE3 cutoff: lengths 1..6 use single-query readers; lengths >=7 retain SIMD query batching. The selected image additionally enables the optional narrow AES route. Eight-block calls remain Boolean/fixsliced.


Actual selected instructions per operation/query at N=1000 (whole includes page fees):

| GC function | Raw body | Whole checked update | Page fees |
| --- | --- | --- | --- |
| aes-block | 1,280.335 | 2,678.693 | 480.000 |
| gate-hash | 1,886.335 | 3,283.217 | 480.000 |
| and-garble | 8,054.337 | 24,795.581 | 720.000 |
| and-evaluate | 3,616.059 | 5,014.776 | 560.000 |
| eq8-garble-gate-only | 65,817.343 | 100,423.824 | 2,720.000 |
| eq8-evaluate-gate-only | 29,043.126 | 35,576.323 | 2,960.000 |

These are function fixtures. Garbling whole totals include evaluator checks after the timer and are not pure Alice costs.

Actual raw Counter 0 bodies, checked whole updates and page ledgers remain in complete JSON/CSV. Garbling whole calls also evaluate outputs after timing: lower whole cost with unchanged garbler body is evaluator/postcheck work, not a pure Alice kernel win. No harness/page subtraction or N=1 projection is used.

Each primary independent audit checks 737 traces and 50,726 per-output checksum items. The separate seven-trace instrumented image confirms 28/14 hashes per equality and has no primary cost rows. The generic AES endpoint keeps 32 records but exercises repeated borrowed/in-place APIs and wide calls; exact width-specific block-result counts and 256 distinct key/input pairs are scoped by the review. Frozen GC/PRG byte contracts remain unchanged.

The optional byte-vector kernel uses secret-index register swizzles. Its constant-time claim is limited to supported-engine hardware register-swizzle lowering; source/native equivalence does not establish a universal-host claim. Engine/source-chain qualifications and assumptions remain explicit in independent receipts. Fixed public-zero setup remains a zero-sized owner; it is not general secret-key expansion. Standalone ChaCha profiles remain separate, with null GC suite IDs.

- [Control JSON](control-results/results.json), [selected JSON](selected-results/results.json), [CSV](selected-results/results.csv) and [independent summary](review/SUMMARY.json) preserve each complete population, both samples and attempt/page ledgers.
- [Source delta](selected-source-delta.json.gz) overlays the immutable round4 delta and verifies the complete selected-source index; every frozen source byte was checked. No large unchanged vendor/source archive is duplicated. Complete original source/debug archives remain local at their recorded paths.
- [Native reference link](native-reference-link.json) points to the byte-identical91-row/68-probe input preserved in round4; the fresh [native receipt](native-reference-receipt.json) records its binary/source/lock identity.
- Prepared Wasm gzip files are storage encodings; original installation receipts preserve submitted transport hashes. Raw/debug Wasm duplicates are omitted.
- [All trace hashes](all-trace-hashes.json.gz) index 1,481 original captures; representative full body/harness/probe captures are retained. Both compressed and raw bytes were checked against capture receipts.
- [Narrow source/model scope](proofs/narrow12/HANDOFF.md), [measured cutoff](proofs/query-cutoff/PROOF.txt), and the independent actual target receipts preserve their separate roles.

SDK sources, root runtime and allocator match the prior frozen closure. PocketIC normal13 SHA256 remains `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. Primary instrumentation is disabled. Wall-time statistics, peak live heap and network bytes/rounds remain null. IC OT backend integration/full protocol remain blocked; existing portable/WASI evidence supplies no fresh IC OT costs.

All prior round4 evidence remains byte-identical: [preservation receipt](round4-preservation.json). Original immutable run: `/srv/shared/code/newstack/playground/gc-20261031/round5-four-aes-001`. No original raw artifact, rejected experiment or receipt was removed. Source profiles, if retained, are separate diagnostics: complete charge ledgers do not make partial stack attribution complete or provide exact source-line costs.

The separately audited [evaluator source profile](selected-profile/review/REVIEW.txt) covers four cohorts and one N=1000 profile. Its complete charge ledger coexists with partial/truncated stacks and top-200 boundary attribution. [Bounded summary](selected-profile/summary.json); full source/profile sidecar hashes are retained without duplicate debug modules.

The separate [independent source/model receipt](source-review/source-review.json) retains its original scope and scripts alongside the exact actual-IC audits.
