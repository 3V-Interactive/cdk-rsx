# PR benchmarks

Every pull request runs the [benchmark workflow](../.github/workflows/benchmarks.yml)
against its exact base and head revisions. Builds, targets, dependency caches,
artifacts and PocketIC instances are owned by separate matrix jobs. Eight lanes
run in parallel, with a 45-minute limit each. The suite selections are fixed in
[`config.json`](../benches/ci/config.json); this is a short regression screen,
not a replacement for the complete qualification of a runtime change.

| Lane | Fixed scope |
| --- | --- |
| [RRT Heavy16](../benches/rrt/README.md) | Unchanged full workload: 16 Nyxus canisters, 18,000 root workflows, 594,000 steps, exact-work verifier and complete maintenance tail |
| [Crypto](../benches/crypto/README.md) | SHA-256, BLAKE3, ChaCha20-Poly1305 fresh-key seal and Ed25519 verification; distinct valid 256-byte messages, 100 operations per physical update, two measured updates per case |
| [Compression](../benches/compression/README.md) | LZ4 encode/decode, repeat/random 128/2,048/65,536-byte bodies and the existing five packed Reactor corpora; 32 operations per update, two samples, default Wasm interoperability/canary gate retained |
| [Collections](../benches/minima-graph/README.md) | Bounded sparse 128-vertex Minima graph screen across frozen, packed, paged and delta layouts; two samples, exact query/mutation oracles, no diagnostic profiles or full lifecycle campaign |

The runners measure actual installed canonical wasm64 artifacts. Whole replicated
instructions include actual page charges. Body counters, no-op controls and
host invocation durations do not replace those totals. Heavy16 additionally
reports simulated time, workflow p95 latency, physical calls and grown Wasm and
stable capacity. Crypto and compression report out-of-window heap capacity.
The collection lane reports complete population instructions and populated
capacity, plus per-operation instructions and page costs. Its complete
lifecycle qualification remains in its dedicated runner.

## Read the result

The **Benchmark summary** check prints a compact base → head table and retains
`comparison.json`, `summary.md` and every lane's `report.json` as seven-day
Actions artifacts. A separate trusted workflow updates one PR comment with
those quick statistics and up to twenty of the largest increases. Repeated
runs replace that comment; obsolete head/base results are ignored.

The table reports the worst individual row's instruction change, rather than
averaging different work into one score. Increases over 3% in instructions,
5% in capacity or 5% in simulated latency/time are advisory warnings. Every
warning retains its base and head values. A zero-cost baseline gaining a cost
is flagged explicitly. Correctness failures, missing samples, failed traces,
unmatched source/workload plans or different logical results fail comparison.
An incomplete run never appears as an improvement. The Wasm column reports
actual installed uncompressed module bytes.

The complete raw traces and build receipts are temporary run output, not Git
source. The compact comparison reports preserve source commits, SDK trees,
workload/runner/plan/server hashes and per-row logical-result hashes. Follow the
workflow logs to reproduce a failed lane. A changed benchmark fixture refuses
a direct cost comparison until matched old/new application work is qualified.

## Runtime and trust boundary

CI downloads the exact previously qualified PocketIC executable from the
[benchmark runtime release](https://github.com/Neutrinomic/cdk-rsx-harness/releases/tag/benchmark-runtime-6a9a75ad).
[`setup.py`](../benches/ci/setup.py) verifies SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`
before running it. The executable's original Nix interpreter and runtime
libraries are realized from the signed Nix binary cache, without patching or
changing the measured binary. Its version and compiled charge catalog identify
the execution environment; they do not establish complete IC source/build
provenance. Historical measurements retain their original identities.

The measurement workflow uses a read-only token and no secrets. PR comments
are posted only by the default-branch
[reporting workflow](../.github/workflows/benchmark-comment.yml), which never
checks out or runs PR code. It validates the originating workflow, associated
open PR, current base/head and bounded JSON schema, and regenerates Markdown
from safe identifiers and numeric values. It never publishes Markdown supplied
by a PR artifact.

## Reproduce locally

Prepare the pinned compiler and locked host packages as described in
[testing](testing.md). Use an explicit, exclusively owned dependency cache and
fresh output directory:

```sh
python3 benches/ci/run.py --source-root "$PWD" --suite heavy16 \
  --pocket-ic /absolute/qualified/pocket-ic --cargo-home "$PWD/tmp/ci-dependencies" \
  --output "$PWD/tmp/ci-heavy16-first" --build-jobs 4
```

Replace `heavy16` with `crypto`, `compression` or `collections` for the other
lanes. The wrapper explicitly fetches locked dependencies before offline
canonical builds; it does not mutate another worker's dependency cache. GitHub's
manual **Benchmarks** dispatch accepts full `base` and `head` commit IDs and
produces the same summary without posting a PR comment. See
[measurement](benchmarks.md) for complete qualification requirements.
