---
name: cdk-rsx-app-evolution
description: Maintain an existing CDK RSX canister app or plan its first production release. Use for feature changes, fixes, IC Wire and memory evolution, Ashroot migrations, and KEEP upgrade rehearsals.
---

# Maintain and evolve a CDK RSX application

Read [Application evolution](../../../docs/evolution.md) to identify the
affected contracts. For a new app's first slice, use the
[creation skill](../cdk-rsx-app-create/SKILL.md).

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
  clients with their runtime and codecs. Assess each changed contract
  independently. The installed KEEP guard compares the complete saved root
  catalog with the compiled current or declared predecessor catalogs before
  opening retained memory.

## Trace and check the affected contracts

1. Trace the requested change from its endpoint and generated client to the
   owner and its persisted inputs. Include saved peer bytes, timers or
   pending work when the owner uses them. Check whether the change touches a
   frozen interpretation helper or dependency even when field types are
   identical. For timers, retain the deadline and re-arm the transient
   registration during restore. [SDK timer lifecycle](../../../cdk-rsx/crates/cdk-rsx-timers/README.md)
2. Use the smallest change that preserves the chosen baseline. Keep
   unchanged memory owners at their exact versions and reopen them.
   Version a changed supported owner and put the converter in its target
   `memory/vN.rs`. Let the root admit the predecessor and delegate the
   conversion. Use the [dimension table](../../../docs/evolution.md#five-dimensions)
   to select the Wire, owner, Ashroot or build qualification guide.
3. Rebuild or regenerate only the artifacts needed by the change and use
   the canonical builder for canister code. On a supported KEEP path,
   install and populate the exact baseline locally before upgrading.
   Exercise the changed behavior, retained values and a fresh write. Use
   the original generated client for compatibility checks and require new
   optional data to be present when testing that an old client skips it.
   For memory changes, use a targeted rejection or rollback check alongside
   the accepted upgrade.

Keep pure Wire changes and storage changes as separate checks even when they
ship together. Compiler or SDK changes that alter an installed catalog
identity need the [build qualification workflow](../../../docs/compatibility.md).

In a KEEP rehearsal, check that Archive Readers resume their saved routes.
For apps that compose certified HTTP with Rechain, verify both branches after
restore.
[Archive replay](../../../docs/orchestration.md#history-replay-and-archives) ·
[Composed certification](../../../docs/orchestration.md#composed-certification)

## Hand off app experiments

Tell the subagent which phase to use, which maintained examples to read
and which compatibility dimensions to exercise. For an evolution test,
explicitly simulate the production switch by freezing and populating
a local V1. Exercise the supported V2 path and the appropriate old client,
source-admission, or rollback controls. Keep production-like obligations
inside the assigned experiment. Record actual results and source identities
in the experiment Markdown. [App trial method](../../../research/experiments/2026-11-28-ai-agent-app-trials/app-trials.md#trial-method)
