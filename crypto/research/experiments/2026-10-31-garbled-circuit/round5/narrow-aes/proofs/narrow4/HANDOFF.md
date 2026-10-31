Four-block narrow AES screen

Apply `narrow-four.patch` after the frozen one/two-block candidate. Patch SHA256: `13f657124103d37d4ecf7d2a303731f97ee810a72d08a575a6ced2ba5f7b8bb5`. `git apply --check` passes. No main files, builds, caches or prepared artifacts were changed by this agent.

The exact baseline is the unchanged frozen `/dev/shm/gc-aes-round4-20261031/narrow-vpaes.patch`, SHA256 `79e49dd4f3c39f4594372c28b70add41a0d36f88b7a4ff8dca4c170e68e8bb3c`; its core SHA256 is `2e5dbd7e9648bbe91e4be9ce46729f277f4ce04e536ba5050b0f38e93f79a184`. Candidate core SHA256 is `cbd43ac4f54f1b6829060dfc563e4f5dcea22d85f0ba5c165ea93abd573bcc9b`.

This is one threshold experiment under the same optional `aes-narrow` / `simd128-vpaes` feature. Two public compile-time width guards change `N <= 2` to `N <= 4`. One/two-block calls keep their current narrow route; eight-block calls stay on the qualified bitslice route. The narrow function changes only comments. No duplicate implementation, compatibility variant, key format, S-box table, host check or algorithm is introduced.

The existing narrow function initializes every vector independently from its corresponding 16-byte input. Each round maps each mutable vector through the same byte S-box, ShiftRows and MixColumns and XORs the same immutable round key. It never reads another vector's state. Instantiating N=4 therefore computes four independent copies of the same already-checked AES function. All key decoding, equations, state/key guards and Drop lifetimes remain unchanged.

`check_four.py` proves the exact core diff is those two thresholds plus comments and verifies all narrow equations/vector helpers/tables are unchanged. Its independent FIPS/OpenSSL model passes 14,174 real narrow AES blocks, including full/reversed four-block groups, general/public-zero keys, FIPS answers and frozen GC hash/half-gate anchors. Receipts: `research/four-proof.json` and `research/hybrid-model-results.json`.

The unchanged-schema target probe adds generic `encrypt_four` and `encrypt_four_in_place` comparisons with the pinned AES32 oracle. Its existing reply ciphertexts and fields remain unchanged. It now checks 56 generic SIMD block results per case, 1,792 across 32 cases, covering 1/2/4/8 and narrow in-place APIs.

No additional constant table or secret schedule bytes are added relative to the frozen narrow1/2 candidate. Its total optional constants remain 272 bytes. N=4 owns 80 guarded secret scratch bytes: 64 bytes of state plus one 16-byte reusable round key. Native fixed-scan semantics, optional Wasm hardware-swizzle assumption, source pins and licenses remain unchanged.

Root owns native compilation/tests, actual Wasm byte probes, prepared size and full91 matched performance screening. Retain the four-block change only if whole equality costs and prepared size justify it. If rejected, retain the qualified one/two-block source and archive this attempt as evidence; no compatibility branch is needed.
