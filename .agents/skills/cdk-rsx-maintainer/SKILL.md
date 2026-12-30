---
name: cdk-rsx-maintainer
description: Run a CDK RSX repository maintenance round with parallel bug searches, independent reproduction, fixes, packaged app trials, upgrade and performance checks, and a developer-facing pull request. Use for SDK maintainers preparing a branch or release candidate in this repository. For a downstream canister use the app skills.
---

# Maintain CDK RSX

Own the round through a merge recommendation. Run the work when asked to use this skill. Honor a narrower request such as investigation only, local checks only or a PR draft. Creating or reviewing the skill itself does not start a round.

## 1. Establish the baseline

- Start at the repository root. Read [AGENTS.md](../../../AGENTS.md), the guides it names, [SDK instructions](../../../cdk-rsx/AGENTS.md), applicable workspace rules, [support boundaries](../../../docs/status.md) and [contribution rules](../../../CONTRIBUTING.md).
- Check the current branch, dirty files, base and existing PRs. Record the intended target SHA, starting commit, SDK tree, current published predecessor and intended candidate. Do not invent a version or pull unrelated branch work into the round. Preserve user edits. Use one integration branch and a single owner for shared manifests, locks and generated indexes.
- Create a fresh ignored run directory under `tmp/`. Keep a short ledger of assignments, suspected behavior, owner, reproducer, baseline result, decision, fix commit, test result and remaining risk. Record the exact base of each agent's work. Use at most **five active subagents total** including nested work. Give each a distinct scope, write boundary and private build paths. Tell them not to delegate, publish, push, open PRs or operate live canisters.

## 2. Find and confirm bugs

Actually launch independent, initially read-only investigators in parallel. Divide a broad search by contracts. Rotate emphasis based on the diff, past incidents and uncovered code.

| Area | Ask the investigator to follow one operation through |
| --- | --- |
| Store, engines, collections and Ashroot | Owner retirement, paging after deletion, bounds, persisted indexes and rejected migrations |
| Wire, macros, CLI and generated clients | Type metadata, input and reply limits, old clients, malformed requests, feature selection and both Wasm widths |
| Reactor, Takt and Rechain | Retry bytes, unknown outcomes, fairness, waits, history gaps, certification and pause/restore |
| Crypto, compression, graph and performance | Reference equivalence, reset and reuse, boundary sizes, changed hot paths and work counters |
| Builds, packaging and testing | Clean and warm caches, archive consumers, source receipts, examples and documented commands |

Give each investigator the [SDK bug-fix rules](../../../AGENTS.md#sdk-bug-fixes).
Ask for the path and symbol, the supported contract, smallest inputs,
expected and observed behavior, impact and what an app test or proof could miss.
Label unexecuted claims as hypotheses. For runtime or performance work
include an IC source reviewer. Keep source findings separate from the
measured PocketIC executable.

1. **Reproduce.** Deduplicate by cause. Have another agent or the coordinator
   recreate the failure on the frozen starting code. Check the target base
   too when attributing a regression. Record a failing assertion or diagnostic
   and a nearby passing control. Identify environmental and upstream failures.
2. **Choose the remedy before editing.** Correct a mistaken model, example
   or instruction at its source. Leave a zero periodic interval to app policy.
   Document the [live fleet rule](../../../docs/evolution.md#decide-the-application-phase)
   without adding recovery for a single erased canister. Record the decision
   in the ledger, including when no SDK change is warranted.
3. **Fix the cause once.** Resolve source-known errors at build time.
   For runtime defects, try deletion first. For example, to preserve a reply
   accepted before a size limit shrank, remove the second size check and
   keep admission checks for new replies.
4. **Test both sides.** Keep the regression in the owning crate or cross-crate
   fixture. Rerun the failure, control, refusal and next valid operation.
   Check for newly rejected valid builds, startup traps or blocked upgrades.
   Use generated clients and an installed canister for ABI, persistence,
   asynchronous or rollback claims. Report deferred and inconclusive findings
   separately.
5. **Review the integrated diff.** Inspect each agent's commits before
   integrating once. Remove additions that serve no demonstrated case.
   Preserve private ownership, bounded Wire, exact saved retries, typed
   business refusals before mutation and IC rollback on mutation failure.
   No guard across await, local undo log or smaller workload to win a
   benchmark. Rerun affected tests and reconcile handoffs before cleanup.

## 3. Rehearse as a package consumer

For the full round follow [candidate and playground procedure](references/rehearsals.md). Stage committed archives, then send fresh agents different app briefs. Read their notes **and inspect their code and installed results**. Apply the same triage rules to each rehearsal finding. Repackage affected inputs and replay, using a fresh reader for the hardest correction. Keep candid notes about assistance and remaining limitations.

For an authoring or verification rehearsal, use the [prototype briefs and review questions](references/rehearsals.md#rehearse-application-invariants).
Give builders the behavior, acceptance cases and local kit. Let them choose
their implementation using the installed guides. Keep reviewer hints separate
so missing guidance is visible. Preserve a short findings record before
cleaning the playground.

## 4. Qualify the exact candidate

Use [checks and upgrade procedure](references/qualification.md) to freeze the final source, verify the supported populated upgrade path, run the repository plan and compare equivalent installed work. Do the slow comparisons once the fixes and feedback have settled. Any later change needs impact review, a fresh plan and matching evidence. Preserve the difference between merge readiness, upgrade compatibility and publication readiness.

## 5. Deliver the PR

- Write a dated, reproducible summary under [research](../../../research/README.md) where warranted. Update the [changelog](../../../docs/changelog.md) for user-visible changes. Keep raw results, traces, copied inputs, archives and playground apps out of Git. Preserve required release evidence outside disposable checkouts at its recorded paths. Clean only owned scratch after handoff.
- Use the [PR template](references/pull-request.md). Review the base-to-head diff, staged paths, commit history, tests and claims. Get an independent review of risky changes. Investigate discrepancies, fix and requalify before calling the PR ready.
- For an authorized PR, push the reviewed branch once and create or update its PR against the intended base. Avoid duplicate PRs and unnecessary hosted runs. Respect local-only instructions and Actions budgets. If external work is outside scope, leave a ready-to-use PR body and report exactly what remains. Creating a PR does not authorize merging, tagging, publishing crates or deploying apps.
- Recheck the live head, base, tested merge, required statuses including CLA, reviews, conflicts and outstanding threads. Resolve actionable findings and follow the host's watch workflow when work is pending. Never bypass checks or sign for someone. If blocked, identify the exact blocker. End with the PR link if created, a clear merge recommendation, measured regressions, supported upgrade paths and what remains before release.
