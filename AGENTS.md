# Working in cdk-rsx-harness

Read [README.md](README.md), the [orchestration guide](docs/orchestration.md), the
[Takt authoring guide](cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md) and each workspace's instructions
before editing it. The SDK product lives at `cdk-rsx/` in this repository;
use its [conventions](cdk-rsx/crates/cdk-rsx-store/docs/authoring.md),
[Wire contract](cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) and
[upgrade rules](cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md) when authoring persistent modules.
Do not edit neighboring repositories unless the task authorizes it.

Clone with ordinary `git clone`. SDK source, orchestration and test tooling share
one commit; update them together and use local documentation links. Keep original
SDK commits and historical source identities in written reports. The SDK's former
branch tips are retained under `sdk-archive/` tags.

Keep root wiring declarative and memory owner-private. Source-known validation
belongs in derives, generation or compilation; keep runtime checks for changing
external inputs, ownership, bounds and installed contracts.

The RRT benchmark uses the CDK orchestration crates with Nyxus persistence. Never replace durable RRT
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
the unified repository commit and exact SDK source closure; never reinterpret an old absolute-path
receipt as a fresh build. Source relocations require metadata/import/build
checks, not claims of unchanged measured performance.

Qualify actual runtime changes with matched Heavy16 instructions, latency,
completed work and memory. Keep storage-engine controls distinct. Do not reduce
work, change semantics or compare unequal populations to improve results.
Keep an IC source reviewer involved for runtime/performance changes; distinguish
source research from the measured PocketIC binary. Do not deploy or upgrade
external applications without authorization.

Keep shared SDK guidance and navigation under root `docs/`; keep each crate’s
API, authoring and design documentation in its README or `docs/`. All research,
including dated findings and source reviews, belongs under root `research/`,
grouped by subject and experiment or benchmark. Keep authored notes, summaries
and reproducible benchmark/test source. Do not commit generated evidence:
raw results, traces, receipts, binaries, copied source snapshots or archives.
Use ignored `tmp/` or `playground/` paths for run output and remove it when the
experiment is finished. Genuine test vectors and reusable fixtures belong with
their tests or benchmarks, not in research output directories.
Formal verification plans, specifications, proof harnesses and verification
runner code belong in `verification/`; product implementation stays in the SDK.
Benchmark fixtures, controls and report tools belong in `benches/`. Tests and
authoring fixtures specific to one crate belong in that crate; tests spanning
crates, standalone integration canisters and generic PocketIC helpers belong
in root `tests/`. Product build and client-generation tools stay with the SDK.
Use the root test harness to select one suite or all suites; preserve isolated
Cargo targets and structured reports when running suites in parallel.
`playground/` is ignored, disposable experiment output, not a source owner.
Run `python3 tools/check-docs.py` and `python3 tools/research-index.py --check`
after documentation moves. Summarize failures and findings in concise notes before
removing experiment worktrees. Never delete another process's server, viewer, live state or leases.
Use at most five active subagents across the team, including nested agents.

## SDK bug fixes

Show which SDK promise fails and how a supported app can hit it. Prioritize
failures that ordinary app tests and proofs can miss, such as a late callback
after a retry. Rare schedules and malformed external inputs still count
when the SDK owns the boundary.

Prefer deleting a redundant check or correcting the existing path. If the
source determines the answer, fix it in the derive, generator or build.
Keep necessary checks for live state and external inputs. Leave app policy
to the app. Do not add panics, startup scans, upgrade restrictions or extra
developer steps just to catch an app configuration mistake.

Avoid new state, public APIs, hardcoded exceptions and parallel paths.
If one seems necessary, show why a simpler fix fails for a supported case.
Present contract changes separately as design decisions. Keep unresolved
defects visible.

For a maintainer-led SDK bug hunt through release-candidate review, use
[`$cdk-rsx-maintainer`](.agents/skills/cdk-rsx-maintainer/SKILL.md).
This repository-only skill coordinates independent reproduction, packaged app
trials, performance comparisons, upgrade evidence and the pull request.

## SDK release compatibility

Before the first public SDK release, replace superseded APIs and formats in
place. The first public release establishes the baseline for supported APIs and
Wire contracts. Preserve backward compatibility with the versions we support.

For supported production deployments, preserve installed state across upgrades.
Reopen memory whose contract is unchanged. When a change alters a supported
retained layout or its interpretation, provide an explicit migration from the
supported predecessor. Rehearse KEEP with populated state and verify rollback
on rejection. Qualify changes to SDK, compiler or runtime identities against the
exact supported builds.
[Store upgrade rules](cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md) ·
[Build compatibility](docs/compatibility.md)

Before publishing any SDK version, run the populated
[SDK release KEEP chain](docs/release-keep.md) against the exact release
archives. The normal successor build must accept the supported predecessor's
state without an app-authored converter when its contract is unchanged. Keep
the evidence and test the full supported chain, including prior writes and a
fresh install of the immediate predecessor. A provisional image is not a
passing release gate.

## Application phases and agent handoffs

Treat a new app as a prototype until the user declares it production. Replace
superseded Wire, module memory and table contracts. Use fresh installs for
disposable local canisters when the old state can be discarded. Keep the
maintained SDK lifecycle fixtures that test explicit supported upgrades.

For a deployed ICP app, ask whether that deployment has moved into
production if its status is unclear. Preserve deployed state while you wait.
Obtain authorization for the specific operation on the live canister.

When delegating an app or evolution test, state the phase and the contracts
under test. For an explicit evolution exercise, simulate the production
switch locally, freeze and populate V1, then preserve the supported source
and client through the V2 checks. Give new-app agents the
[app creation skill](.agents/skills/cdk-rsx-app-create/SKILL.md). Give agents
maintaining an existing app the
[app maintenance and evolution skill](.agents/skills/cdk-rsx-app-evolution/SKILL.md)
and the [evolution guide](docs/evolution.md).
