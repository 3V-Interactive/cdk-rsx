# Post-quantum crypto after round three

13 December 2026 · Work queue against RSX `de51e050822152e09ce89a65001cd43a07977a5c`

**First make the signature crates installable outside the checkout.** For
stateless clients, keep direct ML-DSA-44 as the reference. For aggregation,
measure leanVM over leanSPHINCS and leanXMSS separately. The current guest
does not verify ML-DSA. Keep leanVM in its private benchmark workspace.
The XMSS verifier and a fast prover do not establish safe stateful signing.

The [installed comparisons](experiments/2026-12-13-pq-ic3/README.md)
and [prover measurements](experiments/2026-12-13-pq-prover3/README.md)
already cover paired verification, scoped storage, matched signed inputs,
both Wasm widths and an opt-in glibc profile. Build on those controls.

| Order | Independent task | First deliverable |
| --- | --- | --- |
| A · release blocker | Test the packaged dependency graph | A clean downstream build and a regression test |
| B · signer gate | Specify durable, exclusive leanXMSS leaf use | A fault-tested state machine and a cost report before any public signing API |
| C · replica cost | Measure and remove remaining proof scratch | Matched direct clean XMSS and proof runs, with page attribution |
| D · prover | Bound memory and report rejected inputs | A fixed-arrival worker benchmark and indexed local errors |
| E · direct verification | Reduce ML-DSA cost for distinct keys | A per-phase profile and an independently checked candidate |
| F · client | Qualify real browser signing and hybrid setup | Worker latency, memory and a separate protocol review |

Start A–D in parallel. Queue E and F as owners free up. One integrator owns
manifest changes, shared benchmark registration and lockfiles. Give each
measurement a separate build directory and run timed comparisons in isolation.

## A. Rehearse a downstream install

**Reproduced on native Rust.** In an isolated Cargo workspace, point
`[lib].path` at each current library, carry over its features and normal
dependencies, and run `cargo check --offline`. Compare the checkout's
`../hash` against the same manifest with only the hash path removed.
All three path controls passed. All three registry controls failed with
`cdk-rsx-crypto-hash = "=0.1.0"` from the local crates.io cache (checksum
`615cc486ba5cf05492fc41512d4e9cbf55f78398fcc0dfe462945f0bb9ea01f8`).
That release has a private `keccak` module. The new
[ML-DSA verifier](../../cdk-rsx/crates/crypto/mldsa/src/verify.rs) needs
`shake128x2_fixed` and its workspace needs `shake256_fixed`. Both lean
families import `keccak256_fixed` and `keccak256x2_fixed`. This test isolates the hash dependency.
A full release rehearsal remains open.

- Coordinate compatible versions of the hash crate and its consumers.
  Check the package closure for the [platform workspace](../../cdk-rsx/crates/cdk-rsx-platform/src/scratch.rs)
  and X-Wing too. Keep unpublished experimental code explicitly scoped.
- Extend the [package rehearsal](../../docs/building.md#rehearse-the-quickstart-release)
  using a disposable registry and a clean consumer with no workspace paths,
  source includes or Cargo patches. Build native, wasm32 and wasm64. Check
  scalar and supported SIMD features, including the default feature set.
- Run a valid and invalid verification plus workspace acquisition from the
  consumer. Inspect the resolved package sources. Produce the version order,
  package list and commands for release review. Leave publication to the owner.

## B. Gate leanXMSS signing on durable leaf ownership

The [verifier](../../cdk-rsx/crates/crypto/lean-xmss/README.md) accepts
a public index. The [aggregate statement](../../benches/crypto/lean-vm/README.md)
publishes key and message, omitting the leaf. Neither can prevent two clients
from signing different messages with one leaf. Pruned test keys also hide
the cost of constructing and maintaining a usable signing tree.

- Specify the invariant that each key and leaf can authorize at most one
  exact message. Separate a signer with explicit entropy from an embedding
  application's durable reservation store. Define the trust assumptions for
  exclusive ownership and rollback detection. A local counter alone cannot
  detect restoration of an older store.
- Prototype behind a research boundary. Commit the reservation before use.
  Persist the signed bytes before release. Retry with those exact bytes.
  Burn ambiguous reservations. On state loss or possible rollback, fail
  closed and require a new key unless an independent authority proves
  freshness. Prefer independent device keys for offline devices.
- Inject failure before and after each durable operation and before release.
  Race tabs and processes, restore stale backups, clone a device, lose a
  write, retry a request and exhaust a tree. Verify emitted signatures with
  the scalar and paired paths and check the invariant across all traces.
- Report key generation, usable leaves, storage, path updates, recovery,
  writes per signature and p50/p95 signing time on native and browser.
  Label pruned fixtures separately. Document any impractical parameter or
  missing trust assumption and keep signing experimental pending review.

## C. Account for the remaining proof writes

At 100 changing leanSPHINCS signatures the SDK's [wasm32 measurements](experiments/2026-12-13-pq-ic3/README.md)
show **1,112 KiB** committed for a scoped proof and **12 KiB** for direct
clean verification with no history. At 400 XMSS signatures the published
comparison has a typed direct path and a clean proof path. The direct clean
control is missing. The [opening table](../../benches/crypto/lean-vm/README.md)
already has caller-owned storage.

A separate integration check on wasm32 recorded the same 208,820 B median
history entry for each 100-claim SPHINCS proof. With the scoped SDK path
alone the warm median was 349 committed 4 KiB pages. Adding whole-handler
stack and free-page cleanup brought it to 72, at 1.43M extra instructions.
Direct ML-DSA went from 85 to 73 pages. These are medians over 24 warm
appends rotating three signed sets, with identical reconstructed records
between arms. The gap includes the embedding code. Attribute it before
changing the allocator or runtime.

1. Add leanXMSS `x2` to the [scratch runner](../../benches/crypto/pq/scratch.mjs)
   and canister. Check both lane verdicts and an odd tail independently.
   Join typed, clean and proof cases by the exact original signed rows.
   Exercise 32, 99, 100, 400 and 500, then sample densely near the measured
   crossover. Use the existing five-window rotation on both Wasm widths.
2. Separate request decoding, transcript, execution verifier, deferred
   opening, stack and allocator effects. Report temporary high-water bytes,
   first-touch regions, committed heap and stable bytes, and the maximum
   live workspace after setup. Run with history disabled and with controlled
   appends. Keep the 64 KiB dirty-region count separate from committed
   4 KiB pages. Include cold setup, warm success, early failure, a false
   deferred claim, and recovery on the next call.
3. Move the largest attributable temporary allocations into bounded,
   caller-owned workspace. Show how to borrow Wire inputs and encode into
   a fixed slice through supported APIs. Test short and misaligned storage,
   capacity exhaustion, byte equality, and cleanup on every normal return.
   Preserve both execution and deferred verification and independent expected
   claims. Rerun the same rows and publish the page savings and instruction
   trade. Any shared runtime change also needs the SDK's Heavy16 controls.

## D. Test the prover under load and make failures actionable

The [worker client](../../benches/crypto/lean-vm/fixture/worker.py) already
offers `--retain-heap`. A separate short test used the fast worker, four
processes with eight physical cores each, 100 leanXMSS signatures per job,
and 1,200 offered signatures/s. Four 128-job runs used the order
default, retained, retained, default. The same three signed sets
rotated. Each proof was regenerated and submitted in order to a local
two-CPU replica.

| glibc policy | p95 wait for a worker | p95 arrival to update reply | Replies over 2 s | Pool RSS 200 ms after drain |
| --- | ---: | ---: | ---: | ---: |
| Default | 1,902–2,036 ms | 2,391–2,515 ms | 83 / 256 | 951–1,056 MiB |
| Retained | 18–106 ms | 413–585 ms | 0 / 256 | 1,806–1,835 MiB |

Ranges give the two individual run results. The reply interval excludes
signing, group formation and cold setup. At 175 signatures/s with two
four-core processes and groups of 32, p95 was 289 ms default and 327 ms
retained in one pair. Keep retention opt-in. The runs measure a shared
host over seconds and do not qualify sustained capacity.

- Extend the [native fixture](../../benches/crypto/lean-vm/fixture/README.md)
  with scheduled arrivals independent of worker availability. Measure
  32 and 100 at light load and saturation on 8, 16 and 32 cores. Add mixed
  32 → 500 → 32 bursts and a drain period. Compare the default, retention
  and large-job low-memory mode under the same resident-memory budget.
  Test a bounded reuse policy or explicit release at idle. Report cold setup,
  queue, source checks, proving, both verification passes, ordered delivery,
  CPU seconds, peak and post-drain RSS, jobs offered, completed and unresolved.
- In [source checks](../../benches/crypto/lean-vm/fixture/src/corpus.rs)
  and the [worker](../../benches/crypto/lean-vm/fixture/src/worker.rs),
  distinguish invalid signatures and duplicate claims. Today both return
  eight zero bytes. Provide bounded local diagnostics with original row
  indices before sorting, both indices for duplicates, and a truncation flag.
  Keep successful claims and proof bytes identical. Never silently remove
  a row, prove a subset or log the full input.
- Check first, middle, last and multiple failures, nonadjacent duplicates,
  truncated frames and a valid job after each recoverable error. Preserve
  input limits, guest identity, independent claims, source checks and both
  proof checks. Keep deployment and queue policy outside crypto.

## E. Reduce the cost of distinct ML-DSA keys

At N100 the [wasm32 clean baseline](experiments/2026-12-13-pq-ic3/README.md)
takes **36.41M** instructions for one key and **99.93M** for 100. In a
separate integration check using 100 signatures, the authorization phase
took 30.26M, 38.79M and 101.19M instructions for 1, 13 and 100 signers.
Those are single observations including inner decoding. Whole recorded
updates cost 57.77M, 66.44M and 129.03M. Do not infer the matrix cost by
subtracting these totals.

- Instrument sorting, public key decoding, SHAKE expansion, matrix preparation,
  transforms, challenge and verdict scatter in the [ML-DSA workspace](../../cdk-rsx/crates/crypto/mldsa/README.md).
  Optimize the largest measured component for fresh keys first. Compare
  interleaved expansion of independent keys against the existing paired path.
- Measure one, mixed, all-distinct and continuously rotating keys at 32,
  100 and 500 signatures. Include cold, warm, invalid and odd inputs. Require
  independent reference verdicts in original order on scalar and SIMD.
  Report stack, workspace, committed pages, code size and whole instructions.
  If testing a caller-owned cache, cap entries and charge preparation,
  resident bytes, replacements and churn. Each prepared key costs 20,544 B.
  Keep signature results out of the cache.

## F. Measure the actual browser and qualify hybrid setup separately

- Extend the [browser smoke test](../../benches/crypto/pq/browser/README.md)
  into a dedicated-worker benchmark. Measure module load, key generation,
  import, first and repeated ML-DSA-44 signing with fresh caller randomness,
  verification, transfer and main-thread long tasks. Report p50/p95/p99,
  memory growth and exact bytes with scalar and SIMD builds. Check independent
  verification, malformed inputs, cancellation, reload, loss of entropy
  and secret teardown. Include a mobile-class device when available and
  label desktop emulation. Request independent review of compiled secret
  operations before recommending production signing.
- [X-Wing](../../cdk-rsx/crates/crypto/xwing/README.md) already supplies
  a draft KEM. Select and document a reviewed authenticated protocol before
  proposing a client API. Require interoperable vectors, authenticated key
  and role binding, transcript agreement and key confirmation. Reject wrong
  identities, cross-context messages and failed confirmation before use.
  Separate setup bytes and CPU from subsequent record costs. Keep this
  decision independent of the signature and proof experiments.

## What to return

For each task, report the exact source and artifact hashes, commands,
matched inputs, measured deltas, rejected candidates, remaining assumptions
and checks that did not run. Follow the [crypto contributor guide](../../cdk-rsx/crates/crypto/AGENTS.md).
Keep raw traces and generated artifacts in ignored storage. The integration
figures above are leads for controlled SDK tests. They used a pinned
wasm32 image (`a47263449325730d0300c9d198b6c1a66ed1ffbadfed160e29a831b6a43e49b5`)
and native worker (`3c8059132ce3452c6036230596c0ce48d9a38bba66881b3f9c06471a94f52315`).
The relevant Wasm sources at `a01c05dff` and worker sources at `667860d3d`
matched the respective source directories at the revision above. The
integration used prebuilt artifacts and synthetic records. Rebuild and
requalify each new candidate.
