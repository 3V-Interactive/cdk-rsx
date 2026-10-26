# One round on the measured best picks — 2026-10-26

The qualified round retains faster HPKE/DHKEM, Ed25519, RSA preparation, KEM/KDF and hash paths. Schnorr keeps coordinate-preparation A; rejected point-formula B and Poly2 changes are reverted. One const-FLAGS hash core preserves original keyed packing, without a runtime selector or duplicate source body.

| Contract, N100 valid; STAGED except labelled FULL | Baseline first whole | Selected first whole | Reduction |
|---|---:|---:|---:|
| HPKE sender setup | 278,482,951 | 147,129,541 | 47.17% |
| HPKE receiver setup | 274,179,295 | 142,785,971 | 47.92% |
| DHKEM encapsulation | 266,234,122 | 134,722,476 | 49.40% |
| DHKEM decapsulation | 272,460,271 | 130,378,051 | 52.15% |
| Ed25519 strict, message256 | 160,567,266 | 142,979,685 | 10.95% |
| RSA3072 preparation | 1,137,668,515 | 893,995,417 | 21.42% |
| LightSABER decapsulation | 101,016,659 | 100,083,259 | 0.92% |
| SABER decapsulation | 174,157,859 | 172,357,459 | 1.03% |
| ML-KEM512 fresh decap | 126,112,690 | 125,733,390 | 0.30% |
| BLAKE3 hash, message256 | 862,339 | 778,314 | 9.74% |
| Keyed BLAKE3, message256 | 783,014 | 781,189 | 0.23% |
| User-key BLAKE3, secret32+ID32 | 522,917 | 521,792 | 0.22% |
| Schnorr P+R hints (FULL) | 63,140,679 | 62,804,790 | 0.53% |

Every row executes 100 actual operations in one physical update. DHKEM decapsulation compares scalar group1×100 driver iterations with SIMD group100×1; this control includes the driver/checksum differences. All selected N100 valid rows have three samples. ML-KEM and fresh HPKE/DHKEM retain owned outputs: samples 2/3 replace, drop and wipe earlier results inside the next body. Their first and steady/median3 scopes remain separate in best.md and the summary; key imports/context construction are fresh, never cached.

HPKE/DHKEM inputs are staged in a separate setup update. Raw imports, public derivation, workspace, complete schedules and owned cleanup occur in the body. Setup+seal/open uses message256, info29 and AAD30. Ed25519 keeps strict independent verification and its mixed-order acceptance policy. KEM sizes describe fixed seeds/keys/ciphertexts, not a nominal message length; shared-key expanded/epoch populations remain separate. Each endpoint retains its own post-clock output checking, included in whole cost.

FULL signatures receive 100 distinct signers’ keys, signatures, messages/prehashes and checked hints in the same call, with no prior key/point/result cache. Full-field Schnorr coefficients, ECDSA inverse relations/low-S and complete fallback remain unchanged. W7 N100 costs 62,804,790; explicitly selected W8 N500 costs 243,601,540 in an actual capacity call. Invalid/mixed N100 and N500 check every record, including all fallback singles. FULL AEAD retains every incoming key/nonce/AAD/ciphertext/tag byte and checks returned plaintext or failure wiping; all eight measured AEAD scopes exactly match baseline.

Ed’s inspected 640-byte loop still copies coordinates: four 160-byte copies, 40 vector loads/40 stores, no scalar i32 loads/stores or shuffles. RSA preparation improves body 365,035,046→121,362,018, while whole 1,137,668,515→893,995,417 still includes unchanged expensive 100-context verification after the timer. This is preparation, not full RSA verification. Unkeyed BLAKE3’s 84,025 decrease includes 80,000 fewer page instructions and 4,025 fewer remaining instructions; it is not solely an arithmetic gain.

Rejected Poly2 lowered to zero widening extmuls and 52 full `i64x2.mul` operations and measured about 0.3% worse. Point formula B traded multiplication for squaring plus two reductions and regressed ECDSA 0.39%, Schnorr W7 0.035% and N500 0.09%. The first keyed materialization also lost 0.67%; the final const-FLAGS cleanup instead wins 0.23%. These rejected captures stay frozen. Whole/body/page views overlap; no page/control subtraction, native wall-time inference or extrapolation creates a gain.

The [final audit](../../bench/results/r8-best-qualified-audit-20261026/qualification.json) passes 169 matched timed calls / 18,100 operations, nine extra hash-screen samples / 900 operations, 400 additional wrong-hint records and 280 audited traces; all nine owned servers closed. Independent ML-KEM gates run 40 official checks over eight unique vectors before ten fixtures. Native 309-pass/one-ignored validation belongs to the CDF combination; the actual final hash cleanup separately passes 22 focused tests, followed by the final target matrix. Initial registry/target-feature failures and the rejected RSA 32 fixture width remain preserved.

The [baseline](../../bench/results/r8-best-baseline-audit-20261026/qualification.json) is root 99efe813/R7; [candidate2](../../bench/results/r8-best-candidate-audit-20261026/qualification.json) is separately pinned. Final Wasm is `372c7a198a8f623ba7712e439b5de2cdd05738b686d1d0e6de2516cd0a4c58fe`. SDK 33f, PocketIC 16.1.0 and instruction pricing are unchanged; no runtime changes. The compact [summary](2026-10-26-best-picks.json) retains exact source/artifact/native/host/receipt hashes and first/median3 body/page values without copying raw records.
