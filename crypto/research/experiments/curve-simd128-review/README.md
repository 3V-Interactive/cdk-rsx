# Independent secp256k1 SIMD128 reviews

This archive preserves the independent field and point/wrapper reviews from
25–26 October 2026. No introduced correctness defect was found within their
frozen source scope. The [archive inventory](ARCHIVE.json) records full source
pins, hashes, original paths, coverage counts and deliberate omissions.

| Review | Frozen sources | Independent coverage |
| --- | --- | --- |
| [Field](field/review.txt) | `ffe6a334` | 5,577 four-lane groups; 18,148 lane multiplications and 18,148 squares; all 27 narrowing bounds |
| [Point/wrapper](point/review.txt) | ECDSA `8d74ccac` / `84c5b727`; Schnorr `a49b4142` / `6af8d2d9` | 1,666 ECDSA equations, 600 fresh verdicts, 3,072 point-lane comparisons, 129 bucket identities and 144 collision-heavy MSM cases |

The [field receipt](field/review-receipt.json) and
[point receipt](point/review-receipt.json) are unchanged originals. Compact
[integer-oracle](field/probe.py), [carry-bound](field/bounds.py),
[ECDSA](point/ecdsa/src/main.rs) and [Schnorr](point/schnorr/src/main.rs) probes
are retained with their receipts, manifests, lockfiles and small native logs.
Targets, executables, vendor/source snapshots and large output dumps are omitted.

The reviews executed native scalar-array models and inspected SIMD semantics;
they did not execute actual Wasm SIMD or the release-only limb getter. Wire
fallback was source-reviewed. These records are not a security proof, IC cost
result or qualification of later source. Absolute playground paths in the frozen
files are historical; reruns need a separate checkout matching the recorded pins
and hashes before adapting local probe paths.

Check the retained hashes and local links without building:

```sh
python3 crypto/research/experiments/curve-simd128-review/verify.py
```
