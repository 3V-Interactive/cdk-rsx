# SDK root flattening and PR benchmark integration

The starting unified revision was
`454e95fcab666bb0253cea87a8f8fef8a29121ab`. This change moves its
`cdk-rsx/ver1/` workspace directly into `cdk-rsx/`, updates current consumers,
and makes the repository README a linked library and directory index.
Historical research and exact source citations keep their original identities;
research navigation links follow the current source. The resulting SDK source
tree is `e45ff5ed12f7eb4b9d723280240dd86256d5aa17`; build reports additionally
record the actual compiled local-source closure and artifact hashes.

## Compatibility boundary

SDK policy scopes now identify `sdk/crates/...` rather than
`sdk/ver1/crates/...`. Source-policy producers, compiler/build inputs and source
remapping therefore require fresh qualification. No alias asserts that a prior
installed artifact is compatible with this relocation.

The [previous registry](previous-compatibility/approved.json) and its four
hash-bound records are preserved byte for byte from the starting revision.
They are historical qualification inputs, not approvals for the moved source.
The current SDK approval registry starts empty. No previous receipt or absolute
build path is treated as a new build.

## Documentation audit

Maintained SDK/package and harness guides were checked against their code.
Corrections include transient timers and executor state, typed cold migration
limits, automatic Store catalog traversal, the Wire-based RRT verifier,
crate-local authoring checks, graph/engine boundaries and the complete native
fuzz registry. Crypto/compression READMEs now navigate current packages and
explicitly separate historical experiments from present support.

Imported upstream documents and historical experiment claims retain their
original scope. A local-link check does not establish every external claim or
historical measurement anew.

## Validation and benchmark scope

All 144 active Cargo manifests had resolving local dependencies. The 153-task
native/authoring/host/tooling gate passed after correcting one stale test
expectation for the new SDK and application debug-source remapping. A focused
eight-task run passed all five static checks, builder and compatibility tests,
and benchmark reporting checks. Initial failures and reruns are retained in
ignored `tmp/flatten-*` reports, not presented as a clean single-run result.

Verification
relocation checks passed 1,283 tooling unit tests, with the nine clean-checkout
admission modules excluded; no proof campaign was rerun. The root test runner
retains isolated targets, dependency seeds and structured reports.

The [PR benchmark guide](../../../docs/ci-benchmarks.md) specifies full Heavy16
and bounded crypto, compression and collection screens. Base and head use one
frozen PocketIC executable, identified by SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its version string is `pocket-ic-server 16.1.0`; the complete replica source/build
closure was not recorded and is not inferred from that version.
A [durable release asset](https://github.com/Neutrinomic/cdk-rsx-harness/releases/tag/benchmark-runtime-6a9a75ad)
preserves this existing executable for hosted CI. Dynamic dependencies come from
exact signed NixOS cache paths. The CI reporter compares validated logical work
before displaying cost deltas and handles incomplete or mismatched results
explicitly. Source relocation alone does not establish unchanged performance.

## Executed IC screens

All four selected lanes ran actual freshly built canisters: crypto produced
8 samples, compression 44 samples plus the complete default correctness gate,
and the Minima graph screen produced 55 operation rows and four population
records. The initially selected prepared-record ChaCha case rejected distinct
keys as designed; the screen now selects the existing fresh-key case. No
cryptographic implementation was changed to accommodate the screen.

Full Heavy16 passed its native auditor and source guards: 18,000 root workflows
plus 1,200 children, 594,000 steps, 202,800 attempts, 180,000 endpoint messages,
360,000 Wire items and 1,024 verified blocks. It recorded 91,511,933,178 complete
replicated instructions, 29,400 simulated milliseconds, p95 workflow latency
11,400 ms, fleet grown heap capacity 504,365,056 bytes and 2,434 physical calls.
The exact pilot Wasm SHA-256 was
`5249fa9ea4282c876201cace9e5dc8e51f5a898e201fc7897e3258d3758fa7d8`.

These are pipeline validation runs in a concurrently edited checkout, explicitly
marked dirty in their wrapper reports. They are not an exact-commit baseline or
a before/after performance qualification. The native Heavy16 source/output
guard passed; the broader Git source identity changed during unrelated authored
edits. The comparator refuses these dirty wrappers as commit comparisons.

After the pilot, RRT packaging was made to publish and pin a private generated
Wire runtime, matching the other lanes. A fresh publication using the leased
warm target passed its canonical unchanged-source guard; all nine codec tests
passed using that private runtime. Four ownership/refusal tests check runtime
selection alongside five existing host dependency tests. The reporting suite
passed 22 regression tests, and all three GitHub workflows passed actionlint.
