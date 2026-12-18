# Versioned SDK scenario contracts

A downstream app can identify which SDK sources it uses and which behavior the
SDK maintainers have exercised. The [v1 manifest](../../contracts/sdk.json)
names the exact producer tests, trust dependencies, bounds, preconditions,
guarantees and exclusions for each family. These are native scenario contracts.
They give no general permission to replace Rust calls with assumed results.
[Experimental contract stubbing](../composition.md) stays disabled.

## What apps can check

From the directory containing the extracted `tools/` and `contracts/` trees,
run the [checker](../../tools/sdk_contracts.py) with Python 3.11 or newer and
the app's locked, populated Cargo environment. Use the actual application
package manifest. For a virtual workspace, choose the member that builds the
canister. Use a fresh output directory.

```sh
python3 -B tools/sdk_contracts.py installed \
  --manifest-path "$app/Cargo.toml" --contract collections --contract rechain --contract store \
  --output "$app/target/contracts-check"
```

The checker follows the selected package's resolved dependency graph using
offline Cargo metadata. It compares package versions and implementation
digests with the issued manifest, including local SDK dependencies in the
reviewed package list. Changing a covered source, resolving two versions
of one covered package, or missing a required family fails the check. Omit
`--contract` to report every family present. The checker requires at least
one covered component.

Inspect `summary.json`. A `matched-source-only` entry covers the exact source
of each named producer. It makes no claim about transitive equivalence.
`partial-source-match` identifies an incomplete
family such as an app using just one engine. `not-applicable` lists absent
producer packages. Cargo rewrites manifests on publication. This comparison
covers `src/` implementation files, build scripts and native C inputs.
Cargo omits BLAKE3's `c/.gitignore`, which is excluded from that digest. The check does
not attest to compiled features, the normalized manifest, a Wasm artifact or
the caller's prerequisites. No prior result file is imported.

### Reviewed differences from the native workspace

The staged registry can resolve two upstream crates whose implementations
differ from the SDK workspace. The manifest pins each crates.io identity,
archive checksum, manifest and source digest separately. The checker verifies
the checksum in the app workspace's lockfile and hashes the resolved files.
The checkout variants must match their own source and manifest pins.

| Dependency | Upstream difference |
| --- | --- |
| `ic-certification` 3.2.0 | Hash trees use `sha2` and omit the SDK crypto backend vectors. |
| `lz4_flex` 0.14.0 | The safe-encode loop omits the SDK SIMD match helper. Chat resolves this dependency with `release-tripwire`. |

When present in the selected graph, these upstream packages receive
`reviewed-upstream-non-importable`. The report lists each reason under
`dependencyDifferences`. Neither alternate can satisfy a required producer.
The installed report always sets `importable` to false. It can identify
matching producer sources even when dependency behavior remains unproved.

## What the producers exercise

| Family | Selected behavior | Key boundary |
| --- | --- | --- |
| Call adapter | Paused refusal, callback count and preservation of explicit cleanup origin | No System API dispatch |
| Executor | Cancelling a protected waiter under recovery and retaining other callback contexts | One native query and one update |
| Store | Conflicting loans, ordered decisions, refusal and late write failure | Single record or three private Nyxus and Hylix owners in one frame |
| Reactor | Lost acknowledgement, shorter retransmission and saved reply bytes | Retained identities on one stream |
| Takt | Logical timeout, physical exit, retry identity, uncertainty, expiry before launch, unsavable requests and oversized results | Idempotent remote fixture and bounded Local tasks with at most two observed attempts |
| Wire | Budget and trailing-byte rejection | Three exact vectors |
| Rechain | Preparation before commits, rejection, full history, receipt expiry and pruning on reopen | Two cell reducers or one bounded replay table |
| Collections | Nyxus Map and Set, serialization after split and append, principal keys | Native standard library and pinned allocator |
| Memory engines | Nyxus growth, Hylix error and panic behavior, Minima ownership and reuse | Selected sizes and native providers |

The [Local recovery scenarios](../../../cdk-rsx/crates/cdk-rsx-takt/tests/engine.rs)
force both a success and an error over the configured size limit. They check
the current continuation on a retry, an ordered branch join, a terminal
task and an explicit refusal. The fixtures count handler invocations
separately from workflow status. A real application must authenticate
the evidence and check the recovered payload against its successor.

The engine scenarios also check expiry before launch and oversized
immediate remote replies. Expiry frees admission. An oversized immediate
reply requires explicit resolution because preparation already ran.
The SDK's separate [admission test](../../../cdk-rsx/crates/cdk-rsx-takt/tests/admission.rs)
checks an unsavable request with one pending slot. It fails before launch
and both engines can accept subsequent work. The CLI's `takt` scenario
runs the engine tests only.

The [Store reducer scenarios](../../../cdk-rsx/crates/cdk-rsx-store/tests/reducers.rs)
prepare a nested tuple under a read scope and discard it. In a write scope,
an early refusal takes precedence over a later busy owner. The next valid
dispatch updates all three values. A separate test keeps the last owner
readable through commit. The trace shows two writes followed by a panic.
The native test discards the failed instance. It cannot establish IC rollback.
The [bounded Kani proof](rechain-pure.md) checks refusal order and plan
binding with modeled loans.

The [paused consumer](../../contracts/paused_consumer.rs) is a real separate
crate built against the checked SDK. It uses only the bounded-wait clause of
the call adapter. Its test starts drained, enumerates both dispatch switch
values and verifies the unpaused branch declines the claim. On the paused
branch it checks the actual switch and zero pending callbacks, constructs
the fixed principal and method, then polls once without yielding. The result
must be the clean `DispatchPaused` rejection with no immediate retry and no
callback added. It receives no claim about the cleanup origin cases. A
different method, target, caller environment or outstanding callback count
needs its own evidence.

The [collections consumer](../../contracts/collections_consumer.rs) builds a
private owner with a Nyxus `Map<Principal, u64>` and `Set<Principal>`.
The test can see the public point operations and sizes. An independent array
predicts each return value and the entire observable poststate. It checks all
32 keys after every operation, including the other collection. Two controls
alter a balance or move a membership without changing the sizes.

Four principal keys vary. For each of two layouts, a fresh descending build
with zero or 28 fixed neighbors, the test enumerates every map of four keys
with values absent, zero, one or `u64::MAX`. Each key receives every value or
a removal. A separate set check enumerates every membership combination and
both operations on each key. The 8,192 map steps and 256 set steps cover this
domain only. The other collection has just the fixed neighbors. The test
trusts the native standard library and successful allocation. Tree shape
after arbitrary edits, custom ordering, other engines and Wasm remain open.

Rechain's [native tests](../../../cdk-rsx/crates/cdk-rsx-rechain/src/tests.rs)
exercise two prepares followed by two commits and the listener. They also
check rejection by the second reducer and rejection at the recording limit.
Both rely on well-behaved prepare methods. The generic `Access` view prevents
direct writes via that memory binding. A concrete `Scope` view can write.
The caller still has to show that preparation is read-only, that commit
installs the validated plan and that other writers preserve its invariant.

The [private transition adapter](../../../cdk-rsx/crates/cdk-rsx-rechain/README.md#keep-the-decision-separate-from-the-write)
passes a reference to the real owner data and the action to the decision.
Five [native cases](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reducer/tests.rs)
check recording and rejection, overlapping loans and wrong chains, two
Nyxus rows with a third untouched row, mixed owners, native reverse range
search and retention of the prepared write function. The
[bounded plan proof](rechain-pure.md) models the Store loans with
`RefCell`. Noncapturing functions can still use global state. Custom
wrappers, listeners, transform semantics and unrelated writers remain caller
obligations. Use the [installed owner profile](installed-apps.md#check-a-private-owner)
to check a projected application schedule and [collection laws](owner-collections.md)
for independent logical reasoning.

No scenario enables a general consumer import. An app needing
stronger claims must provide a source-linked producer with adequate coverage
and discharge every caller precondition under the same model and target.
See the [downstream handoff rules](../foundation.md#what-a-downstream-proof-may-consume).
The separate [induction check](delivery-induction.md) concerns a TLA+ design.
It cannot turn a native scenario into an arbitrary-history Rust theorem.

## Recheck in a matching repository checkout

From the repository root, use a provisioned compiler and a private Cargo home
with the locked dependencies already cached. The checker creates an isolated
target and removes the build tree after the run. Supply a fresh output path.
The first two commands run without a compiler.

```sh
python3 -B tests/verification/run.py test_sdk_contracts
python3 -B verification/tools/sdk_contracts.py audit
export RUSTUP_AUTO_INSTALL=0
source tools/env.sh
python3 -B verification/tools/sdk_contracts.py check \
  --output verification/tmp/sdk-contracts-check
```

Select `--contract collections` for just its producer and consumer. Selection
is repeatable. Other families get the status `not-selected`. A complete run
requires 41 named SDK tests across eleven packages and two separate callers.
The runner accepts only exact passing test names and counts. A changed source
or tool, zero tests, ignored cases, build failure or failed caller prevents a
success summary. Local logs and summaries are disposable evidence.

## Source and release identity

The manifest binds the native host triple and both Rust and Cargo commits.
`sdkSha256` covers the selected locked dependency closure, the relevant SDK
workspace and test configuration, environment scripts, crate manifests and
implementations, selected external test fixtures, and both caller sources.
The CLI and Takt generator have independent identities. Their sources are
outside these runtime contracts. The checker verifies the reviewed manifest
digest and rechecks the producer inputs after execution.

When changing a contract, review its cases and the [excluded claims](../../contracts/sdk.json)
alongside the implementation. Recompute the package pins and `sdkSha256`
using `identities`, review the diff, update the checker's manifest digest and
rerun every selected producer and consumer. Distribute `contracts/sdk.json`,
`contracts/paused_consumer.rs`, `contracts/collections_consumer.rs` and
`tools/sdk_contracts.py` from the same
revision. Only the matching repository checkout supports producer execution.
