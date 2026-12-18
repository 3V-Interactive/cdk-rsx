# PR benchmarks

The dependency-driven [Checks workflow](../.github/workflows/tests.yml) runs
benchmark screens when their Cargo or declared host inputs are affected. Tests,
benchmarks and comparisons share the plan and `results.json` described in
[testing](testing.md). The manual [Benchmarks workflow](../.github/workflows/benchmarks.yml)
selects all four screens through that same executor.

These are bounded regression screens. A runtime change still needs the full
qualification appropriate to its semantics. Suite options live in
[`config.json`](../benches/ci/config.json).

| Screen | Scope |
| --- | --- |
| [RRT Heavy16](../benches/rrt/README.md) | 16 Nyxus canisters, 18,000 root workflows, 594,000 steps, exact-work verifier and complete maintenance tail |
| [Crypto](../benches/crypto/README.md) | SHA-256, BLAKE3, ChaCha20-Poly1305 fresh-key seal and Ed25519 verification on 100 distinct 256-byte messages per update, plus the PQ groups below. Each case runs two measured updates. |
| [Compression](../benches/compression/README.md) | LZ4 encode/decode for repeat/random 128/2,048/65,536-byte bodies and five packed Reactor corpora; 32 operations per update, two samples, interoperability/canary gate |
| [Collections](../benches/minima-graph/README.md) | Sparse 128-vertex Minima graphs with frozen, packed, paged and delta layouts; two samples and exact query/mutation oracles |

The additional crypto groups use the same installed build and fresh-message
protocol. Each group starts on a separate installation.

| Input bytes | Operations per update | Cases |
| ---: | ---: | --- |
| 32 | 4 | Paired Keccak-256, SHAKE128 and SHAKE256, ML-DSA-44 verification with fresh or shared keys, X-Wing encapsulation and decapsulation |
| 36 | 1 | Paired leanSPHINCS and leanXMSS verification |
| 6,408 | 1 | Paired SLH-DSA-SHAKE-128s verification of ACVP case 337 with its 141-byte context |

The benchmark canister uses its default features. Its leanXMSS dependency
enables `wasm-simd` for single-signature pairing. X-Wing uses ordinary
decapsulation. ML-DSA charges paired matrix preparation.
The [direct verification benchmark](../benches/crypto/pq/README.md)
separately measures SIMD public-key pairs and scoped scratch. Signing and
off-chain proving have separate qualification.

Coverage admission checks files. For files shared by several implementations,
the performance result applies only to the listed cases. A product edit
outside its admitted implementation inputs reports uncovered/blocked rather than
using unrelated timings as coverage. Broader cases remain available through the
crypto runner. The other 13 maintained benchmark suites have native checks and
explicit optional `benchmark-full` registrations; common IC comparison adapters
are still pending. Selecting those registrations reports blocked.

All four screens measure installed canonical wasm64 artifacts. Whole replicated
instructions include page charges. Body counters, no-op controls and host wall
time do not replace those totals. Heavy16 also reports simulated time, workflow
p95 latency, physical calls and grown Wasm/stable capacity. Crypto and compression
report heap capacity. Collections reports population instructions/capacity and
per-operation instructions/page costs.

## Baselines and summaries

Each selected screen first obtains a successful exact-base result with matching
context from a trusted main-push **Checks** artifact. A missing, expired or
incompatible artifact causes a fresh measurement of the exact base. The base
and candidate each build with their own sources, fixtures and locked Cargo
dependencies. Both run through the candidate's host scripts and locked host
dependencies. The measurement records the host checkout identity and checks
that it stays fixed. It never substitutes arbitrary latest-main results. A clean
same-commit run may use its candidate as an explicit control. Dirty local work
instead compares with a clean frozen base and remains unqualified for a commit.

Comparison requires the same compiler, target, features, profile, flags,
measurement adapter/runtime, host dependency locks, workload and logical case
population. Product source is the variable being tested and has separate source
and artifact provenance. Unequal logical results, work, samples or measurement
context block comparison. Benchmark-only definition changes can establish a new
baseline with **no comparable delta**; simultaneous product/workload changes
need a common valid harness.

Heavy16 keeps the default direct reducer on both sides of the
[Rechain migration](../benches/rrt/canister/src/ledger/mod.rs). The candidate
uses Store's authority parameter and shares its business decisions with the
optional recorded and nested controls. The [runner](../benches/ci/run.py)
pins the complete set of changed fixture files, including the feature
manifest, selector and catalog changes and every new child module. It
reconstructs the expected base workload digest only for that exact forward
migration. Both revisions must still run the complete workload and maintenance
tail. Work and per-canister ledger results must match. The reports retain
their original identities in `comparison.rechainOwners`.

Run [the three-way owner comparison](../benches/rrt/README.md#rechain-reducer-comparison)
with `python3 tools/test.py run --task qualification:heavy16-reducers` for
same-revision measurements of the alternative reducer paths. This optional
qualification uses fresh installations and checks populated KEEP for each
image separately.

When the base predates the PQ groups, the crypto report records their measurements
as `newBaselineRows` without deltas. For the original four cases the runner checks
the shared fixture hash after removing the additive PQ modules, registration
lines, vectors and test-only registry checks. Their logical results and sample
counts must still match. The full fixture hash and every sample remain in the
report. Once both revisions have PQ groups, the entire fixture and all rows
participate in comparison.

**Required checks** and the PR comment print the worst individual instruction
change, Wasm sizes and warnings. They do not average different workloads into one
score. Increases over 3% in instructions, 5% in capacity or 5% in simulated
latency/time are advisory. Each warning retains base/head values; gaining cost
from a zero baseline is explicit. Correctness, source-admission and required
comparison failures fail the aggregate, even if some numeric measurements passed.

Compact `results.json` and summaries are retained as Actions artifacts for
90 days; task logs and detailed run output have shorter retention. Generated
traces, build receipts and raw results stay out of Git. Source commits, SDK trees,
actual Wasm identities and logical-result/context digests identify measurements;
no maintained result index or hash ledger is required.

PocketIC operations have a five-minute host wall-clock allowance, including
polling the result of an accepted tick. RRT correctness cases allow ten minutes,
or fifteen for the cross-subnet case. These deadlines leave room for slow
workers without changing simulated time, work populations or instruction
budgets. Expiry still fails the check; accepted mutations are never replayed.
Measurement sessions use unique directories under the short
`CDK_RSX_BENCH_TMPDIR` root, including RRT. This keeps frozen baseline checkout
paths out of PocketIC's Unix-socket directory. Each session removes only its
own child directory.

## Runtime and trust boundary

CI downloads the qualified PocketIC executable from the
[benchmark runtime release](https://github.com/3V-Interactive/cdk-rsx/releases/tag/benchmark-runtime-6a9a75ad).
[`setup.py`](../benches/ci/setup.py) verifies SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The original Nix interpreter and libraries come from the signed binary cache;
the executable is not patched. Its runtime identity does not establish complete
IC source/build provenance. Historical measurements retain their original identities.

The release download and exact GitHub baseline lookup use read-only tokens.
Build, test and measurement commands run without those tokens. The default-branch
[reporting workflow](../.github/workflows/benchmark-comment.yml) validates the
originating Checks run, open PR, current target base, PR head and tested merge
commit. Stale results cannot replace the comment. It reads bounded JSON as data,
regenerates Markdown from safe identifiers/numbers and never executes PR artifacts
with its write token.

## Reproduce locally

Prepare the compiler, Cargo seed, locked host packages and qualified server as
shown in [testing](testing.md), then use the same selective command as CI:

Crypto also requires Clang with a wasm64 backend. Put it on `PATH`, or set
`NEWSTACK_CLANG` and, if its builtin headers are separate,
`NEWSTACK_CLANG_RESOURCE_DIR`. The harness does not install this compiler.

```sh
POCKET_IC_BIN=/absolute/qualified/pocket-ic \
  python3 tools/test.py run --changed origin/main \
  --cargo-home tmp/dependencies --jobs 4
```

Select `--suite benchmark` to run all four comparisons. For one adapter directly:

```sh
python3 benches/ci/run.py --source-root "$PWD" --suite heavy16 \
  --compare-base "$(git rev-parse origin/main)" \
  --pocket-ic /absolute/qualified/pocket-ic \
  --cargo-home "$PWD/tmp/ci-dependencies" --output "$PWD/tmp/ci-heavy16-first"
```

Use `--history local` or `--history none` to avoid GitHub artifact lookup; an
absent baseline is measured. Outside GitHub Actions a measured base is kept in
ignored `tmp/benchmark-baselines/<suite>/` and reused for the same base commit,
workload, PocketIC binary and measurement context. Editing the adapter or the
workload changes that context, so the base is measured again. `--history none`
neither reads nor writes kept bases. Delete the directory to force a fresh
measurement. Keep the dependency cache exclusively owned and the output fresh. See [measurement](benchmarks.md) for complete runtime qualification.
