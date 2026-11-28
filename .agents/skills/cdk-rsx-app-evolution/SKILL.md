---
name: cdk-rsx-app-evolution
description: Choose prototype or production compatibility for CDK RSX canister applications, including IC Wire clients, versioned memory, KEEP upgrades, Rust or SDK changes, and Ashroot migrations. Use when starting, changing, or testing an RSX app or planning its first release or upgrade.
---

# Evolve a CDK RSX application

Read [Application evolution](../../../docs/evolution.md) from the SDK
checkout. Use its table to select the relevant crate guide and maintained
fixture for the contracts this task changes.

## Decide the phase first

- **New app or disposable local prototype.** Use the current code and the
  normal versioned owner layout. Replace superseded memory definitions,
  table schemas, and Wire formats in place. Reinstall disposable local
  canisters when state can be discarded. Add upgrade compatibility only
  when the task explicitly exercises it.
- **App already deployed on ICP.** Ask the user whether it has moved into
  production if the answer is unclear. Preserve that deployment while
  awaiting classification. Get authorization for the actual live operation
  separately.
- **User-declared production.** Identify the installed prepared Wasm, its
  source and build receipts, frozen owner contracts, and supported generated
  clients. Assess each changed contract independently. The installed KEEP
  guard compares the complete saved root catalog with the compiled current
  or declared predecessor catalogs before opening retained memory.

## Hand off app experiments

Tell the subagent which phase to use, which maintained examples to read
and which compatibility dimensions to exercise. For an evolution test,
explicitly simulate the production switch by freezing and populating
a local V1. Exercise the supported V2 path and the appropriate old client,
source-admission, or rollback controls. Keep production-like obligations
inside the assigned experiment. Record actual results and source identities
in the experiment Markdown. [App trial method](../../../research/experiments/2026-11-28-ai-agent-app-trials/app-trials.md#trial-method)
