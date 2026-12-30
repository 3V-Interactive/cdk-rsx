# Candidate and playground procedure

## Assemble the package set

Check the [packaging guide](../../../../docs/building.md#rehearse-the-cargo-installed-examples) and [packager](../../../../tests/tools/rehearse-packaged-sdk.py). For a planned version change, reconcile workspace inheritance, independently versioned crates, renamed dependencies, precise local and registry pins, consumer locks, CLI examples and the changelog. Keep unrelated dependency upgrades out. Compare with the last published roster by package name, version and checksum. Never replace published bytes under an existing version.

Use a clean committed candidate. The packager exports Git HEAD. Set these inputs before running the commands.

- Set `STOCK_PIC` to the absolute path of the host-compatible stock PocketIC. Verify the archive hash against the [packaged example workflow](../../../../.github/workflows/tools-quickstart.yml). Check `"$STOCK_PIC" --version` in the rehearsal shell. On a host loader mismatch, try the same binary without `LD_LIBRARY_PATH`. Start in a fresh shell with stable Rust available for CLI installation. Use the repository's pinned nightly for canisters.
- Set `EVIDENCE_ROOT` to an existing durable directory **outside** the checkout for release evidence. Use the temporary default only for disposable trials.
- Set `PREVIOUS` to the verified previous public package roster, a JSON document with `sdk_packages` entries for name, version and SHA-256. For a development trial without that roster, omit the flag and label the result trial-only. Leave `--release-tag` for the actual published tag check.

```bash
set -euo pipefail
SKILL="$PWD/.agents/skills/cdk-rsx-maintainer"
REV=$(git rev-parse HEAD)
git rev-parse HEAD:cdk-rsx
test -z "$(git status --porcelain)"
KIT=$(mktemp -d "${EVIDENCE_ROOT:-/tmp}/rsx-candidate.XXXXXXXX")
STAGE="$KIT/staged"
python3 tests/tools/rehearse-packaged-sdk.py --cli --all-packages \
  --previous-public-packages "$PREVIOUS" --pocket-ic "$STOCK_PIC" --output "$STAGE"
LAB=$(python3 "$SKILL/scripts/prepare_lab.py" --stage "$STAGE" \
  --pocket-ic "$STOCK_PIC" --revision "$REV" parcels permits ledger)
printf '%s\n' "$LAB"
```

The setup step can fetch dependencies. Check its exit status and `result.json` as well as `release-inputs.json`. A receipt can predate an example failure. The `--cli` example workflow can pass with a subset of the crates. For a release kit require the full workspace roster and verify `previous_public_packages_sha256` against the previous public roster file.

[prepare_lab.py](../scripts/prepare_lab.py) accepts a trusted local stage. It checks the commit (HEAD by default), workspace roster, archive hashes, bundled tools digest, CLI version, Cargo mirror and SDK vendor files. It writes `inputs.json`, a private environment and a note starter per project in a **fresh** ignored `playground/` directory. It does not certify upgrades. Pass the original revision explicitly only when replaying that kit. Treat the stage as read-only. Source each project's environment in a fresh Bash shell. Check the pinned nightly and rust-src are available. Cap build jobs to fit the combined CPU and memory budget. Each agent has its own Cargo home, target, npm cache and temporary directory.

## Give different assignments

Select briefs that exercise different contracts. Require a real domain change to the starter. For example, assign a parcel intake service with two canister IDs and saved image retries, a permit queue with timed Takt decisions and capacity refusals, and an inventory ledger with Rechain history and independent certificate checks. In a second wave assign a populated Ashroot V1 → V2 with a conflicting unique index and a Hylix catalog with deleted cursors on both widths. Vary domains and scale to the defects. Stop prior agents before reusing team capacity.

Copy this brief per agent, filling in project, acceptance cases, limits and phase. Supply the actual absolute paths. Give new builders the [creation skill](../../cdk-rsx-app-create/SKILL.md) and evolution agents the [maintenance skill](../../cdk-rsx-app-evolution/SKILL.md) and [evolution guide](../../../../docs/evolution.md). Point them to the corresponding **staged** guides under `vendor/cdk-rsx-<version>/skills/` and the extracted bundle's `docs/`. Use fresh context so prior solutions do not coach the exercise.

> You own only the assigned project and its private cache. Source the supplied env.sh in every Bash shell. Build the assigned prototype locally with synthetic data. For an explicit evolution exercise simulate production locally, freeze V1 source, locks, clients, Wasm and manifest before starting V2, then preserve them. No external deployments, shared edits, commits or extra agents.
>
> Start NOTES.md now. Follow the provided skills and repository instructions. Run `cdk-rsx new app --agent codex` with the assigned example if needed. Run `cd app` before using `cdk-rsx docs --offline cdk-rsx docs/consumer.md`. Read the installed skills and the file at the printed path. Use the staged CLI and registry packages. No SDK checkout dependencies, local patches or kit edits. Record each time source inspection or outside help is needed.
>
> Keep Cargo offline. The private npm cache starts empty. Use `npm ci --ignore-scripts --prefix test` to fetch the locked host dependencies from the registry. Build inside the app with `cdk-rsx build --offline --locked --compatibility-package-archives "$ARCHIVES" --out-dir "$L/build-1"`. Use fresh paths on each attempt. Run `cdk-rsx verify` on the manifest and exercise the generated client against local PocketIC. Check the user journey, realistic limits, a refusal, unchanged state on rejection, recovery and a fresh write. Use the supported installed test or upgrade scenario for your phase. Check pause state before any manual resume. Shut down only servers you started.
>
> Record UTC milestones, attempts including first failures, exact diagnostics, expected results, workarounds, skills, missing examples, assistance, evidence paths and untested behavior. Leave source, locks, scenarios, a replay command accepting a fresh output directory and all relevant manifests and reports. Flag material blockers while you work.

## Rehearse application invariants

For an authoring trial, assign one **prototype** per fresh builder. Use
the handoff above and a different row below. Send the brief and the shared
acceptance criteria. Keep the review questions with the coordinator.
Use synthetic accounts and local canisters. Supply the absolute path and
SHA-256 of the TLC JAR pinned by the staged CLI. Set the agent's
`TLC_JAR` to that path. No supported predecessor is implied.

| Project | Brief for the builder |
| --- | --- |
| Vouchers | A controller can redeem a serial directly or through a Takt review. Both routes use the same policy and Rechain history. Review 7, repeat 7 directly, redeem 8 directly, then review 8. Only 7 and 8 appear, in order. A denied review retains an observable workflow result. A guest cannot redeem. |
| Badges | Issue numbered badges for known clubs. Maintain a private serial, count and Ashroot directory with a unique alias per badge and a club relationship. An unknown club or taken alias must leave all three and the Rechain log unchanged. Reuse the refused number successfully. An unlogged display setting cannot change replay. |
| Holds | A lending desk uses Takt to expire temporary holds. A private Store service tracks available and reserved units without a blockchain log. Cancel a hold, reuse the funds and deliver the old deadline. The old work must not release the new hold. Verify conservation, refusal on insufficient funds and one release on expiry. |

Ask each builder for one app-specific invariant, a reachable success, a
refusal and a deliberately broken control. Check a bounded design or
native comparison and exercise the real Wasm through the generated client.
Let them use a custom model, data structure, projection or driver. Record
the assumptions and show how the check observes the actual app. A stock
starter model alone cannot answer a question about a changed application.

For a fully offline repeat, resolve any extra test dependencies before
freezing the inputs. For example, make the Rechain verifier's BLAKE3
dependency explicit with the command in the [verification guide](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/verify-history.md#run-the-example).
Warm the project's own npm cache, then test `npm ci --offline --ignore-scripts --prefix test`.
A transitive tarball in the cache can still leave `npm install --offline`
without the registry metadata it needs to add a direct dependency.

Collect the result files under each fresh output directory. For
`cdk-rsx model check`, inspect `summary.json` and the witness logs.
For `cdk-rsx model compare` and `cdk-rsx prove`, inspect `report.json`.
For `cdk-rsx test`, use the exact `--output` filename. Verify that
the application assertions ran against the intended module hash.
Keep extra scenarios beside the app's test dependencies. If you move a
diagnostic scenario to a separate directory, install the locked client
dependencies there too. The runner resolves `@dfinity/pic` from the
scenario directory.

For a fresh reader check after a revision, ask a fourth builder to follow
the quickstart's private service and independent counter rule exercises.
Have the builder weaken the rule as instructed, then restore and rerun it.
Keep the [observed outcomes](../../../../research/verification/experiments/2026-12-17-authoring-trials/README.md#checking-the-counter-rule)
with the reviewer until the builder reports.

### Rehearse a protocol

For a deeper review, hand out one of these briefs per builder. Use
disposable local prototypes and synthetic assets. Give the builder the
brief and the staged skills. Keep past results with the reviewer until
the independent run is complete.

| App | Brief |
| --- | --- |
| Grant DAO | Require two distinct members out of three before a deadline. Use Takt to settle after voting. Approve two grants whose sum exceeds the treasury. Prevent double payment under new execution IDs, reject late and duplicate votes and fund a later affordable grant. Reconstruct payouts from Rechain. |
| Ledger | Transfer between authenticated senders with a fee and two receipt slots. Preserve supply at the numeric limit. Challenge a live duplicate, conflicting reuse, both slots full, eviction and delivery of the original bytes at and after expiry. Try extending the expiry on the same key. |
| Order book | Match by price then arrival, with separate book and wallet owners. Exercise a partial fill across makers, a late wallet refusal, cancellation, stale quotes and replay into a fresh installation. Preserve both assets. Explain how an order can still be cancelled near the history bound. |
| Marketplace | Race two buyers for one item. Have a separate payment canister apply the charge but return an unusable receipt. Recover using peer state. Check both installations, a repeated delivery, the losing buyer and a later purchase of another item. |
| Lending | Keep indexed Ashroot positions and private totals. Authorize price updates. Try the liquidation threshold, a stale quote after repayment, a price change, two attempts to close and a failure after both writes. Check the neighbor and the ordered index. |

Ask for a small protocol design before implementation. Require reachable
success and rejection or recovery. Compare the real Rust operation against
an independent rule. Change a single guard or write in a disposable copy
and demand a counterexample for that change. Restore it and repeat. Use
the generated client to test boundaries outside the native comparison.
For async work, state which turns are modeled and which were observed.

As a reviewer, challenge a different path. For example, lose a successful
buy reply while enough quantity remains to fill the same order again.
Compare retrying an identified operation with submitting the same values
as a new order. Check every participant's balance and the original records.
Read the [first protocol trials](../../../../research/verification/experiments/2026-12-17-protocol-rehearsals/README.md)
for tested bounds and unresolved properties.

### Questions for the reviewer

- Which selectors did the thunk use? Can a reducer see a sibling's
  writable memory, read a global or consult a clock? Does the final
  owner's refusal leave the earlier owners unchanged? Do commit errors
  reach the trap boundary?
- For each append, independently decode the actual record under its
  configured hook. Can replay reconstruct the business projection without
  a transient plan, a live selector, a preference or a repeated peer call?
- Identify the workflow execution, the business identity and any block
  number separately. Check a delayed step against intervening changes.
  An execution refusal can be saved with no corresponding business record.
- Which invariant failed on the mutant? Did the test check the reply and
  independently read the state? Separate modeled outcomes, native Rust,
  installed observations and properties still assumed. Include relevant
  bounds and unvisited branches.

## Review and retest

Read every note and inspect assertions before accepting a green run. Check generated clients, installed module hashes, dependency sources and checksums, and that reported data really survives the tested boundary. Read past happy paths. Can every admitted operation finish at capacity? Can an older client fail to decode a committed reply? Did the test distinguish application refusal, local frame rejection and replica trap? Verify versioned rollback retained original state and subsequent writes.

Prioritize repeatable friction, severe single failures and guidance that caused agents to inspect implementation internals. Reproduce the problem and apply the [SDK bug-fix rules](../../../../AGENTS.md#sdk-bug-fixes). If a builder misunderstood an example, correct the example or skill and rerun the published instructions with a fresh reader. A builder's mistake alone does not justify restricting every app.

Keep a short mapping from observation to decision to independent replay. Preserve original attempts. If package contents change, stage a new kit, copy only authored sources to fresh projects, regenerate candidate locks and installed skills, and compare the replay. Never rewrite a frozen predecessor. Even equal version strings can refer to different trial archives. Record rescued attempts separately from first-try success.

For a real example see the [packaged app trials and follow-up checks](../../../../research/experiments/2026-11-28-ai-agent-app-trials/wave-16-sdk-015/overview.md).
