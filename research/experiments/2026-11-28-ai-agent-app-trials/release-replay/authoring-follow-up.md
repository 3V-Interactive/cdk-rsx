# Release authoring follow-up

Wave 5 exposed a fixed-payload client recipe that failed at runtime, a build
failure that omitted the changed path, gaps in runnable startup examples,
and two different pinned Rust reflection failures. This follow-up used the
existing Rechain and Chat fixtures, extended Quickstart, and added a small
typed-root Hylix example adapted from the Hylix lifecycle probe.
[Wave 5 findings](../wave-5/overview.md#what-the-next-skill-revision-needs)

## Rechain payload verification

The guide now shows the one-slot extension tuple for fixed Rust payloads
written by `block::encode`. A directly evolving payload can use its named
root schema. The installed V1/V2 regression reads actual Rust-written fixed
envelopes and original and current evolving bodies. It decodes and re-encodes
each through the generated JavaScript runtime and compares the entire byte
sequence. The six installed checks passed, including certified-tip and Reader
replay checks. A direct fixed named reference still failed in a separate
generated-codec control.
[Rechain guide](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md) ·
[Installed regression](../../../../tests/pocketic/rechain-evolution.mjs)

The installed regression used a Git-free source export of unified revision
`bdda7f978289761e6ddf89f31bc12f83fbace3bf` with the recipe, test and probe
documentation edits applied. Both artifact builders recorded source closure
SHA-256 `b57f56dae3c48493958d0292ee45b601ba6d9d413f5f787af60ff47bf009f183`.
Prepared V1 and V2 Wasm SHA-256 values were
`8d7f3ddd3978d5e74e94f54a3281cf42b978c973caee1a709e8cbcd7979f6744` and
`49dbcee0d90d3d8fcf421cdc22ef7f87c9776f24ae71d344a941bf3ed2d6fb3e`.

## Build diagnostics

The builder kept the full before-and-after snapshot check and now identifies
the first differing path as added, removed, or changed. The tests exercise
a generated log, an explicitly declared input that disappears, and a changed
manifest. Failed builds leave the completion marker absent and preserve the
last prepared artifact. In a live Quickstart attempt, an edit to
`docs/consumer.md` during preparation produced the new path-specific error;
the isolated replay completed. The consumer commands put mutable logs,
artifacts, and Cargo caches beside the application source.

All 61 builder and nine builder-concurrency tests passed. The four release
tool tests and all four skill validations passed.
[Consumer build command](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-quickstart)

## Compiler findings

The named-const `AliasConst` ICE reproduces with a standalone `#![no_std]`
Rust source on native x86-64 and wasm64. The minimal case calls `.generics()`
on a reflected const-generic field. An equivalent literal builds, and a
deferred associated-const version shows why a check-only build can pass.
The earlier native duplicate drop-glue failure was reproduced separately;
its transparent named-key control compiles. Store and Ashroot authoring now
show both workarounds where authors declare their retained types. All checks
used the existing pinned compiler.
[Const reflection reduction](named-const-reflection.md) ·
[Native drop-glue reduction](../wave-2/codegen-reduction.md)

## Clean release replay

The package stage used unified commit `51cc12f498c19a47fae4dd7586424fb5247977bd`
and SDK tree `749ff7063fbe6a9518053633ca2c1ee569d759a0`. It verified 31 SDK
archives. The tools archive SHA-256 was
`a61a6fb28db96da6e345bde217ea498b85b5b4a1e4caebf873c4b3cb4444da22`.
All 1,687 paths in `SDK-SOURCE.json` matched their hashes. The SDK source
manifest SHA-256 was
`3b26b5e2504db476ea7cc4f8a29c0d8d95a653c957885731f8366f2b3d4a43b7`, and
the package-stage receipt SHA-256 was
`a2559db8b054db6c5fedec3b3e2285484d31d4f86e21b207a417adaa2f77ae95`.

Each app was copied from the extracted tools bundle into a Git-free
directory and built from an offline staged registry with `--locked`. The
resolved Cargo paths and lock checksums matched the crate archives. The
runs used canonical wasm64 builds, Rust `nightly-2026-10-15` at
`7df81381d027710708209f36b98d11b1c88f8d2e`, Node 24.22.3, and PocketIC
16.1.0 with executable SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
All four skills installed project-locally from the bundle without Git, and
their instruction bodies matched the resolved facade archive.

| Example | Resolved SDK crates | Installed result |
| --- | ---: | --- |
| Quickstart | 23 | The construction value `[[1n, 23]]` seeded a score. All 34 scores survived KEEP and fresh writes passed. [Runner](../../../../tests/pocketic/packaged-quickstart.mjs) |
| Hylix Quickstart | 21 | The populated stable image remained byte-identical across KEEP. An authorized write succeeded after reopening. [Runner](../../../../tests/pocketic/hylix-quickstart/run.mjs) |
| Chat | 30 | Two canisters used Reactor for delivery. The sender guard and pending-work KEEP refusal passed, and a drained KEEP retained message history and workflow results. A second send passed. [Runner](../../../../tests/pocketic/rrt-chat/run.mjs) |

| Example | Consumer Cargo lock SHA-256 | Prepared Wasm SHA-256 |
| --- | --- | --- |
| Quickstart | `d4673926ee1432b9fae933c6171182f132dec9e828d2cbd093dc17567e7cb0e7` | `d747666ffab5e9781b269466ce011844f56e8c3a3c166b2c6be74cdd6ccca099` |
| Hylix Quickstart | `25aab32aed838b91e841e475ffc5c15f8fd89a8846a246572ded21563539c283` | `7fc065e8217cf5c667873190f238c65f1faebcaa277ea021854833c29947dad6` |
| Chat | `1c707184691863b1cbfae1d03e8cf373c03327b7f91634c41c8dca98b97db440` | `f2c2948414b4eed560f358e48326b8848886070b718ce4e00cedc979af59a2d2` |

Chat composes Rechain reducers and retains messages in its application
owner. The installed Rechain regression above covers the separate certified
record contract. The consumer guide describes Chat as a reducer example.
The three-app SDK lifecycle suite also passed with the new Quickstart
constructor and the existing Shop and Async fixtures.
[Runnable examples](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#runnable-examples)
