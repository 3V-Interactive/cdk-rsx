# Paper collection actual-canister fixture

This standalone wasm64 canister qualifies the thirteen experimental paper
collections together, without changing Minima, Nyxus, Hylix or Store. It uses one
physical Minima Arena and one private root-attached lab owner. The root contains
only its child attachment and startup/restoration wiring. The lab's complete
`memory/v1.rs` owns descriptors, immutable configuration, snapshot identities,
partial Rateless symbols and graph flush state. There are no migrations, journals,
secondary stable-memory allocators, borrowed values across await, or public
persistent containers. Public methods use bounded Wire: 128 request bytes,
8 KiB response bytes and explicit node/allocation/depth limits.

The fixture uses 2,048 exact even-key identities `2*i+2`, admitted in batches of at
most 32 before static construction. Static Ribbon values are a deterministic
64-bit function of the known key index. PHOBIC must map the entire build set
bijectively onto `[0,2048)`; unknown keys are never interpreted as membership.
ZOR retains its mandatory auxiliary. Memento, Breadcrumb and Aeris are coupled
to the exact admitted key interval and one explicitly tracked extra identity.
A delete/reinsert probe uses exact authorization; Aeris receives the complete
backing set before deletion. Filter positives never authorize deletion.

SetSketch uses two overlapping sets (true Jaccard 1/3 before the extra identity).
QSketch uses immutable weight `(key % 7)+1`, pinned with its implementation in the
owner version; baseline weighted truth is 8,193. DDSketch receives uniform positive
observations 1–2,048 and uses exact rational lower-quantile ranks. ExaLogLog uses
P=8. OmniSketch S1 receives unique immutable record IDs and three configured
attributes; conjunction results are checked against both exact source records
and an independent JS reconstruction of all 72 bottom-64 sample cells. The
sample estimator is approximate; the fixture's exact sample-result oracle does
not make its answer exact or qualify S2 deletion behavior.

Rateless uses source IDs `[0,96)` and target IDs `[32,128)` with distinct saved
snapshot versions and a common checksum seed. The exact signed difference is 32
source-only and 32 target-only identities. One endpoint call advances at most
its admitted work budget and returns phase/progress. It never discards unresolved
work. Unmeasured completion is bounded by 1,024 driver calls at 4,096 work units;
the bound accounts for separate source, target and decoder phases. Captured
32-call rows are progress trajectories and preserve every reply/work/status;
they are not complete-inventory cost claims.

The graph is an exact 64-vertex undirected path. Prefix cuts have one known
crossing edge, so its level-zero singleton must be recovered and checked against
the exact graph. Measured queries construct their bounded vertex-prefix array
inside the endpoint and reuse slices; they do not allocate a temporary vector
for each cut. This preparation cost remains inside complete endpoint measurements.
After the committed extra edge closes the path, each returned
candidate is independently checked for exact presence and cut crossing;
NoSample remains inconclusive. A real partial durable group flush and a
nonterminal decoder with a stored received symbol cross KEEP before completion.
Aeris's rooted adaptation probe uses exact keys 272 and 901 with absent query
277 (q=8, remainder=2, range=16, seed=99); a confirmed false positive is refined,
then the negative query and both positive members are verified after KEEP.

## Build and native checks

Use the pinned compiler and canonical builder from the repository guide. Use
one leased target per active builder. Root integration owns actual builds/runs;
these are the three artifacts required by the runner:

```sh
source tools/env.sh
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path benches/minima-papers/Cargo.toml \
  --out-dir /absolute/new/good --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path benches/minima-papers/Cargo.toml \
  --out-dir /absolute/new/reject --features reject-contract --offline --locked
python3 cdk-rsx/ver1/tools/build-app.py --manifest-path benches/minima-papers/Cargo.toml \
  --out-dir /absolute/new/io --features io-counts --offline --locked
cargo test --manifest-path benches/minima-papers/Cargo.toml --offline --locked -j8
node --test benches/minima-papers/*.test.mjs
node benches/minima-papers/run.mjs --self-test
```

The native integration test instantiates the real root and owner, seeds/builds
all thirteen collections, validates the MPHF bijection, signed Rateless result,
adaptive refinement, deletions and rejected/replaced static owners. Native
performance-counter values are explicitly zero. These tests do not establish
actual canister rollback, KEEP, memory charges or throughput.

## Actual gate

Use the existing pinned measurement session/client infrastructure. This runner
has its own artifact/interface validator because the original Minima runner
expects a different actor interface; canonical receipts are still checked by
`verifyBuild`. It never accesses the user-owned computation/memory document.
Install and KEEP submit the verified raw Wasm bytes, and the installed module
hash must match the canonical raw-artifact hash. The initial `ic-v1` attempt
stopped before workloads because a gzip submission hash was compared with the
raw artifact hash; its failure evidence is preserved separately.

```sh
node benches/minima-papers/run.mjs \
  --artifact /absolute/good --reject-artifact /absolute/reject \
  --io-artifact /absolute/io --out /absolute/new/results \
  --pocket-ic /absolute/qualified/pocket-ic
```

The primary artifact compiles software I/O counters out. Thirty-two bounded
scenarios each warm once and capture 32 separate fresh update executions with
varied keys/predicates/progress. Set/Q/Exa estimate and joint rows request one
estimate; duplicate-observation rows request 32 keys. Every primary reply is
retained with its input for independent checksum, estimate and counter auditing. Complete endpoint
instructions, body Counter0, page-access charges, accessed/dirty heap regions,
cycles and diagnostic host-window elapsed time are reported separately. The host
window includes client transport, per-reply Node oracle checks and serialization;
it is not per-call IC execution latency or throughput. There is no no-op
subtraction or assertion of zero forwarding-wrapper cost.

One bounded primary-artifact instruction profile per family is paired with an
ordinary capture of the same logical work. Rateless is reset to the same initial
phase outside both captures. The paper-specific extractor requires complete
instruction/block/API/page evidence, reconciles their totals and rejects missing
or inconsistent ledgers. The pinned observer separately bounds physical Wasm
stack attribution; `stackDetailsTruncated` is retained and `stackAttribution` is
explicitly `partial` when that limit is reached. Complete instruction ledgers
remain required in that case; partial stacks are never described as complete
source-level attribution. Profiles retain the observed observer/artifact delta,
including any layout effects; the
delta is never subtracted from primary totals. Profiles use count one, not
4,096-unit completion or 32-key whole-image mutations.

The `io-counts` companion uses the same frozen Data/application work with
software collection-provider counters enabled. It supplies one separately captured diagnostic sample per scenario, using the
first primary input and the configured count/budget. Its instruction costs are kept separate. Counts cover payload
spans/calls through `Storage.read/write`; `Arena.allocate` performs growth and
initialization outside those wrappers, so these are not exhaustive IC stable API
counts. Repeated reads can lose execution-local first-read eligibility, and each
physical execution resets page tracking. The primary artifact's zero count
fields mean uncollected, never no I/O. Actual profile API ledgers are separate.

Setup occurs outside primary windows. Static construction plus initial graph/adaptive-probe setup gets its own
combined complete capture. Memory inspections before population, after population and at the end
report IC capacities/accounting separately from live owner-block reservations;
retained metadata, physical block zero, free high-water stable capacity and host
RSS are not conflated. Harness sources and dependencies are pinned separately
from compiled guest receipts, allowing host-only integration after guest freeze.

The gate also checks same-Wasm KEEP with pending progress, wrong-contract
rejection before opening the lab, expected static-builder rejection, mutation
and static-replacement trap rollback, authorized deletion/reinsertion, committed
refinement, committed replacement and a fresh disjoint Omni record plus graph
edge across another pending-flush KEEP. Exact results and sampled statistical
results retain their distinct contracts. The owned PocketIC session always
closes, including failures; failures retain completed evidence and never produce
a PASS result.
