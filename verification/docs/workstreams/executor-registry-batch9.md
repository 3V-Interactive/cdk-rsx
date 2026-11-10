# Executor registry identity, batch 9

Qualified factory source: `4ddd6c55e4de79da2b41b9cba436d7ef9ba427f0`;
SDK: `16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No product changes.

The [runner](../../tools/executor_registry.py) consumes the complete unchanged
[MethodRegistry source][registry] and the exact [MethodContext, ContextKind and
TaskId declarations and constructors][machinery]. Its isolated Cargo fixture
uses real `SmallVec<[TaskId; 4]>`, `VecDeque<TaskId>` and `slotmap` types, with
locked `smallvec 1.15.1`, `slotmap 1.1.1` and `version_check 0.9.5`. It does not
replace contexts with scalar values or rewrite the registry algorithm.

## Exported result and limits

Six actual-source bounded Kani harnesses establish **36 authored assertions and
8 reachable covers**. Ordinary histories start from the real default constructor
and reach inline storage plus two overflow slots. They check insertion, lookup,
mutable lookup, exact live counts and free-chain updates, stale/null refusal,
single removal, generation-changing reuse, inline preference and preservation of
neighbor contexts across growth, mutation, removal and reuse. Context kinds and
arbitrary full-width `usize` handle values are observed; both real queues remain
empty throughout these histories.

Two harnesses separately supply a well-formed two-live-slot state with arbitrary
nonzero **full-width `u32` generations**. They prove ordinary advancement and
maximum-generation retirement for inline and overflow slots. They do not prove
that this seed follows from billions of constructor operations, or an inductive
invariant over arbitrary histories. Its free chain starts at the canonical fresh
frontier. No numeric-address permission or substituted container is involved.

The native-64 model assumes successful ordinary Rust allocation and the admitted
Kani/compiler/standard-library semantics. Every formal harness retains normal
pointer, arithmetic and loop-unwind checks; unwind 3 covers the actual maximum
two overflow entries. Nonempty task/wakeup queues, maximum registry capacity,
OOM, custom allocator composition, `MethodHandle` lifetime, futures, polling,
TLS, callbacks, cancellation, destructor reentrancy and IC/Wasm execution remain
outside this result. Registry identity alone does not prove executor lifetime.

## Qualified cohort

All identifiers below have prefix `executor-registry-20261106T` and live in the
worktree's ignored `verification/tmp/`. Assertion/cover counts are the authored
inventory, additional to ordinary verifier checks.

| Scope | Output suffix | Harnesses / assertions / covers | Child exit |
| --- | --- | --- | --- |
| Overflow histories | `151344Z-overflow-9951dbbb` | 3 / 12 / 3 | 0 |
| Inline history | `151640Z-inline-7d02ff8f` | 1 / 12 / 1 | 0 |
| Supplied generation transitions | `151658Z-generation-fbf07fdf` | 2 / 12 / 4 | 0 |
| Stale-identity negative | `151836Z-stale-negative-a6dc0f0f` | 1 / 2 / 1 | 1 |
| Double-removal negative | `151857Z-double-negative-f046297a` | 1 / 2 / 1 | 1 |
| Live-count negative | `151917Z-live-negative-dfa79766` | 1 / 2 / 1 | 1 |
| Free-head negative | `151937Z-free-negative-ff9ada5c` | 1 / 2 / 1 | 1 |
| Generation-alias negative | `151954Z-generation-negative-df463635` | 1 / 2 / 1 | 1 |

Each negative fails only its designated source-bound assertion, with its positive
premise and cover reachable. Two separate admission controls reject canonical
generation-advancement and free-head mutations even after their staged hashes
are resealed: `151635Z-generation-body-control-300b58b4` and
`151636Z-free-body-control-c56d77de`. These are source-admission checks, not
mutated-runtime proofs.

Native output `151631Z-native-8430ad2e` builds and executes the same actual types
and registry with 128 rounds of 17 live contexts plus boundary-generation seeds.
Metadata/build/run exit **0/0/0**; the exact sentinel is
`EXECUTOR_REGISTRY_NATIVE_OK`. Its record binds 54 external dependency files and
112 staged/log/build artifact entries, compiler, Cargo, command and environment.
`native.json` SHA-256:
`62b7b0ff981634249fb49af1c96085996a4145ba307e5694cb89707524267135`.
This finite native complement does not extend the formal history bound.

The corrected pinned Kani 0.68.0 / CBMC 6.11.0 installation is admitted read-only;
native execution uses the pinned production compiler. All reports bind the exact
source, context fragments, lockfile, complete dependency-file inventory, tools,
commands and staged files. Twelve [runner admission tests](../../../tests/verification/test_executor_registry.py)
pass. Root independently reconsumed all eight formal suites, both body controls
and the complete native record at the qualified clean factory source; no proof
rerun was used for that audit.

## History and reproduction

At earlier source `661c969483756cb2aead5ed8445ea902356a1a6a`, output
`151055Z-overflow-60898657` exceeded the 90-second cap for the longest combined
history; the companion inline-preference harness passed. That `all` invocation
exited 1 and remains historical, unqualified as a cohort. Splitting the long
history and using the actual loop bound retained the same representation, full
integer widths and two overflow slots. Final overflow verification took
107.472 seconds across three harnesses, each within its 90-second cap.

The final cohort consists of separately executed constituents at unchanged
`4ddd6c55`, rather than a claimed final `all` invocation. Every final constituent
CLI and the remaining-constituent driver exited 0. Outputs remain ignored and
retained for integration review.

```sh
python3 verification/tools/executor_registry.py all
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=verification/tools \
  python3 -m unittest tests/verification/test_executor_registry.py
```

No new runtime defects were found; the cumulative reported counter remains 2.

[registry]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-executor/src/method_registry.rs
[machinery]: https://github.com/Neutrinomic/cdk-rsx/blob/16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3/ver1/crates/cdk-rsx-executor/src/machinery.rs
