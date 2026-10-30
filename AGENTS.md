# Working in cdk-rsx-harness

Read [README.md](README.md), the [orchestration guide](docs/rrt.md), the
[Takt authoring guide](docs/takt-authoring.md) and each workspace's instructions
before editing it. The SDK product is an independent Git repository
at `cdk-rsx/`; use its [conventions](https://github.com/Neutrinomic/cdk-rsx/blob/4af0ec83b12d107dfc9ac77462767faf2fe83959/docs/convention.md),
[Wire contract](https://github.com/Neutrinomic/cdk-rsx/blob/4af0ec83b12d107dfc9ac77462767faf2fe83959/docs/wire.md) and
[upgrade rules](https://github.com/Neutrinomic/cdk-rsx/blob/4af0ec83b12d107dfc9ac77462767faf2fe83959/docs/upgrades.md) when authoring persistent modules.
Do not edit neighboring repositories unless the task authorizes it.

Clone with `git clone --recurse-submodules`; initialize existing checkouts with
`git submodule update --init --recursive`. The factory's gitlink owns the SDK
source pin. Follow the [SDK update workflow](README.md#clone-and-update-the-sdk)
when changing it, including `tools/sdk_links.py` and current SDK web links in the
same factory change. Keep historical source pins and frozen evidence intact.

This is an unreleased prototype. Replace superseded code, APIs and tests;
do not preserve abandoned formats, compatibility readers or legacy adapters.
Keep root wiring declarative and memory owner-private. Source-known validation
belongs in derives, generation or compilation; keep runtime checks for changing
external inputs, ownership, bounds and installed contracts.

RRT uses Nyxus; RRts uses Hylix. HRRT deliberately uses ordinary heap objects
and has no supported persistence/upgrade contract. Never replace durable RRT
state with heap-only substitutes to win a benchmark. Do not add local rollback
journals. No memory loan, guard or view crosses await.

Keep Reactor, Rechain, Takt and their generator in separate crates. Workflow
JSON owns generated code. Preserve delivery, fairness, bounded admission,
durable identities, uncertainty, physical/logical accounting and replay rules.
Use bounded Wire for application and peer protocols; Candid belongs only to
fixed external IC protocols that require it. Preserve exact saved retry bytes.

Source `tools/env.sh` for the SDK's pinned compiler and content freshness.
Use one owner per target/cache and fresh artifact/result directories. Before changing sparse-checkout or resetting a
worktree, verify that `git rev-parse --show-toplevel` equals its intended root;
a failed `git worktree add` can leave a directory that resolves to the parent repo. Record
both Newstack and SDK source identities; never reinterpret an old absolute-path
receipt as a fresh build. Source relocations require metadata/import/build
checks, not claims of unchanged measured performance.

Qualify actual runtime changes with matched Heavy16 instructions, latency,
completed work and memory. Keep Nyxus and Hylix controls distinct. Do not reduce
work, change semantics or compare unequal populations to improve results.
Keep an IC source reviewer involved for runtime/performance changes; distinguish
source research from the measured PocketIC binary. Do not deploy or upgrade
external applications without authorization.

Keep current documentation under `docs/`; dated evidence belongs under
`research/experiments/` or `research/benchmarks/`. Shared research, including SDK
evidence and archives, belongs here. Preserve frozen narratives, source snapshots
and artifact receipts byte-for-byte; update their current navigation separately.
Benchmark fixtures, controls and report tools belong in `bench/`. Standalone
canister and authoring fixtures, generic PocketIC helpers and test-only scripts
belong in `tests/`. Keep inline and crate-local tests inside `cdk-rsx/`; product
build and client-generation tools stay with the SDK.
Run `python3 tools/check-docs.py` and `python3 tools/research-index.py --check`
after documentation moves. Preserve failures and unique notes before removing experiment
worktrees. Never delete another process's server, viewer, live state or leases.
Use at most five active subagents across the team, including nested agents.
