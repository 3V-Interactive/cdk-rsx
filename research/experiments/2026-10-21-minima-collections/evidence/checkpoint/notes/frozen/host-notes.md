# Host benchmark handoff — 2026-10-21

Main changes are limited to `bench/minima/run.mjs` and `bench/minima/README.md`; neither was committed by this task. Rust, helper and library files were read only. The README and runner were frozen for the parent canonical build.

`node --check bench/minima/run.mjs` passed. `node bench/minima/run.mjs --self-test` passed; its output is preserved in `host-self-test.json`. No server, guest build, installation or observed IC call was run by this task.

The runner uses only repository-relative imports of the qualified measurement helper and SDK Wire client, with the existing locked pic-js 0.16.1 dependency. It verifies full canonical artifact records and the required typed API before installation. A fresh output path and explicit PocketIC binary are required. The helper owns and shuts down its server/instance.

## Measurement scope

* 100 committed seed calls of 1,000 entries and freeze, tracing off.
* 142 model/matrix rows: 79 fixed/indexed/membership/prefix scalar/grouped lookup rows, 24 Bloom rows, 24 HLL duplicate/new observation rows, 15 bounded scan rows. Each has 32 fresh updates after one warmup.
* Three additional 32-call HLL estimate rows, five 32-call single-collection replacement rows, and one separate 32-call no-op row: 151 timed rows total.
* HLL new rows reset to the same 100k baseline outside the capture, warm one seeded duplicate, and use `200000 + sample * count`. Scalar and batch final estimate/register summaries must match for the same precision/count/key series. Actual increase counts are diagnostic: scalar counts events and batch counts distinct changed registers.
* Mutation warmup uses index 431 outside the measured series. Target values are read back outside capture; all changed values are restored using the guest replacement method before lifecycle checks.
* Sixteen separate one-execution profiles each have an adjacent same-input unprofiled companion, without a warmup between them. Full trace/profile receipts, instruction/memory completeness and reconciled ledgers are required. Cache history may evolve across the companion pair; the delta is reported rather than assumed away.
* Complete endpoint instructions, body Counter0, observed heap-page fees/regions and host-window time remain separate. No universal no-op subtraction. Host times include transport and oracle work.
* Layout and management memory inspection are outside observed windows. Reserved-block layout excludes retained root/authority/directories; aggregate live blocks include Hylix virtual pages and exclude physical block zero/free high-water.

## Lifecycle scope

Samples cover every exact collection, Bloom and HLL. Checks include same-Wasm KEEP, slot generations 1/2 before and 3/4 after KEEP, rejected-contract upgrade rollback when provided, trapped replacement rollback, committed replacement through KEEP, original-value restoration, and new HLL batch/idempotency through KEEP. Without the rejected artifact the result status explicitly records the missing check. Allocation/deletion performance is not claimed.

Exact key/value/checksum oracles cover ordinary lookups/scans/mutations and Bloom hit/miss outcomes. New HLL update counts are bounded and reported, with final matched summaries and observed 10% cardinality-error checks; independent native library fixtures own exact hash/register-rank qualification.

## Source provenance at handoff

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `bench/minima/run.mjs` | 41868 | `11018e9149c9b44533f7b7618dce48d8d3c572606c8d7348b9b227488767b2aa` |
| `bench/minima/README.md` | 3955 | `d7c679dcd55033792435e538eb0475ab862852d7e1884194afd3f5d44020e508` |
| `bench/minima/measurement.mjs` | 17451 | `29c902f72830312cd1d4f09e6369ef521b779f094b7f48af291653a597413843` |
| `bench/minima/pic-http.mjs` | 2642 | `34b915647f36ae546a6b006c7ceff00792ce18ecb34a7f05d0557e8dca034c9f` |
| `ver1/tools/wire-client.mjs` | 5414 | `87ba2bbe10a93a91cfd5e26110a4cec6a156fe1e133441be7af844ff3ceac979` |
| `ver1/crates/cdk-rsx-ic-wire/src/typescript/runtime.mjs` | 16657 | `97d686453c4a732a0b1d19c5c01f391efce87c04604ba1436818303b5bebc712` |
| `rrt/bench/chat-rsx/scripts/verify-build.mjs` | 1834 | `dc1633e1dc6b46975e4e4e6dadeb0341b70656b819326b646fab70f72a248e2f` |
| `rrt/bench/chat-rsx/package-lock.json` | 25396 | `eed629c84548f30e6ebdab70235a8eb6576189e61dd67e1d1338d7abf00361b9` |
| `bench/minima/src/lib.rs` | 2042 | `77df416a50d1c14ea690a5d355223b0075e192ca3bf661ca2e1468175bdd241b` |
| `bench/minima/src/api.rs` | 556 | `4eaf038e889e949a3bcb2c2a13bb488e274495c89f5417a8898b19153114244c` |
| `bench/minima/src/tables/mod.rs` | 21217 | `167e597b8bc1850612f323bd60b7a3789f6913d33addf55649932c7a18b1a816` |

The parent run records fresh host/API source receipts again and rejects changes during measurement. These handoff hashes do not claim an IC artifact or performance result.
