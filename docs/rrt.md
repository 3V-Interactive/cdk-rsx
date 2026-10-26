# Reactor, Rechain and Takt

Newstack maintains three implementations of the orchestration workload. Place
the independent SDK product at `cdk-rsx/`; SDK source, canonical builders and
compiler stay there. Shared PocketIC support belongs to factory `tests/pocketic/`.

| Workspace | Purpose | Persistence |
| --- | --- | --- |
| [RRT](../rrt/README.md) | Native retained implementation and primary orchestration control | Nyxus through Store |
| [RRts](../rrts/README.md) | Hylix implementation of the same orchestration workload | Stable domain records/collections with retained kernel anchors |
| [HRRT](../hrrt/README.md) | Ordinary-heap experiment for studying runtime costs | No persistence or supported upgrade |

They are separate Cargo workspaces sharing SDK components where appropriate.
Use [conventions](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/convention.md) for memory/service authoring,
[engines](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/engines.md) for storage behavior and [upgrades](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/upgrades.md) for
admitted lifecycle boundaries.

## Libraries and application sources

| Library | Responsibility |
| --- | --- |
| Reactor | Durable ordered delivery, response addresses, fair shared scheduling, callback permits and timers |
| Rechain | Typed synchronous reducer dispatch, local history, transaction replay identities and certification |
| Takt | Workflow graphs, saved requests, event coordination, outcome uncertainty and logical/physical call accounting |
| Takt generator | JSON validation and typed Rust workflow generation with source maps |

RRT's [crates](../rrt/crates/) use the `cdk-rsx-*` names. RRts packages use
`cdk-rsx-rrts-*`, with dependency aliases retaining domain import names. HRRT
uses its own `hrrt-*` crates and ordinary Rust containers. Common payload bounds
and DCID helpers remain separate library concerns.

The [Fourcans application](../rrt/bench/fourcans/) owns the matched workflow
workload. Corresponding source lives under
[RRts Fourcans](../rrts/bench/fourcans/) and
[HRRT Fourcans](../hrrt/bench/fourcans/). Workflow JSON is the source; build scripts
invoke the generator. Do not hand-edit generated Rust. RRT also has
[Chat](../rrt/examples/chat/) and [basic Rechain](../rrt/examples/rechain-basic/)
examples; HRRT has a separate heap Chat port. RRts currently contains Fourcans
and its supporting libraries, rather than stable ports of every RRT example.

The maintained [Fourcans host harness](../rrt/bench/fourcans-rsx/) owns load,
exact-work checks, canonical block/certificate verification and trace handling.
The [Chat host harness](../rrt/bench/chat-rsx/) owns its workload and pinned
client. Generic PocketIC sessions and artifact verification belong to the
factory's [host tools](../tests/pocketic/). Select artifacts
explicitly when sharing workload harnesses across implementations.

Public application endpoints and internal messages use the shared Wire contracts.
Saved retry bytes and operation identities remain unchanged across transport
retries. A timeout does not cancel a physical call or authorize a replacement
effect. See [Wire](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/wire.md) and [status](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/status.md) for protocol and support limits.

## Hash contracts

Rechain blocks and transaction replay fingerprints use the optimized
[`blake3` 1.8.7 vendor](../crypto/algo/hash/vendor/blake3/) with `pure`, `zeroize`
and `wasm32_simd` enabled. Blocks advertise `blake3-parent-payload-v2` and hash
`b"rc" || parent-present-byte || optional-parent[32] || canonical-Wire-payload`.
Transaction identities use the `rechain:idempotency:blake3:v1` domain and keep
their framed caller, metadata and selected identity bytes.

The Takt generator uses the same BLAKE3 implementation for definition signatures,
preserving its `cdk-rsx-takt-definition-v1\0` domain, canonical JSON, original
state order and Rust bindings. RRT/RRts Fourcans semantic graph policies also use
BLAKE3 with their existing `cdk-rsx-semantic-source\0` frame. Generated code comes
from JSON through the generator; these fingerprints own no workflow schema.
Reactor hashes no application values and retains its exact saved transport bytes.

This fresh development contract resets application hash identities. Install fresh
canisters for the transition; no compatibility reader or memory migration is
provided. Retries within an installation still reuse their original bytes,
identities and deadlines. IC certified-tree hashing remains protocol-mandated
SHA-256. Management module hashes and source/artifact integrity receipts retain
their SHA-256 contracts. The host independently verifies block BLAKE3 using pinned
`@noble/hashes` 1.8.0 and reconstructs IC certificate trees with the IC agent.
The [qualification record](../research/experiments/2026-10-26-takt-reactor-blake3/qualification/README.md)
keeps source, native and actual IC evidence distinct.

## Composed certification

RRT Rechain owns the canister's certified root. An application that also certifies
HTTP responses registers its complete labeled subtree with
`cdk_rsx_rechain::ic::set_application_root`. For HTTP certification this subtree
already contains the `http_expr` label, which sorts before `rechain`. Rechain
publishes their fork as one root whenever either branch changes; applications
must not call `certified_data_set` independently.

`ic::application_witness` checks the supplied witness against the registered
application digest and adds the current pruned Rechain sibling. Tip certificates
add the pruned application sibling to their own witness. Both authenticate the
same root while preserving the existing labeled lookup paths. Updating the
application branch does not flush tips deferred by Rechain's adaptive publisher.

The application digest is a transient registration. Restore the durable public
snapshot and register its subtree after Rechain startup on init/restore, before
serving queries. Canisters without an application branch retain their Rechain
root alone. HTTP request bounds, response certification, cache policy and public
snapshot freshness belong to the application; composition grants no write or
financial authority.

This composition API is currently implemented in RRT; RRts and HRRT retain their
chain-only publishers.

## Physical delivery and acknowledgements

The RRT and RRts IC drivers report two independent values to `Host::finish`:
an optional decoded Reactor acknowledgement and `PhysicalDisposition`.
`ReplyReceived` includes replies rejected locally for byte size or ACK framing;
`NotDispatched` identifies cycle preflight or `call_perform` failure;
`DefiniteReject` identifies a genuine known reject response. Those events can
retire a host's delivery reservation without acknowledging a logical frame.
The existing transport finish path retains and retries any unacknowledged bytes.

`UnknownOrAbandoned` covers `SYS_UNKNOWN`, unclassified reject codes and guard
drop. It retains the conservative possible-late-delivery premise even though
the IC gives the caller at most one response callback. Callback completion is
not proof that an unknown request or callee effect cannot occur later.
`retires_delivery_debt` is a positive whitelist; business success, accepted
prefixes and financial idempotency still come from their own contracts.

The CDK distinguishes cleanup-generated `CallRejected` placeholders from
genuine rejection callbacks through `is_cleanup()`. Code/message matching must
not turn a trapped callback's synthetic error into a confirmed remote reject.
The existing guard/drop and fresh Store-frame boundaries remain in effect;
neither a view nor a memory guard crosses the awaited call. This metadata is
transient and does not change retained messages or their Wire format.

The separate HRRT heap experiment has its own IC adapter and does not expose
this RRT/RRts host contract. Source decisions and qualification scope belong in
the [dated physical-completion experiment](../research/experiments/2026-10-23-physical-completion/README.md).

## Build the selected implementation

Run from the newstack repository root with an exclusive Cargo target and a qualified
PocketIC executable:

```sh
source tools/env.sh
export POCKET_IC_BIN=/absolute/path/to/qualified/pocket-ic
python3 rrt/tools/build.py --app fourcans \
  --output rrt/tmp/fourcans-build \
  --target-dir "$CARGO_TARGET_DIR" --pocket-ic "$POCKET_IC_BIN"
```

[`rrt/tools/build.py`](../rrt/tools/build.py) accepts `fourcans`, `arena-probe`
and `callback-probe`. It delegates to the canonical SDK builder and packages
fresh Wire metadata, artifact/source receipts, the selected server and, for
Fourcans, a typed native block verifier. Other RRT examples and probes use
[`cdk-rsx/ver1/tools/build-app.py`](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/ver1/tools/build-app.py) directly; see
[building](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/building.md).

Use [`rrts/tools/build.py`](../rrts/tools/build.py) with the same Fourcans
arguments for Hylix. RRT/RRts output directories must be fresh; both produce
the `reactor_cell` artifact stem consumed by the shared harness.

HRRT uses [`hrrt/tools/build.py`](../hrrt/tools/build.py), which accepts `fourcans`
or `chat`. It preserves ordinary Wasm startup and adds generated Wire metadata;
its linker reserves the SDK executor's transient control gap, and the packaging
tool checks the actual stack, statics and heap placement before publication.
It uses no Store or retained `prepare` transform. The builder requires an explicit
leased target and artifacts beneath `rrt/tmp/hrrt`. Fourcans
also requires an existing `--block-verifier` executable from
[`rrt-fourcans-wire-verify`](../rrt/tests/fourcans-wire-verify/).
`codec-locality` is an explicit HRRT build feature; featureless builds use System
directly. Match the feature configuration recorded by any comparison.

## Test and qualify

From the newstack repository root, use the pinned environment and test the
relevant workspace:

```sh
source tools/env.sh
cargo test --manifest-path rrt/Cargo.toml --workspace --offline --locked
cargo test --manifest-path rrts/Cargo.toml --workspace --offline --locked
cargo test --manifest-path hrrt/Cargo.toml --workspace --offline --locked
cargo test --manifest-path hrrt/Cargo.toml -p hrrt-cdk --features codec-locality --offline --locked
```

Select a package with `-p` for focused work. HRRT's featureless tests cover System;
`codec-locality` covers its optional codec allocator. These are native checks,
separate from actual IC endpoint, rollback and KEEP behavior. The focused local
upgrade contract check is
`python3 rrt/tools/test-local-upgrade-contract.py --output rrt/tmp/local-contract-check`;
use a fresh output path.

Install the committed host dependency locks before using the workload packages:

```sh
npm ci --ignore-scripts --prefix rrt/bench/chat-rsx
npm ci --ignore-scripts --prefix rrt/bench/fourcans-rsx
npm --prefix rrt/bench/chat-rsx test
npm --prefix rrt/bench/fourcans-rsx test
```

These tests cover host logic and trace/accounting utilities. Their `correctness`
scripts require prepared artifacts. Fourcans uses Bun and Node; Chat uses Node.
Shared session and artifact helpers come from the factory's separately
pinned [PocketIC package](../tests/pocketic/); install it with
`npm ci --ignore-scripts --prefix tests/pocketic`.

Choose actual IC fixtures according to the changed boundary:

| Change | Fixture and runner |
| --- | --- |
| Native nested conversion and allocator rollback | [Arena probe](../rrt/tests/arena-probe/) with [`arena-lifecycle.mjs`](../rrt/tools/arena-lifecycle.mjs) |
| Callback traps and physical timer cancellation | [Callback probe](../rrt/tests/callback-probe/) with [`callback-safety.mjs`](../rrt/tools/callback-safety.mjs) and [`timer-cancellation.mjs`](../rrt/tools/timer-cancellation.mjs) |
| Explicit native RRT pending-local KEEP | [Pending-local probe](../rrt/tests/pending-local-probe/) with [`pending-local-lifecycle.mjs`](../rrt/tools/pending-local-lifecycle.mjs) |
| Composed RRT/RRts workload recovery | [`fourcans-lifecycle.mjs`](../rrt/tools/fourcans-lifecycle.mjs) |

Newstack runners take this repository root as `--source-root` and keep output
under `rrt/tmp`. Standalone SDK fixtures use the same factory root and keep output under
`tests/tmp`; see [factory testing](testing.md).

After a canonical Fourcans build, its lifecycle gate exercises
business work, drained KEEP, preserved history/replay state and fresh work:

```sh
node rrt/tools/fourcans-lifecycle.mjs \
  --source-root="$PWD" --artifact="$PWD/rrt/tmp/fourcans-build" \
  --output="$PWD/rrt/tmp/fourcans-lifecycle"
```

This gate also verifies that ordinary pending-work KEEP is rejected and the
original work can continue. Full business/transport drain remains the default.
Native RRT's explicitly opted-in, source-pinned local-work boundary is documented
in [upgrades](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/upgrades.md); it does not enable pending remote work or opt RRts in.
HRRT supports recovery within the running binary, but upgrades discard its heap
state and reinstall starts fresh. Rechain archives and the asynchronous Reader
are absent from these current ports.

Correctness, lifecycle and performance qualification answer separate questions.
Use [benchmark records](../research/benchmarks/README.md) for current recorded
results and artifact identities, [profiling](https://github.com/Neutrinomic/cdk-rsx/blob/33f54b62b46a6693ff6e193a752e052eaa124884/docs/profiling.md) for measurement rules,
and [experiments](../research/experiments/) for historical investigations.
