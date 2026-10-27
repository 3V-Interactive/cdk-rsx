# R3 host packed/oracle source review

PASS for the reviewed host data flow and measurement boundaries. This is a source review, not actual installed-Wasm qualification or a formal cryptographic audit.

The packed input is exactly105 records for each query and100 for each update. Each record contains publicX32, message32, signature64, publicY32 and nonceY32. Both hints remain required and all bytes preserve original record order. Host packing performs structural width checks only; it does not remove invalid equations or replace canister validation. The Rust packed descriptors borrow every original field from the received byte buffer. Its independent105-record filter is the same chunk16 verification backend as the record route; accepted bytes are copied in their original order, and the proof and update still call the normal checked library APIs.

The actual packed query reply remains a ByteBuf in measurement rows and raw Wire files. checkpointQueryView creates a separate post-capture view with100 newly owned record slices; exact key/message/signature/P-Y/R-Y identity comparisons cannot mutate the raw reply. The next update receives the original query reply carrier, not a repacked validation view. The separate fresh-canister update packs the original host population and requires a byte-identical complete request to the sampled query-backed checkpoint update. Its own call history permits only the excluded noop and the direct update, with zero prior queries.

The independent Noble/OpenSSL oracle retains all201 original ordered terms even for repeated-key populations. Transcript SHA256, nonzero full-width ChaCha weights and BIP340 challenges remain unchanged. Canonical scalar digits use exact BigInt unsigned shifts, m=ceil(256/b), and the final partial digit is not truncated. The base proof uses m XY slots plus ceil(m/8) bitmap bytes. Noble independently computes the checkpoint suffix H1 through H(m-2), with 2^b recurrence, and its exact XY/identity bytes. Every actual query prefix and complete proof is compared with those precomputed bytes. Honest witnesses depend on b, not challenge/execution window; t still changes the verifier challenge contract and coefficient bound. This is not a claim of blanket t-bit security.

All Noble proof construction happens before createSession. Packing and Wire request encoding happen before traceCall. Reply validation/unpacking and oracle comparisons happen after capture. Whole guest instruction traces therefore retain actual request decoding, cryptographic preparation, proof work, response encoding, cleanup and page fees. Phase/body/page views overlap and are never subtracted. The diagnostic host latency includes the local response decode in invoke and must not be presented as network or production IC latency. Unique fixed29-byte query callers, exactly one completed nonreplicated-query row, exact module hash and complete trace requirements prevent a cached reply from qualifying. Gzip install hash remains distinct from the uncompressed executed module hash.

Changing record transport removes redundant per-byte visitor/signature-vector allocations without changing the supplied public statement. Changing b intentionally changes the number/width of columns and deterministic proof size; all comparisons must label b/t/query-window/update-window/transport and keep the same full input corpus. Jac/XYZZ arithmetic remains a separate implementation variable and needs its own native plus actual-IC qualification. The host receipt records the live source hashes used by each run.

Coverage qualification: the focused live runner exercises five invalid incoming equations and seven adversarial checkpoint updates. Later repeated-key wrong-Y handling has native packed-vs-record parity coverage and a host preservation test; this runner does not separately measure a live wrong-Y query. Full source attribution is unavailable for nondebug artifacts; packaging must not infer it from complete charge ledgers. Explicit workspace vector backing is not peak memory.

Host tests before integration:37 PASS across radix*.test.mjs and artifacts.test.mjs, including all25 digit widths, established b8/16/32 proof hashes, original201-term100-record proofs at b16/19/20/24 for all three signer populations, bitmap remainder cases, packed105/100 field equality, scattered key order and exact fresh packet identity. Actual root builds/IC runs were not performed by this reviewer.

Reviewed integration HEAD: `770e64f315034a542cd16e361258c5b36f6335fe`. Source hashes below identify the exact read-only snapshot independently of subsequent documentation edits.

```json
{
  "bench/minima/measurement.mjs": "47d7c4ae0d8f165aa5301e22dae0d26fefb5ad3a80f4108310360519fad0d6f6",
  "crypto/bench/artifacts.mjs": "ed700a7c584f95d2f06ae45c4332afcde5252be782929566d7bc6449620b9f7f",
  "crypto/bench/canister/src/lib.rs": "bda43598ab9ce15703179041f7e0727bcbba08d0f90e684106ac5a54bc3e6111",
  "crypto/bench/canister/src/radix/packed.rs": "f9a47ba4ad79ec23845d3f5aa8244319090e2f3fd45b48b00490f0ec4f8eb52f",
  "crypto/bench/profile.mjs": "bf840ecfed6c508463431a391367807a496b5a1a854ce29ccc298e4ab9d84a9e",
  "crypto/bench/radix-checkpoints.mjs": "e999ad56efd74bb38d6fbb952b1e74a47b4d5c66cc1241c1ccceb3d2ebe56cc6",
  "crypto/bench/radix-packed.mjs": "1bf4db7ed426d8988f1ff880ec9742b19af4ad2657a24579b6487f1c716ada34",
  "crypto/bench/radix-proof-oracle.mjs": "93f854ac558630371d0e4580b630dd561e2c1f5760a2876b0afe72835c875116",
  "crypto/bench/radix-query-profile.mjs": "c57db53133f8e4b5450657efd097d0cc9776f1e44f2e0bbbb4e30786e42a6711",
  "crypto/bench/radix-vectors.mjs": "721f505f4bb0c89cc89fa4cac3917861d3ed27a0362482137b738619e80f48d1"
}
```
