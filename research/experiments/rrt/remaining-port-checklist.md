# Remaining original-port work after the native-retained pivot

This is a checkpoint, not a passing-test report. The native RRT baseline and
actual IC safety qualification take priority; do not change SDK layouts while
those artifacts are being qualified.

| Area | Existing files/evidence | Remaining work |
| --- | --- | --- |
| Generator | `crates/cdk-rsx-takt-generator`; all format-1 recipes, typed ports, original validation/grammar fixtures, SHA fingerprint and query profile generation | All 29 tests pass against the native engine (`tmp/native-generator-tests.log`). Later connect startup graph snapshots and exact selected trace-edge metadata when the shared Inspector API is ready. No new graph format or runtime registry. |
| Seven-workflow throughput app | `bench/fourcans`; seven unchanged JSON files, native workflow carriers and constructors, original wire DTOs; all six current native host tests pass (`tmp/native-fourcans-tests.log`); canonical 5,915,412-byte Wasm and 289-input source guard pass (`tmp/fourcans-native-retained/source-receipt.json`) | Actual IC correctness and matched full-drain workload measurements. Frozen encoded artifacts remain historical controls and do not qualify native throughput. |
| Token native reducer and actor | `tmp/market-token-ledger-stage`, `tmp/market-token-app-stage`, `tmp/market-token-bounds-stage` | Native account/amount/allowance/expiry maps, shared Cleanup and Native workflow carriers are staged. The five native reducer tests pass; whole-actor workflow compilation hits the generic Takt contract const-evaluation threshold. Resolve that gate, run the four workflow tests, publish the shared ledger and remove the old actor-local copy, then qualify normal and small-limit artifacts. See `financial-native-integration.md`. |
| Token IC tests | `tmp/market-tests-stage/examples/fourcans/fungible_token/test` | Run all 17 original cases: distribution3, replay6, storage5, sweep3. Keep original JSON and assertions; record lifecycle harness adaptations. The earlier nine encoded native tests do not qualify this native representation or actual KEEP. |
| NFT contracts | `tmp/nft-contracts-stage/{mod,actor,wire}.rs` | Publish under `crates/cdk-rsx-market-contracts/src/nft`, export once, then compare generated Candid against original actor/peer IDL. Preserve exact Nat/Int and account bytes. |
| NFT reducer | `tmp/market-nft-ledger-stage` | Publish shared `cdk-rsx-market-nft-ledger`; staged native Cells and indexes preserve all 256-bit token IDs and numerical ordering. Metadata is separately owned and retained during permission changes. Shared cleanup and the public pure normalization boundary are adapted; compile and qualify after common exports land. |
| NFT application | `tmp/market-nft-stage` | Publish `examples/market-nft`, native library constructors and `Native` carrier derives are staged; bind real scheduler statistics and compile. Keep transient initialization DTOs only through synchronous mint. Preserve authenticated peer versus original caller, exact saved replay identity, 24-hour idempotency, reservation delivery rights, queued approvals and child subscription ordering. |
| NFT test fixtures | `tmp/market-nft-bounds-stage`, `tmp/market-nft-wire-stage` | Publish separate fixtures using the same ledger, not a copied reducer. Build source small-limit and ordinary-Candid topic encoder artifacts. |
| NFT native tests | `tmp/market-nft-stage/src/tests.rs` and `src/workflows/tests.rs` | Run five participant, three engine/workflow and one full-width ordered-key test after publication. Their existing source covers replay before ownership checks, reopening, independent reservation rights, expired queued approvals, malformed identities, gift deadlines/overlap and superseding revocation. None has executed yet. |
| NFT IC tests | `tmp/market-tests-stage/examples/fourcans/nft/test` | Run all 23 original cases: Gift4, replay5, Reactor2, revocation5, storage7. Adapt only documented harness lifecycle details and physical namespace1 to automatic-identity continuity across KEEP. Rich trace/Inspector cases remain dependent on honest shared history implementation. |
| Other market actors | Original `examples/fourcans` account/shop and integrated market flows | Still need separate faithful ports and original tests. Accepted JSON is not an executed application. |

## Shared authoring gap exposed by financial carriers

`BoundedNat<N>` exposed a missing native representation. Its implementation passes
five native ownership/boundary/contract tests and the invalid-bound compile-fail
doctest. Actual financial IC/KEEP qualification remains open. NFT IDs require all 256 bits. Token participant
amounts are 256-bit, while source workflow admission retains larger bounded
values before participant rejection. Do not narrow to u64 or silently encode
the same value on retained backing. The staged NFT index uses explicit fixed
big-endian keys preserving numeric order under native Map's `Retained + Ord`
contract.

## Generator/Inspector boundary

Generated profiles already expose graph descriptors, read-only redaction and
authorization. Remaining shared-engine work includes actual rich historical
visits, revisions and instruction attribution. A blocked old definition cannot
reconstruct its graph from a hash alone; save its immutable descriptor at startup
rather than constructing one from the new program. Trace selection must carry
the actual chosen Choice/Catch edge once; repeated targets make a later
`(from,to)` lookup ambiguous. Do not rerun user predicates or invent edge order.

The original optional participant instruction annotations are not currently
aggregated in the Rust core Reply. The benchmark preserves their wire fields,
but source-equivalent remote trace attribution needs explicit implementation and
qualification. Compiler JSON source maps exist; rewriting rustc diagnostics
through them remains a developer-experience improvement, not a runtime gap.
