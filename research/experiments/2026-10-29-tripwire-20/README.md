# Twenty-case protocol qualification

[Results](../../benchmarks/bench-2026-10-29-tripwire-20.md), [exact comparison](comparison.json), [independent review](review.md) and [fixture](../../../bench/protocols/tripwire-20/README.md).
The SDK is unchanged at `2b4884840bb97e8851d8d8a4b4a3203848e83606`.
Harness base is `afaeae14531f95a5ede823a6dd7dad0f1e13e7b5`, with the new fixture captured in canonical source archives.

## Scope and checks

Four fresh canonical builds use pinned nightly 2026-10-15, wasm64, identical release settings, and mutually exclusive codec features (or the empty default-feature control). The source archive and output hashes are verified before execution. SDK Candid 0.10.38 is the optimized local fork, not an upstream-Candid performance claim; IC Wire is unchanged registry 0.7.21.

Native executions pass: Tripwire 10, Wire 5, Candid 5 tests, including four shared model tests repeated in each feature (12 distinct tests total). The native descriptor exporter and twenty-case host codec self-test pass; two additional host oracle tests reject changed/extra fields and check record prototype normalization. The raw logs and initial failed native attempts are retained.

The successful run contains 540 measured physical updates and three excluded startup updates. Each complete response is checked. Trace receipts identify one committed physical attempt per sample and reconcile 80,000 times accessed-plus-dirty metered heap regions with included page charges. Initial-suite and steady observations remain separate; numeric boundaries and producer seeds vary. These are protocol access/return fixtures with empty roots, not storage, persistence, async, RRT or latency qualification.

The pinned PocketIC 16.1.0 executable has SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`. It is not duplicated in the packet. Source research of IC `49a94778d9aff90139cadc4f9c14b98b2aae42a4` is separate from that measured binary. Official WABT 1.0.36 provides raw/prepared Code-section sizes; its exact output and tool identity are retained.

## Reproduce

From the harness root, source `cdk-rsx/ver1/tools/env.sh`; build `tripwire-20` using the canonical builder with `--offline --locked` and `--features tripwire`, `wire` or `candid` into separate fresh output directories. Omit features for the empty control. Run the native `layout` binary with the Tripwire feature, then follow the fixture runner commands. Do not reuse output receipts as proof of a new build.

Original artifact directories were `/dev/shm/tripwire-20-20261029/artifacts/{tripwire,wire,candid,empty}`; the successful output was `/dev/shm/tripwire-20-20261029/results/run3`. Raw absolute paths in frozen receipts remain their actual paths. The packet retains artifacts, source archives, runner/helper sources, native/host checks and complete trace shards; fresh builds must generate fresh receipts.

## Preserved failures and host-source boundary

Native first attempts referenced update functions excluded on non-Wasm targets; fixture-only test wiring was corrected before canonical builds. Run1 stopped before starting PocketIC because the host expected no Cargo `default` feature marker. Run2 completed three validated samples; a fourth physical update executed before the host rejected an equal-valued Wire record because its JavaScript prototype was null. All four raw traces are retained. The corrected oracle normalizes record prototypes while preserving all own keys and values, and normalizes byte views without enumerating megabyte arrays. Extra fields, wrong values and truncated bytes still fail.

No guest Rust, SDK or Wasm changed between those runs. Canonical source archives retain the exact older host snapshot present at build time. Successful run3 separately pins the actual revised host scripts and their helper closure in [sources.json](evidence/sources.json). The packet includes both snapshots and all failed-run receipts; no metadata was rewritten to pretend they were identical. The successful server was shut down and its temporary directory removed.

[Evidence file manifest](evidence/files.json), [checksums](evidence/SHA256SUMS), [full result](evidence/result.json), [artifact summary](evidence/artifacts.json) and [complete packet](evidence/packet.tar.xz).
