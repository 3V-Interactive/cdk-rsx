# SABER implementation and qualification

- [x] Pin official Round3 specification, reference commit, licenses and KATs.
- [x] Review official AVX2/SaberX4, Toom/Karatsuba and primary NEON/NTT papers.
- [x] Implement typed main LightSABER/SABER CCA KEM and caller RNG APIs.
- [x] Preserve SHA3/SHAKE, exact packing/rounding and implicit rejection.
- [x] Add scalar schoolbook and genuine existing-SIMD128 polynomial candidates.
- [x] Preserve widened Toom interpolation and validate 13-bit/negacyclic results.
- [x] Pass full official KAT counts 0..3 on every native backend.
- [x] Match independent official C on 100 distinct seed records per parameter,
      including two ordinary malformed ciphertext rejection outputs per record.
- [x] Add full selected-backend setup checks against the C/KAT-validated scalar
      oracle before benchmark timing, with only 128 static entropy bytes.
- [x] Check all outputs of actual 100-operation fixture runs and capacity groups
      1/8/32/128/500 with explicit admission failures.
- [ ] Root resolves the new crate dependency and registers its case leaf.
- [ ] Root compiles/installs the canonical wasm64 artifact and checks actual SIMD.
- [ ] Measure matched whole-call/body/page costs and verify actual completed work.
- [ ] Inspect compiled secret paths and arrange independent security review.
- [ ] Select measured polynomial defaults only after qualification; preserve
      evidence for rejected variants.

No FIPS status, production readiness or IC speedup is claimed by native tests.
