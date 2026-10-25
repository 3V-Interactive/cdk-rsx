# Collection crate split qualification

**Passed on 16 October 2026.** The final source separates `cdk-rsx-store` from
`cdk-rsx-collections`, including scoped projections and generic collection
conversion. The independently compiled example collection depends only on Store.
The complete native, compile-contract and actual PocketIC checks below use the
final source, including the cleanup of a V1-only unused fixture import.

| Check | Result |
| --- | --- |
| Workspace, all features | 565 passed; three ignored documentation examples |
| Shop V1 | Four passed |
| Store without derive | 131 passed |
| Collections without derive | 156 passed |
| Actual-build static contracts | 81 invalid programs rejected; five valid controls passed |
| Wasm64 authoring contracts | Three invalid programs rejected; one valid control compiled |
| Formatting and crate/dependency policy | Passed |
| Four app canisters plus async fixture | Ten freshly built Wasms passed installation, calls and upgrades |
| Low-level Store/IC qualification | Three freshly built Wasms passed, including DTS and mixed-memory rollback |

The **856 native executions overlap** across feature configurations. The external
collection's five native tests and query-mutation compile-fail doctest are included
in the workspace count. It was not separately deployed as a canister; the 13
actual IC artifacts are the existing application and qualification canisters.

## Provenance

[Source manifest](source.json) and its local archive identify **274** source,
configuration, tool, harness and example-documentation inputs. Every hash still
matched after execution. The two Wasm builds independently required identical
before/after manifests containing **263** shared inputs each, including the three
README files embedded through `include_str!`. All sources for the new collections
crate and custom-collection example are covered.

[Execution provenance](execution-provenance.json) records the exact two executed
native runners, PocketIC 16.0.0, all logs/reports, the two prepared-Wasm archives
and **51** individual artifact/metadata/toolchain hashes. The
[app report](apps-report.json) and [IC report](ic-report.json) check source and
artifact hashes before execution and before writing their reports. Native totals
are independently summarized in [native-summary.json](native-summary.json).

`pre-import-cleanup/` preserves the earlier successful checks, freeze and prepared
artifacts. Its only subsequent source delta moved `UpgradeCollections` inside the
existing V2 fixture module, removing the unused V1 import without suppression.
All checks and builds were rerun on the final source. No PocketIC execution or
additional native count from that earlier attempt is included above.

Builds used the repository-pinned `nightly-2026-10-15`, edition 2024, wasm64,
SIMD128 and the Rust Wasm transformer. `CARGO_INCREMENTAL=0` limited local cache
growth. Only obsolete generated cache/output directories were removed; archived
source, Wasms, benchmark data and execution evidence were preserved.

## Crate and access boundaries

The source-policy check traverses Cargo's transitive normal/build dependency
graph. Store and the six SDK/runtime packages have no dependency on the built-in
collections. The external example depends on Store and has no built-in collection
dependency. Removed `cdk_rsx_store::collections` paths and Store collection
reexports are rejected in active source. [Cargo metadata](cargo-metadata.json)
records the graph used by this source configuration.

All 39 moved integration suites preserve their 258 existing test names and 1,650
assertion/panic macro occurrences. Existing tests continue to cover exact root
versions, nested conversion and reopen, source/target alias compatibility,
reference multiplicities, move/reattach, retirement, mixed-object updates, private
pools, cursor invalidation and both memory placements. Store's independent
configuration also exercises its own object, module and allocator machinery.

New capability tests establish that queries can acquire immutable authority while
updates cannot, including after mutation. Compile-fail tests reject writing
through generic read access and allowing borrowed readers/writers to escape.
Existing tests retain rejection of view/cursor escape, mutation through queries
and scopes crossing suspension. No new runtime plugin registry, journal or
unchecked immutable flag is introduced.

Generic conversion contracts force actual compilation of invalid Source, Target,
Cursor, Old and New codec declarations and cursors exceeding the continuation
capacity. Alias-trie tests exercise 1,024 identities, replacement and reopen, the
complete Store/slot/serial key, every key bit, malformed branches and exact
retirement accounting. These are trusted collection implementation APIs; tests
do not prove arbitrary handwritten codecs or adapters truthful.

## Independent collection example

`ver1/examples/custom-collections` implements a linked Stack with its own metadata,
checked block links and reference accounting using public Store APIs. Its private
scoped view implements `MemoryField`; applications access it through the ordinary
generated memory-field projection. Its root/Notebook/Note fixture preserves
opaque module ownership and scoped service composition without built-in types.

A separately defined conversion adapter uses a composite cursor rather than a Map
key. Its test converts nine entries containing three aliased child modules in both
placements, allows one item per step and reopens Store between steps. It verifies
entry order, two collection aliases, shared child identity, child/root placement
and cleanup. Separate tests exercise reference release, stale handles and cross-
owner rejection. These are native and compile-time authoring checks, not a claim
that this illustrative Stack has been performance-qualified on the IC.

## Actual IC behavior

Quickstart, Shop, Workflow and World passed real Candid calls, controller guards,
root-bound services and changed-binary upgrades. Shop passed its composed V1-to-V2
conversion. Generated Candid metadata matched final exports; all default Wasms
contained SIMD operations. The async fixture passed cross-subnet calls, competing
ingress, rejection, **64 callback-trap recovery cycles**, the pending-call upgrade
gate and stopped/drained upgrade with timer reconstruction.

The low-level suite passed nested conversion of 32 mixed-placement children with
one shared alias, bounded reopening across binary replacement, old-handle
rejection and omitted descendant cleanup. One installed conversion deliberately
used **4,104,318,284 instructions over three scheduler rounds**. An update waited
for V2 while a query saw the old snapshot. A separate late failure restored both
backing images and the old executable; cleanup completed before successful calls
resumed. This remains subject to the IC's finite installation and memory limits.

The mixed-object/pool fixture changed fixed fields beside an inline dynamic tail,
grew/shrank it through lengths 1, 32768, 0, 4097 and 17, replaced duplicate child
references and moved the last old attachment within a scope. Each placement held
768 Deque entries; a mutation removed/refilled 512 and checked every value.
A late trap restored the entire exposed retained Store extent (**1,077,248 bytes**)
and complete stable image (**1,114,112 bytes**) byte-for-byte. This comparison
excludes the retained platform anchor, transient runtime and spare Wasm capacity.
A successful retry and changed-binary keep upgrade preserved the graph, followed
by another successful mutation. Rollback is provided by the IC.

The controlled 1,024-child lookup remained **1,391,322 sampled instructions** with
0, 1,024 or 8,192 pending retirements and after upgrade/reclamation; Store opening
remained **241,526**. This is evidence against a global startup/backlog scan on
that path, not a complete message-cost benchmark. Retained and stable sparse
addresses above 4 GiB survived upgrade and trap rollback; sparse coverage does
not qualify fully populated multi-GiB heaps.

## Reproduction and limits

From `ver1/`, source `tools/env.sh` and run `tools/check.sh`,
`tools/run-examples.sh` and `tools/wasm-retain/smoke.sh`. This run used
`--no-fail-fast` for the workspace test invocation, separately built the two native
harnesses and executed their archived exact binaries. `freeze.py verify` checks
the recorded source hashes.

Matched performance measurements belong to the separate benchmark cohort and
dated report. Qualification does not establish that every workload is faster.
Format 8 and object ABI 2 remain the current prototype; no legacy reader or
compatibility collection reexport was added. Previous qualification records
remain historical evidence for their own frozen sources.
