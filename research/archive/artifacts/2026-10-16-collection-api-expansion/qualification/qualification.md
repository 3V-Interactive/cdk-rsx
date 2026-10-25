# Collection API expansion qualification

**Passed on 16 October 2026.** Expanded Map/Set mutations, navigation and bulk
operations, scoped Rust iterators, and the non-map collection APIs passed the
native, compile-contract and actual PocketIC checks below. Shop uses fused Map
editing and Workflow uses ordinary iterator adapters through scoped views.
The collection-independent Store boundary and the root-owned memory model remain
unchanged. No storage failure required a workaround or a change after this freeze.

| Check | Result |
| --- | --- |
| Workspace, all features | 602 passed; three ignored documentation examples |
| Shop V1 | Four passed |
| Store without derive | 131 passed |
| Collections without derive | 187 passed |
| Actual-build static contracts | 86 invalid programs rejected; five valid controls built |
| Wasm64 authoring contracts | Three invalid programs rejected; one valid control built |
| Formatting and crate/dependency policy | Passed |
| Four application canisters plus async fixture | Ten freshly built Wasms passed installation, calls and upgrades |
| Low-level Store/IC qualification | Three freshly built Wasms passed, including DTS and mixed-memory rollback |

The **924 native executions overlap** across feature configurations. The external
collection's five native tests and query-mutation compile-fail doctest are included
in the workspace count. It was not separately deployed as a canister. The 13
actual IC artifacts are the existing application and qualification canisters;
the broader collection-operation benchmark matrix has separate evidence.

## Source and execution provenance

[Source manifest](source.json) and [source archive](source.tar.gz) identify
**292** source, configuration, tool, harness and example-documentation inputs.
Every hash matched before the builds and after execution. Both Wasm build scripts
required identical **281-input** before/after source manifests, including embedded
crate READMEs. The frozen source contains the complete split collection-view
modules, new raw operation modules, new tests, changed consumers and compile-fail
fixtures. Benchmark-only source is qualified by its own cohort.

[Execution provenance](execution-provenance.json) records both exact executed
native runners, PocketIC 16.0.0, logs/reports, the prepared-Wasm archives and
**51** individual artifact/metadata/toolchain hashes. The
[app report](apps-report.json) and [IC report](ic-report.json) verify source and
artifact hashes before execution and before reporting. Their embedded harness
hashes match the frozen harness source. [Native counts](native-summary.json) are
derived from the complete test logs rather than estimated from source annotations.

Builds used repository-pinned `nightly-2026-10-15`, edition 2024, wasm64,
SIMD128 and the Rust Wasm transformer. `CARGO_INCREMENTAL=0` limited cache growth.
[Cache cleanup](cache-cleanup.json) records removal of 269 confirmed obsolete
generated Store test-output directories, reclaiming 4,872,495,104 bytes before
the builds. Current binaries, previous evidence and all research archives were
preserved.

## Collection behavior and ownership

Map mutation tests compare 2,400 operations over 1,200 entries with `BTreeMap`,
exercise reopen and both placements, and grow/shrink variable values through
4,096 bytes. Compare-equal reference-bearing keys and values preserve exact edge
multiplicities. A rejected pure edit closure leaves the map and its revision
unchanged. Set endpoint operations use the same storage engine.

Navigation tests cover 10,003 entries, reverse traversal, deletion/merging,
reopen, bound combinations and variable payload windows. Key-only navigation
retains its decoder-free path. Existing window and malformed-later-leaf tests
continue to pass. Scoped query iteration uses sealed immutable authority;
mutation-capable cursors still check revision validity between steps.

Bulk tests cover bounded clear/retain, progress when no item is removed, source-key
continuations, streaming construction without `Clone`, copying/filtering and
bounded transformations. A reference-bearing fixture copies, retains and clears
nested attachments in both placements, reopening between phases. Set algebra
matches an ordered reference model, and bounded algebra rejects a destination
that aliases an input. Scoped copying from a stable child below a retained root
preserves source placement and attachment ownership.

Scoped `Iterator<Item = Result<T>>` adapters release the temporary Store borrow
before caller code runs. Tests mutate the source from a predicate and an ordinary
Rust `map` adapter: the next cursor step reports `StaleCursor`, then the iterator
is exhausted. Fallible adapters compose with standard `collect`, and new scoped
sequence tests cover boundaries, invalidation and Blob seek/read. Existing
separate immutable authority and scope-lifetime tests remain active.

Non-map tests cover Cell replacement with reference accounting, AppendLog
seek-once chunk traversal and strict retained absolute bounds, and NodeStore
entry/ID cursors. ID-only traversal skips value decoding. Deque, HistoryRing,
AppendLog and Blob scoped views exercise their new sequence interfaces. Existing
spatial, private-pool, exact retirement, mixed-object, nested-upgrade and custom
collection suites passed unchanged alongside these new operations.

These checks establish tested behavior, not a proof that arbitrary handwritten
codecs or collection implementations are truthful. Bounded bulk APIs bound items
examined; the cost of an individual user callback/value remains the caller's
responsibility. Ordinary unbounded transforms still perform whole-collection
work when requested.

## Compile-time authority and dependency boundaries

The five added invalid programs reject escaping `SequenceIter` and `NodeIds`
from read/update scopes, including update/future capture, and reject combining
Set views from nested updates on two distinct Stores with otherwise identical
root and backend types. The cross-Store operation fails through its scoped
lifetime constraints; no runtime identity workaround was added.

The remaining invalid/valid controls continue to exercise query mutation,
borrowed reader/writer escape, map/view scope escape, contracts and codec bounds,
root versions, bindings and generic conversion. These scripts perform actual
compilation, including otherwise unused invalid declarations.

The source-policy check and [Cargo metadata](cargo-metadata.json) preserve the
transitive normal/build dependency boundary: Store and the six SDK/runtime
packages do not depend on built-in Collections. The external collection example
depends only on Store. Removed collection reexports and old import paths remain
rejected. Format 8 and object ABI 2 remain current; no compatibility reader,
runtime plugin registry or local undo journal was introduced.

## Actual IC execution

Quickstart, Shop, Workflow and World passed real Candid calls, controller guards,
root-bound service access and changed-binary upgrades. Shop's V2 feature edit
executes the new fused mutation path after its V1-to-V2 conversion; V1 rejects
that unsupported operation without changing state.
Workflow's recent-history endpoint executes scoped Rust iterator adapters and
preserves its history across replacement. Generated Candid metadata matches the
final exports; all default Wasms contain actual SIMD operators.

The async fixture passed cross-subnet calls, competing ingress, rejection,
**64 callback-trap recovery cycles**, the pending-call upgrade gate and
stopped/drained upgrade with timer reconstruction. The memory subsystem does
not take over the executor.

The low-level suite passed nested conversion of 32 mixed-placement children with
a shared alias, bounded reopening across binary replacement, old-handle rejection
and omitted-descendant cleanup. One installed conversion used
**4,104,318,543 instructions over three scheduler rounds**. An update waited for
V2 while a query saw the old snapshot. A separate late failure restored both
backing images and the old executable; cleanup finished before successful calls
resumed. This remains subject to finite installation and memory limits.

The mixed-object/pool fixture grew/shrank an inline dynamic tail through lengths
1, 32768, 0, 4097 and 17, replaced duplicate child references and moved the last
old attachment within one scope. Each placement held 768 Deque entries; mutation
removed/refilled 512 and checked every resulting value. A late trap restored the
entire exposed retained Store extent (**1,077,248 bytes**) and complete stable
image (**1,114,112 bytes**) byte-for-byte. The retained comparison excludes the
platform anchor, transient runtime and spare Wasm capacity. A successful retry
and changed-binary keep upgrade preserved the graph, followed by another mutation.
The IC provides rollback.

The controlled 1,024-child lookup remained **1,391,322 sampled instructions**
with 0, 1,024 or 8,192 pending retirements and after upgrade/reclamation. Store
opening remained **241,526**. These checks reject a global startup/backlog scan
on this path; they do not measure complete message cost. Sparse retained and
stable addresses above 4 GiB survived upgrade and trap rollback, without claiming
fully populated multi-GiB coverage.

## Reproduction and limits

From `ver1/`, source `tools/env.sh`, set `CARGO_INCREMENTAL=0`, and run:

```sh
cargo fmt --all -- --check
python3 tools/check-rsx.py
cargo test --workspace --all-features --no-fail-fast
cargo test -p shop-canister --no-default-features
cargo test -p cdk-rsx-store --no-default-features
cargo test -p cdk-rsx-collections --no-default-features
python3 tools/check-codec-contracts.py
python3 tools/check-wasm-contracts.py
./tools/wasm-retain/build-apps.sh
./tools/wasm-retain/build.sh
cargo build --manifest-path tests/apps/Cargo.toml --release
cargo build --manifest-path tests/ic/Cargo.toml --release
```

This run archived and executed those exact native runners with `POCKET_IC_BIN`
pointing to PocketIC 16.0.0. `freeze.py verify` verifies compiled input hashes;
`provenance.py` verifies archived/live sources, report/build guards and artifacts
before generating the execution manifest. Run it only after both actual reports
exist. The scripts retain their logs and exact artifacts in this directory.

The performance matrix has separately frozen source, workload and artifact
provenance. Correctness qualification does not establish that every operation is
faster, nor that every new raw/scoped operation appears in these 13 application
Wasms. Native operation tests and the separate benchmark canisters cover the
broader API surface. Earlier qualification archives remain evidence for their
own sources and are not added to the totals above.
