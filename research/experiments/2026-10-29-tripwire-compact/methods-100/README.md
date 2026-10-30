# One hundred distinct Tripwire methods

The selected SDK `5c9a67f` produces a **525,981-byte prepared image**: 16.6639%
smaller than compact baseline `4847007`, and 22.9150% smaller than the old SDK
`09e68c7` control. All images use the same fixture source and deterministic
[checked-in generator](best-source/fixture-build.rs); emitted Rust stays in Cargo
OUT_DIR and was never patched. Exact identities and generator checksums are in
[summary.json](summary.json).

| SDK / public methods | Prepared bytes | Code payload bytes |
| --- | ---: | ---: |
| Compact baseline / 0 | 197,684 | 127,851 |
| Compact baseline / 1 | 202,920 | 131,476 |
| Compact baseline / 10 | 245,875 | 171,335 |
| Compact baseline / 100 | 631,156 | 539,900 |
| Old SDK control / 100 | 682,339 | 566,509 |
| Selected SDK / 100 | 525,981 | 434,793 |

The selected image has 458 function bodies, 48,157 custom-section payload bytes,
and 94,347 bytes with gzip level 9. The standalone sizing refactor was rejected:
it added 337 bytes. [sizes.json](sizes.json) retains all nine controls, raw and
prepared sizes, custom sections, official WABT 1.0.36 receipts and logical API
identity checks.

Actual IC checks passed all 100 complete request/reply round trips and four
invalid-input gates. Fifty-six matched full updates added 3,608 instructions
(+0.016706% including page charges): +63 per call for two representative APIs
and +65 for the other five. Page fees and request/reply bytes were unchanged.
This is a small measured execution regression, not a speedup.
[runtime.json](runtime.json) and [best-100-smoke.json](best-100-smoke.json) retain
the results. Application performance and lifecycle qualification remain separate.

The [trace index](trace-index.json) binds durable baseline and selected trace
archives to their original raw/gzip hashes. The selected
[source archive](best-source/tripwire_methods.source-archive.json.gz),
[manifest](best-source/tripwire_methods.manifest.json) and
[build receipt](best-source/tripwire_methods.build.json) preserve original bytes.
[artifact-locations.json](artifact-locations.json) records locations and hashes
for ignored large artifacts; executables and Wasm are not duplicated here.
Run `python3 verify-durable.py` from this directory to check the durable bundle.

Requests have distinct ordered required fields and every field contributes to
the checksum. Replies exercise generated encode and encode_into builders. The
native flag/value comparison uses an explicit kind/payload record and makes no
automatic Option or enum claim. The old SDK is a size control; no old decoder or
API compatibility shim was added.
