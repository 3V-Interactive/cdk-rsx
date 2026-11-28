# Wave 2 fixes and qualification

## PocketIC harness

Packaged Quickstart uses the shared short local server-state directory.
Results still go to the caller's chosen directory. An error during
instance creation reports the actual private state directory, recent
server stderr, and the original error. The host test checks the bounded
stderr tail, a single create attempt, the unchanged processing allowance,
and cleanup of the owned session directory.

All eight focused Node tests passed. With pinned PocketIC 16.1.0 a short
state directory created an instance, and a deliberate deep directory
surfaced the Unix socket path error and preserved the request-timeout
cause. Both owned state roots were empty afterwards. A separate packaged
Quickstart smoke used a 226-character results directory and its previously
frozen artifact, SHA-256
`af2065c1b56d6f4891c806638abe474011f0eee6aff8db1eb91df6485c373458`.
It preserved all 33 scores during KEEP and accepted fresh writes.
[Session helper](../../../../tests/pocketic/session.mjs) ·
[Prior reproduction](handling.md#pocketic-state-path)

## Minima graph cursors

Both `resume` methods now return `CursorError::Stale` for an identity,
revision, or vertex count mismatch before changing the cursor. Provider
and graph failures keep their cause in `CursorError::Storage`. The
underlying memory error and persisted cursor fields are unchanged. The
cursor source policy includes `algorithms.rs`, so its compiled
fingerprints change. An application supporting an installed predecessor
needs to qualify that source change through the normal KEEP gate.

Pinned native suites passed all 11 algorithm, two graph-contract, and
one physical-layout tests. A fresh wasm64 install of the dependency
explorer used an explicit typed match. It matched all 24 reference
distances, preserved the cursor after a no-op, refused it repeatedly
after a real graph change, and returned a new one-hop path. Its Wire
descriptor and generated TypeScript client were byte-identical to the
original wave's. The SDK snapshot used base
`56418572619ff59c7a4c921b1751b16d05dea311` plus the cursor changes.
The canonical builder captured 1,589 SDK source files with subset
digest `9071ea0db759ad2ed2d7ca286f2fd065e80dcf9203ed5aebc15e6e1af4322bee`
and 11 app files with digest
`52b72ab7dc64ebc277775bc5336271c7b287a44f3d9e198b6f0a20f6fa980fae`.
The runner verified 1,620 input and output hashes. Prepared Wasm
SHA-256 was `812b1d236056f73de48dfeb792d3e51b34013aaf7325c26f342589e30bcc5589`.
Source digests are over `<sha256> <bytes> <relative path>\n` records
sorted by path.
[Cursor implementation](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/src/graph/algorithms.rs) ·
[Explorer trial](xx12-component-dependency-explorer.md)

## Wire request diagnostics

The SDK's two decode paths share one cold trap helper. It reports IC Wire
allocation, node, and depth limits with fixed messages. Early byte admission,
decode limits, and the generic malformed-frame diagnostics stay in the
existing entry paths. The SDK uses the pinned IC Wire 0.34.0 error categories.
[Wasm request handlers](../../../../cdk-rsx/crates/cdk-rsx/src/wasm.rs)

The IC source review used local commit
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The
`rs/embedders/src/wasmtime_embedder/linker.rs` trap import charges for
trap bytes and `system_api.rs` turns it into `CalledTrap`. The execution
environment retains diagnostics and discards provisional application
state on a trap. Returned trap text can affect the charge on refused
calls. Source review and executable measurements are separate.

All seven maintained root-authoring lifecycle check groups passed on
wasm64 and wasm32, each with five canonical artifacts. Each suite
compared images within its own target profile. A valid in-cap request
hit allocation, node, and depth limits independently on three endpoints
with narrow budgets. A truncated update and malformed constructor
retained their generic traps. The byte-cap and domain refusals remained
distinct and the rejected updates preserved stored values. The populated
KEEP, catalog rejection, late rollback, and admitted owner conversion
checks also passed. The 13 native bounded codec tests passed.
[Installed probe](../../../../tests/canisters/root-authoring-probe/README.md) ·
[Native codec controls](../../../../cdk-rsx/crates/cdk-rsx-wire/tests/bounded_decode.rs)

This run used source from unified base
`56418572619ff59c7a4c921b1751b16d05dea311` with the two SDK
implementation edits and updated probe and session files. It used the
pinned `nightly-2026-10-15` compiler at
`7df81381d027710708209f36b98d11b1c88f8d2e`. Each artifact had
1,837 source paths and passed 1,857 input and output checks. The
1,589 SDK paths had subset digest
`3e3b8f8abe02439a6ba871c038b6d093d60b568a60f8da10753f44715e71dcd0`
using the sorted record scheme above. The lifecycle runner SHA-256
was `9e495fc0ecc48445c2b4c5054a0c5a88bf3cbd18f27d33f93daf3e0dfa9581dc`.

| Build features | Prepared wasm64 SHA-256 | Prepared wasm32 SHA-256 |
| --- | --- | --- |
| Defaults | `d6cdb395fac4cb82beabf89330aadc8b5c022a78b0dc510fc2ce16ac5deba572` | `bbfe50d28dfa855d8f395f904d60788fdd5d81d4558cc0e7cfc1661a3fdf5efb` |
| `v2` | `9893907215e8dc2a94819d3c6b700b2d6233825a0f7dad59e3249f9b1ec1fdf9` | `0aee1b75884d1508e448b0e5bb5dfe21204cda498cfd930765a689c0ca416eed` |
| `bad-policy` | `2f029d800d5fc4a0e3106a35d8b412bfdf66e5e9e34a9e471e58200f772b5aa8` | `5cbc7d697ee27d2a39ad8a483ad4164f3800c12aebb65aa447c579696c208b7f` |
| `v2,undeclared-source` | `6fe8d45c2e0ee55e45e8262881a61ef98d0e154616181e9c7c79bd65055e5764` | `c81c2f05c2d2bf59489842f3ff08943e9f07bc2f4334055f2794020df39e6548` |
| `v2,trap-after-save` | `8ba2c8759a4721c5665df36a3c3c84a05120eadf11bd45599aaaf8709cb8038a` | `51983c3b5bc930ac341410f2667dccec1965a6567fb047ee9341677029775a36` |

All installed checks in this report used the qualified PocketIC 16.1.0
executable with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

## Matched Heavy16

The runtime control used clean frozen baseline
`56418572619ff59c7a4c921b1751b16d05dea311` and a measurement-only
candidate `35d46d08baad5161f239726de14f394f5bfcefde`. Their SDK trees
were `693b4c89854bbdd94b365b7a4d92c468763bab36` and
`71a46efcf194b4f43b9fe37f09d34542affaca1c`. Both runs used the same
pre-edit host harness, so the harness diagnostic changes did not enter
the runtime comparison. The candidate's only two functional SDK file
changes are byte-identical to implementation commit
`6ca137c712a58227b9d514cc2bfbc06a61ba476d`.

| File | SHA-256 |
| --- | --- |
| `cdk-rsx/crates/cdk-rsx/src/wasm.rs` | `74a6164225a8e2ef2fcb68db0e5157febb781ba3925d1454e8fa213cc79259dd` |
| `cdk-rsx/crates/cdk-rsx-collections-minima/src/graph/algorithms.rs` | `380c06f226901bc2d1920563a5bed7478381994bedb5d91a4fba76e6e0b0507b` |

Each manifest captured 1,675 source files. The normalized records
matched outside those two files. Workload SHA-256 was
`1cd01553fbb8c96a689b6e554bc63560aea612a6e013c335e38d722aa03490d5`.
The generated Wire descriptor was byte-identical with SHA-256
`8d40f625d893d0eb001d9588f50a335d60803036590383062224617d696b4e84`.

| Artifact | Prepared wasm64 SHA-256 | Bytes |
| --- | --- | ---: |
| Baseline | `fb56d47755f56562cf3a8a13c8c4b09a51708a495f19239b632a016eab69e54e` | 2,396,631 |
| Candidate | `1c4b9bf59801b7f951a0310a589bb86a9a59ad7956e5630057ccc7a4f7572e34` | 2,396,889 |

Both runs completed 18,000 root and 1,200 child workflows, 594,000
workflow steps and 180,000 endpoint messages. Each audit checked
44,216 trace rows and 1,024 verified blocks. Neither run recorded an
ingress rejection or trap. All seven comparison metrics matched exactly.

| Metric | Each run |
| --- | ---: |
| Replicated instructions | 95,979,379,853 |
| Heap page instructions | 47,787,360,000 |
| Simulated completion | 28,800 ms |
| Workflow p95 | 11,400 ms |
| Wasm capacity after drain | 504,365,056 bytes |
| Stable capacity after drain | 0 bytes |
| Physical calls | 2,418 |

The measurement reports recorded source closure SHA-256
`6a3b5702cd571b2badb3514475033e74771b3ade44a8867fccbf9891c4667345`
for the baseline and
`cbbb044d0bc1af34c59c842bbf4cf148c97a90e6c00b86ef6df41ec852c42106`
for the candidate. To repeat the control, run the Heavy16 adapter for each
frozen source with the pinned executable, unique output and private Cargo
home, and `--history none`. Compare the two reports with the repository
comparator. The original comparison summary SHA-256 was
`a30aa5411763bc75d0d8e4b686cb52b1b12d21122a3e439adfc86327b4b0453f`.
[Benchmark runner](../../../../benches/ci/run.py) ·
[Comparison rules](../../../../docs/ci-benchmarks.md)
