# Shared host runners must use the runtime checkout

During the N=100 collection API comparison between `f1a1804f` and `a44f211a`,
the content-fresh Cargo cache reused the identical-source API runner built in
the control worktree. That binary embedded the control's `CARGO_MANIFEST_DIR`.
All 26 candidate workers rejected their output paths before starting PocketIC.
The canister sources and artifacts had passed their guards; this was a host
orchestration failure, not a canister failure or a measured slowdown.

The frozen comparison rebuilt only the host runner and reran its workers against
the existing Wasms. It did not rebuild the 26 canisters or repeat the control.
The result and its material first-population regressions remain separate from
this path issue. Checksum freshness remains necessary for compiled source, but
it does not make an embedded checkout directory appropriate for a reusable tool.

The five broad/Map host runners now share a runtime root resolver. Launchers
pass `RSX_BENCH_ROOT`; direct invocations may instead run from their `bench/`
directory. The shard launcher supplies the plan's actual root to every worker,
overriding an inherited value. Artifact manifests, output containment and refusal
to overwrite evidence remain unchanged. There is no compile-time checkout path
or recurring cache-buster flag in this implementation.

The focused regression check compiles that resolver once with the pinned
compiler and runs the same executable from two distinct worktrees. Both current
directories resolve correctly, explicit overrides work in both directions, and
a repository root that is not a benchmark checkout is rejected. The 14 existing
planner tests and 21 launcher tests also pass. These checks take under one second
including the standalone compilation; they do not rebuild or measure canisters.
The subsequent [cold-cache screen](../../../rrt/research/experiments/descriptor-cache-cold-2026-10-19/README.md)
and [grouped-cache screen](../../../rrt/research/qualification/descriptor-cache-groups-2026-10-19/README.md)
also exercised the complete host runner against their candidate checkouts and
existing canister artifacts. Both completed; their performance decisions are
separate from this orchestration fix. No canister rebuild was needed to verify
the saved runtime-root evidence.

[The receipt](benchmark-runtime-root-receipt.json) records the resolver/binary
hashes and all five outcomes. Its temporary executable is deliberately untracked.
