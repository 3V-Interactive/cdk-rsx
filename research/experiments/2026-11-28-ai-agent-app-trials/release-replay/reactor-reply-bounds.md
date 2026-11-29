# Reactor reply bounds at the callback boundary

Reactor already bounds a decoded IC Wire ACK to 1,024 bytes and a
self-continuation response to 64 bytes. The send path now applies those
same limits to the successful callback before copying the reply into Wasm
memory. The explicit Tripwire ACK path still uses its smaller inline buffer.
[Reactor limits](../../../../cdk-rsx/crates/cdk-rsx-reactor/src/wire.rs) ·
[Call sites](../../../../cdk-rsx/crates/cdk-rsx-reactor/src/ic.rs)

The SDK maps a successful callback over its cap to `ResponseLimitExceeded`.
Reactor maps that outcome to `ReplyReceived` without a usable ACK, the same
disposition as a successful callback with malformed ACK bytes. That retires
the physical delivery reservation and leaves the original saved bytes eligible
for retry. A rejected continuation response ends the current pump and retains
the ordinary refresh and wake path.
[Callback reader](../../../../cdk-rsx/crates/cdk-rsx/src/call.rs) ·
[Callback recovery fixture](../../../../tests/pocketic/callback-safety.mjs)

The IC System API exposes the successful reply as the argument of its reply
callback. At the IC source revision cited by PocketIC 16.1.0,
`e9e42a6dd74acb9049017863e944cd5799be5b2b`, the size function reads the
incoming payload length and the distinct copy function writes a checked
payload slice into the Wasm heap. The SDK's cap suppresses that heap copy.
The replica has already received the reply when the callback runs.
[IC method argument semantics](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#method-arguments) ·
[IC callback size and copy source](https://github.com/dfinity/ic/blob/e9e42a6dd74acb9049017863e944cd5799be5b2b/rs/embedders/src/wasmtime_embedder/system_api.rs#L2449-L2534)

The installed checks and Heavy16 measurements use the pinned PocketIC 16.1.0
executable with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The source review and this binary pin are separate evidence.

## Focused checks

The reactor crate selection passed 57 unit tests, one integration-style Rust
test, four doctests, and the installed wake-recovery task. The explicit
Tripwire unit selection passed 79 tests, including its inline ACK capacity
checks. The test and benchmark checkouts were individually frozen at
`6eba2e7961504d57ed7796cd7815be01f9abbb7f`, SDK tree
`325fc94eacb63dd97b37b53434d4c4e546ba176f`, and received only the Reactor
change. The binary Git diff SHA-256 was
`76d0e2d0b5b11aacf03150705178c92ce129191ad60e3824ea6721718ae7fa05`.

The existing callback-safety runner passed all 15 checks with the fresh
wasm64 wake-recovery probe. It verified 1,905 files and exercised a real
1,025-byte reply. The sender reported `ReplyReceived`, released the permit,
retained the exact outgoing bytes, and retried once using the same bytes.
The receiver recorded one delivery. The same run covered malformed ACK,
trap cleanup, KEEP refusal with outstanding work, and a drained KEEP.
The installed Wasm SHA-256 was
`e903f9c2187be96e0fb26eff96b68eb8206020cec9d8ea22e170c4fe568f2d36`.
[Fixture](../../../../tests/canisters/rrt-callback-probe/README.md)

## Matched Heavy16

Run `benches/ci/run.py --suite heavy16 --history none` with the pinned
nightly and PocketIC, using default IC Wire on wasm64. Build and measure
the base from a frozen checkout with a private Cargo cache and target.
Apply the recorded Reactor diff to the same snapshot for the candidate
and give the adapter a fresh artifact and result directory. Both reports
describe the exact source checked during that run.
[Heavy16 adapter](../../../../docs/ci-benchmarks.md#reproduce-locally)

The canonical manifests record identical target, feature, profile, and Rust
flags. Exactly one of 1,692 inputs differs, `cdk-rsx-reactor/src/ic.rs`.
Both descriptors have SHA-256
`6d55636425a459c51fe4be8817e99cbe8ed7b1f642b409200febf4bdb44ced5e`.
The compiler is `nightly-2026-10-15`, rustc commit
`7df81381d027710708209f36b98d11b1c88f8d2e`.

| Artifact SHA-256 | Control | Callback bounds |
| --- | --- | --- |
| Exact source archive | `52935787c4206482194ef8712e17c8a5040aec4d08e2f2db7b5df503d4aea6da` | `a5e4cbf86534b6706608de760716566f6475a7b93dd028a635d3514d1253eef0` |
| Prepared Wasm | `3dae1a8fe238cee8a9a7af45669272a3b9f573620160e7f7c492be29b866bb62` | `72d54cba88a1a2f3a414095a396e4d48994213cf9ea4aa123bbb388dc17ff1ea` |

Both audits passed with 44,216 trace rows over 48 rounds and equal exact
work. The maintained comparator passed with zero warnings. Its report
SHA-256 was `6b42fd10d528d3ad4ea4e887f53c50fc4e7b0445783ce1a5987813cfeb55d6c7`.
The workload SHA-256 was
`0a44fe81991a46b19d198eac6a3d359f077379f2db4cb68a2c1d126c00446a27`.

| Audited metric | Control | Callback bounds |
| --- | ---: | ---: |
| Completed steps / workflows | 594,000 / 19,200 | 594,000 / 19,200 |
| Physical calls | 2,418 | 2,418 |
| Replicated instructions | 96,001,752,503 | 96,002,430,549 |
| Page-access instructions | 47,787,360,000 | 47,787,360,000 |
| Simulated elapsed time | 28,800 ms | 28,800 ms |
| Workflow latency p50 / p95 / maximum | 4,800 / 11,400 / 18,600 ms | 4,800 / 11,400 / 18,600 ms |
| Wasm / stable memory capacity | 504,365,056 / 0 bytes | 504,365,056 / 0 bytes |
| Prepared Wasm size | 2,409,977 bytes | 2,410,047 bytes |

The measured callback change added 0.0007063% replicated instructions and
70 bytes of prepared Wasm. The exact candidate is the base commit plus the
recorded Reactor diff.
