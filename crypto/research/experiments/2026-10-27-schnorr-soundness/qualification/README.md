# Schnorr adversarial/soundness qualification

Complete implementation-test evidence, not a cryptographic audit or production-readiness proof. The mathematical argument is conditional on fixed commitments and fresh independent challenges with2^t<n; deterministic Fiat-Shamir/adaptive-input security requires additional assumptions. Original reviews and scripts are copied byte-for-byte with their original source/path scope. No runtime function, manifest, lock or SDK changed.

The corrected live run has101 actual update captures:13 fresh valid controls,67 typed malicious rejections, 2 narrowly expected malformed-Wire SDK traps,6 subsequent valid recoveries and13 excluded noops. There are no prior queries or prepared-key/verdict caches. Typed cases may not trap. The original98-capture run remains a labelled FAIL: its host classifier did not recognize the actual SDK enum/error outcome. Both runs use canonical Wasm a8992427… and server6a9a75ad…, not a new build or performance comparison.

The original-proof/stale-weight scalar forgery retains every checkpoint recurrence and the terminal identity, but fails the freshly recomputed current-statement column relation. Its actual typed rejection is required by verify.py. Two isolated guard-bypass mutants were killed by targeted assertions and restored clean; these are test-sensitivity evidence.

[live-evidence.tar.xz](live-evidence.tar.xz) retains every original live trace.gz, terminal/submit/result JSON, Wire request/response, pin and inspection byte from both runs. [live-members.json.gz](live-members.json.gz) records each original hash. XZ compression shares repeated data without normalizing or rewriting the originals. Only computation catalogs are omitted with hashes in [omitted-files.json](omitted-files.json). Native/mutation/model/host gates are preserved separately, including failed classifier and mutant logs.

The original mathematical review remains at [reviews/math-review.md](reviews/math-review.md), and its relative script link still resolves to [temp/math-toy-proof.py](temp/math-toy-proof.py). The maintained portable model and root repeat receipts preserve their separate source identities. All stored/original file hashes are indexed; checksums are not signatures.

```sh
python3 verify.py
sha256sum -c SHA256SUMS
```

Root must force-add any globally ignored archive, then verify the complete Git-index export before committing.
