# PR 7 local release checks

GitHub Actions reported that the required planner never started because of
account billing or the spending limit. The local run fetched the GitHub merge
ref, checked both parents, and used a clean detached checkout. The comparison
base was `1d8ed59866a47dcd54c332e4790356524873f15a`. The checks used the pinned
Rust compiler `7df81381d027710708209f36b98d11b1c88f8d2e`, Bun 1.3.2,
Node 24.22.3 with the lockfile packages, Clang 21.1.8, and the repository's
PocketIC 16.1.0 benchmark executable,
SHA-256 `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
[GitHub job](https://github.com/Neutrinomic/cdk-rsx-harness/actions/runs/46484520349/job/142080386219) ·
[Checks workflow](../../../../.github/workflows/tests.yml)

## First local run and repairs

The impact planner selected 422 tasks on `41a9b5903c8e3d1c4e9bdc323cc83acc2414d2e2`
for PR head `bac034a6ff2daae96075531acbaf28f9bd2b04a0`. The plan included
5 static, 21 tooling, 62 host, 8 authoring, 82 native, 23 benchmark-native,
9 integration, 1 fuzz, 72 proof-admission, 135 verification-tool and 4
benchmark tasks. Plan SHA-256
`a24ff797f06c7d232c1fd1bc9f72f66580d3423074ee6874d12e280bef75475f`.
It reported 404 passes and 18 failures. Its aggregate result SHA-256 was
`3b5b022138fdb28130848fb4ef564b407b7516a407a578cb40db19241b8c179f`.

- The source-policy freshness fixture now copies its transitive local
  `cdk-rsx-const-sha256` dependency. One fixture member list supplies both
  its workspace and the recorded source closure. All freshness cases passed.
- The Takt generator freshness fixture now creates its output in the checked
  out worktree. The rerun exercised all eight JSON mutations across ten
  native Cargo runs.
- The crypto host codec fixture now records the generated constructor's
  400 KiB Wire cap. Its two bulk call profiles still use the same 2 MiB cap.
  The updated fixture matches the canonical descriptor and native reflection.
- Four verification manifests refreshed the digests of the Cargo locks
  already changed by the PR. The corresponding 62 unit checks passed.
  These checks exercise source admission and verification tooling.
- The migration wrapper's source guard now covers dispatch reopening before
  restore. Source review traced it to two transient cell assignments and
  verified the restore and trap sequence. The Store finalization pin covers
  the new composition of `MODULE_POLICY`. A comparison of all six generated
  finalization stages matched after checkout-path normalization. The direct
  source audits and affected unit checks passed on merge ref
  `b4d791d74`.

A fresh installed migration witness at `ff95883add210fdcf51b6b1fa4fb1d064b273369`
populated 256 mixed-engine rows. Both late failures preserved the original
image and every stable byte. The successful conversion kept the data,
refused a downgrade, and accepted fresh writes after a second KEEP. The
replay used the benchmark PocketIC pin and a short owned state directory.
Its result SHA-256 was
`166e356bb100e7de6d46d4ee0f9bfaad2665f1a640dc5318cb0c9d2822693625`.
[Migration fixture](../../../../tests/canisters/engine-composition-probe/README.md#run-the-checkout-lifecycle-probes)

An initial shell launcher put the shard processes in the background with
`SIGINT` ignored. This caused cancellation tests to time out. They passed
when rerun with normal interrupt handling. The final shard launcher gives
each Python process a fresh session and normal signal handling. The checkout
also lives outside a `tmp` path component so the documentation enumerator
includes the entire maintained document tree.

A longer checkout path caused five installed checks to hit the PocketIC
HTTP adapter's Unix socket path limit. Rechain passed a complete task retry
with `RRT_PIC_STATE_DIR` pointing to a short private directory. The Takt
side-by-side, Reactor wake recovery, timer recovery, and SDK example hosts
passed with that setting and their exact prepared artifacts. The RRT
correctness suite passed all 14 tests in the main replay. The successful
Rechain retry report SHA-256 was
`ba9e1c3b2820e566ac41d4571f8aceeb9eb109ca81d81d58117b9539d08a0d56`.

For a replay, export the merge ref's exact `NEWSTACK_BASE_REVISION`,
`NEWSTACK_PR_HEAD`, `NEWSTACK_TESTED_REVISION`, and the verified
`POCKET_IC_BIN`. Use a fresh `tmp` output below the clean checkout. The four
shard commands can run in separate foreground shells.

```sh
export RRT_PIC_STATE_DIR="$(mktemp -d /tmp/rsx-pic.XXXXXX)"
python3 tools/test.py prepare --cargo-home tmp/check-deps
python3 tools/test.py plan --changed "$NEWSTACK_BASE_REVISION" --json \
  --cargo-home tmp/check-deps > tmp/check-plan.json
python3 tools/test.py run --plan tmp/check-plan.json --shard "$shard/4" \
  --jobs 3 --build-jobs 3 --test-threads 2 --cargo-home tmp/check-deps \
  --output "tmp/check-shards/$shard"
for shard in 1 2 3 4; do
  mkdir -p "tmp/check-artifacts/run-results-$shard"
  cp "tmp/check-shards/$shard/results.json" "tmp/check-artifacts/run-results-$shard/"
done
python3 tools/results.py merge --plan tmp/check-plan.json \
  --artifacts tmp/check-artifacts --output tmp/check-summary
```

When gathering local shards, copy each shard's top-level `results.json` to
its own directory under a separate artifact root before invoking `merge`.
That mirrors the GitHub download layout and leaves nested test results out
of the input collection.

## Required check outcome

The second 422-task plan tested merge `ff95883add210fdcf51b6b1fa4fb1d064b273369`
for PR head `53b242b003d6887c1a23d8fcafca9463113ca2a7`. Its frozen plan
SHA-256 was `f0742eb348331ba09810e164e94166eb7c08ebb091c0b3e85480f327d9269fed`.
The aggregate had 411 passes and 11 failures. Its SHA-256 was
`50756a36880b74146a8f0f53f194f204decaa27a25c4aeb58884a1c5535b21dd`.

Across that run and the targeted reruns, all 418 non-benchmark tasks passed.
Five installed checks recovered with the short PocketIC path. The two
remaining verification-tool checks passed after the reviewed pin updates
at `3866b6c285da04c474b8af51e4e3edf0a25d4c59`. The four strict benchmark
comparisons remain blocked. Heavy16, Compression, and Collections measured
both source revisions but refused their differing comparison contexts. The
crypto gate refused 31 changed paths outside its configured screen before
measurement. The independent matched measurements are recorded below.

## Installed benchmark comparisons

The common-host runs built independent clean base and merge artifacts at
`1d8ed59866a47dcd54c332e4790356524873f15a` and
`41a9b5903c8e3d1c4e9bdc323cc83acc2414d2e2`. Both sides used the merge's
host, logical oracles, locked dependencies and fixed benchmark binary. These
runs retain their own artifact and source identities. The required CI gate
continues to require its original context and coverage checks.

| Screen | Matched work | Instruction and capacity result | Prepared Wasm |
| --- | --- | --- | --- |
| Heavy16 | 19,200 finished workflows, 594,000 steps, 2,418 physical calls, 44,216 trace rows | 95,979,379,853 → 96,002,430,549 replicated instructions (+0.0240%). Both used 504,365,056 Wasm bytes of capacity, 0 stable bytes, and 11.4 s p95 latency. | 2,396,001 → 2,420,337 bytes |
| Crypto | Two 100-operation samples each of SHA-256, BLAKE3, ChaCha20-Poly1305 sealing and Ed25519 verification | All eight samples matched instructions, heap-page charges, heap capacity and reply digests. | 3,815,877 → 3,826,679 bytes |
| Compression | 22 LZ4 cases, two samples each, plus 8,128 correctness vectors | All instructions, heap capacity, page charges and byte outputs matched. | 352,329 → 363,749 bytes |
| Collections | 55 operation rows and four population rows at 128 vertices | Instructions, capacities and all measured page charges matched. | 448,274 → 459,491 bytes |

Heavy16's two checked-in canister wrapper changes preserve its large history
reply contract and include the root admission policy. Both builds used the
same generated workflow graphs and equivalent compiler settings. The
full trace audit and maintenance tail ran on both sides. The crypto screen
covers its four configured algorithms. The strict gate flags other changed
package paths outside that screen.

Common-host result SHA-256 digests are Heavy16
`e73fde09d94f1373f3c9bd9b5d8b36818284d5e1d55f7959ea3cbc709c77ff94`, crypto
`a659d39764a4bea514c9e238f7e5cdb00328e1761b5ee50f80da77559e930b8d`,
compression `1f5eec387cca5c9a2e470c9e9761aea8283b6aedbefb5e0f934841cd41d909be`,
and collections `edbae048e1ac888c0f430af6388ad72a85c8f6fbdee04ce063bc3dc5126a8031`.
[Comparison policy](../../../../docs/ci-benchmarks.md#baselines-and-summaries)

## Package and tools rehearsal

Full staging verified 61 Cargo archives and 1,785 exported tools files at
`3dc7d8f5b1007f680bf4d207cf9671586fb9c1e6`, the merge ref after the three
fixture repairs. Quickstart installed from the staged archives and the
packaged host retained all 34 scores through KEEP and accepted fresh writes
on the public consumer PocketIC pin. A separate inventory of locked registry
dependencies, including versioned dev dependencies, found 133 edges across
10 acyclic upload layers. The Takt generator is in the last layer.

The release receipt SHA-256 was
`87b8e95c45e2a08939d9c6961469f4824024a5bf9f286dfb98a9599e9f96ec71`, and
the archived tools bundle SHA-256 was
`dd7739dc007b65db81907d07008ecfebe7b04f20cfece9ec7e693a0b02ed21ee`.
This was a local staging run prior to licensing and public distribution.
