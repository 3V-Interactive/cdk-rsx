# Qualify a candidate

## Freeze the tested revision

Consult [testing](../../../../docs/testing.md), [SDK test obligations](../../../../docs/sdk-testing.md) and the [actual workflow](../../../../.github/workflows/tests.yml). Use a clean committed source with the intended base integrated. In a PR checkout verify the current merge parents in order against the current target SHA and PR head SHA. For a pre-push check label the tested branch head honestly. Never guess a merge identity or use HEAD as a comparison base by accident.

For a full maintenance round, set `BASE` and `PR_HEAD` to the verified full SHAs. Run this from the checkout being tested. Adjust resource limits to the host. A single foreground worker pool can execute the same plan as the four hosted shards.

```bash
set -euo pipefail
test -z "$(git status --porcelain)"
git merge-base --is-ancestor "$BASE" HEAD
git merge-base --is-ancestor "$PR_HEAD" HEAD
export NEWSTACK_BASE_REVISION="$BASE" NEWSTACK_PR_HEAD="$PR_HEAD"
export NEWSTACK_TESTED_REVISION="$(git rev-parse HEAD)"
mkdir -p tmp
CHECK=$(mktemp -d "$PWD/tmp/maintain.XXXXXXXX")
export CARGO_HOME="$CHECK/seed" CARGO_TARGET_DIR="$CHECK/bootstrap" TMPDIR="$CHECK/temp"
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR" "$TMPDIR"
bash cdk-rsx/tools/wasm-retain/setup.sh
source tools/env.sh
python3 tools/test.py prepare --cargo-home "$CARGO_HOME"
python3 tools/test.py plan --suite ci --changed "$BASE" --json --cargo-home "$CARGO_HOME" > "$CHECK/plan.json"
jq '{identity, requirements, fallbacks, taskCount: (.tasks | length)}' "$CHECK/plan.json"
```

Check requirements and selection reasons before a long run. The CI selection includes TLA+ and downstream checks. If selected, use Java and the pinned tools from the [testing guide](../../../../docs/testing.md). To provision a fresh Linux x86-64 checkout with the workflow script, run the following once before starting workers.

```bash
RUNNER_TEMP="$CHECK/temp" GITHUB_PATH="$CHECK/proof-path" bash tools/ci-proof-tools.sh
export PATH="$(cat "$CHECK/proof-path"):$PATH"
export TLC_JAR="$PWD/cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar"
```

Run affected Kani producers separately with `--suite proof` in the isolated verification environment. Follow the workflow for Node, Bun and native tools, including Clang with a wasm64 backend for crypto. Verify fresh tool paths in the selected environment. The full integration suite needs the pinned profiling PocketIC. The packaged examples use the [separate stock workflow](../../../../.github/workflows/tools-quickstart.yml). Report each platform separately. Linux x86-64 results leave Linux ARM64 and both macOS jobs unverified.

```bash
jq -r '.requirements.nodePackages[]' "$CHECK/plan.json" |
  while IFS= read -r dir
  do
    npm ci --ignore-scripts --prefix "$dir"
  done
if jq -e '.requirements.pocketic' "$CHECK/plan.json" >/dev/null
then
  export POCKET_IC_BIN="$CHECK/pocket-ic"
  python3 benches/ci/setup.py --output "$POCKET_IC_BIN"
  "$POCKET_IC_BIN" --version
  pic_tmp=$(mktemp -d /tmp/rsx-pic.XXXXXXXX)
  export CDK_RSX_BENCH_TMPDIR="$pic_tmp" RRT_PIC_STATE_DIR="$pic_tmp"
fi
python3 tools/test.py run --plan "$CHECK/plan.json" --jobs 4 --build-jobs 2 \
  --test-threads 2 --cargo-home "$CARGO_HOME" --output "$CHECK/run"
```

- Use `--suite pr` in a separate plan when a full default pass is needed. `--all` includes unsupported optional actions. Use targeted `--task` or `--crate` runs for diagnosis. Run applicable formatting, lint and crate-specific checks. Refresh the research index after adding reports. Verify `python3 tools/check-docs.py` and `python3 tools/research-index.py --check`. Source admission tests do not establish solver proofs.
- If sharding, use separate seed copies, targets, caches and outputs for each runner. Bash background jobs can inherit ignored SIGINT and SIGQUIT and break cancellation tests. Prefer foreground execution or restore normal signal handling before launch. Merge the four owned results using `tools/results.py merge` as in the workflow. Do not count duplicate prerequisites.
- Inspect `results.json`, `summary.md`, `report.json`, task logs and benchmark details even after a nonzero exit. Check for ignored or skipped cases inside passing tasks. Investigate failures, timeouts, cancellations, unavailable prerequisites and missing comparisons. Preserve the original results. Distinguish an identical-source retry after an environment correction from a separate run with a patch. A diagnostic patch must land on the branch and qualify before it clears a PR failure.

Count planned executables in `.tasks`. The selection list `.selected` can include additional entries. Run this check against the complete result or the merged shard result. Inspect every status outside `passed`, including warnings and new baselines, even when the suite succeeds.

```bash
RESULT="$CHECK/run/results.json"
jq '{identity, status, counts, qualifiesSource, review: [.tasks[] | select(.status != "passed") | {id, status}]}' "$RESULT"
jq -es '
  (.[0].tasks | map(.id) | sort) as $plan |
  (.[1].tasks | map(.id) | sort) as $actual |
  $plan == ($plan | unique) and $actual == $plan and
  .[0].identity == .[1].identity and .[1].qualifiesSource == true and .[1].status == "passed"
' "$CHECK/plan.json" "$RESULT"
```

## Decide whether costs regressed

Read [PR benchmarks](../../../../docs/ci-benchmarks.md), [measurement rules](../../../../docs/benchmarks.md) and [current thresholds](../../../../benches/ci/config.json).

- For release candidates cover Heavy16, crypto, compression and collections. If the affected plan omits one, add the missing benchmark tasks separately or plan `--suite benchmark` with the explicit base. For narrower work cover the affected paths. Inspect coverage admission and the actual cases. Exercise a changed hot path directly if the default case misses it, for example retained BLAKE3 reset versus a fresh hasher. Never suppress a missing case or blanket-exempt a manifest change.
- Use a trusted exact-base result with matching context or remeasure it. Match artifact profile, compiler, host adapter, target, features, seed, workload, samples, results and completed work. Preserve controls, failure cases and tails. A changed workload without a common control has **no comparable delta**. Disclose it.
- For runtime changes follow [Heavy16 and lifecycle](../../../../benches/rrt/README.md) with canonical installed artifacts. Reuse an exact passing run where applicable. Keep the durable Nyxus baseline distinct from other engines. Check 16 canisters, 18,000 roots, 594,000 steps, all children, block and tip verification, queues drained and the full maintenance tail. Check populated KEEP, refusal and recovery. Confirm IC source review separately from the measured binary.
- Report totals and per-case deltas. Include whole replicated instructions (already include page charges), page charges, accesses and writes, cycles, physical calls, simulated time and p95, heap/stable capacity and Wasm size as applicable. Separate queries, discarded work and host timings. For scratch or write changes also measure changing warm requests and cold use, with the [committed delta method](../../../../research/crypto/experiments/2026-12-13-scratch-delta/README.md) where supported. Never infer committed 4 KiB bytes from touched 64 KiB regions. Report unavailable counters explicitly.
- Compute absolute and relative changes from raw counters. Distinguish sampled means, per-operation results and whole updates. Preserve small nonzero changes hidden by rounding, for example +192 instructions per 32-operation update means +6 per operation. Investigate regressions including tails and individual cases. Show the worst case, explain the tradeoff and repeat suspicious measurements. The current thresholds of over 3% instructions or over 5% capacity or simulated time/latency are advisory. A green check can still merit a hold.

## Answer the upgrade question

Separate application KEEP on one SDK from compatibility **between SDK releases**. Scope the answer by version, engine, features, target, app and client.

1. For changed contracts, follow [evolution](../../../../docs/evolution.md) and [compatibility](../../../../docs/compatibility.md). Preserve original clients and populated images. Run preflight, real installation, upgrade, retained reads and fresh writes, then a deliberately rejected upgrade and recovery. Check original module, history, pause state before resume and post-rejection writes. Exercise old and new clients, Wire limits in both directions and retry behavior after a committed reply exceeds the old client cap. Recheck both widths where supported and affected.
2. For a release candidate run the [exact release KEEP gate](../../../../docs/release-keep.md) with the full published history and preserved external evidence. Use the complete checkout and published tags. Freeze Quickstart, Ashroot, Takt and Rechain. Hold app declarations, features and target fixed. Change only SDK pins and lock for unchanged application contracts. Run `tests/tools/qualify-sdk-release-lane.py` for the required transitions. Review eligible identity changes for shared read/write invariants before any approval. Never waive a digest, alias physical differences or make the application invent a converter for an SDK bump. Provide real migrations for changed supported layouts.
3. Rebuild ordinary predecessor-bound images with the reviewed registry. Run `tests/tools/rehearse-sdk-upgrade-chain.py` from the supported baseline through **every** release to this candidate. Include prior writes, original and successor clients, rollback on each hop and the independent fresh-predecessor pairs. Retain the spec, original paths, archive hashes, manifests, clients, approvals and passing `release-keep-chain.json`. A successful provisional or same-image build cannot clear this gate.
4. If exact predecessor evidence, review or a required platform is absent, mark that path unverified, name the gap and continue independent checks. Do not claim release readiness. Revalidate exact release inputs after merge if the final commit or package bytes differ.
