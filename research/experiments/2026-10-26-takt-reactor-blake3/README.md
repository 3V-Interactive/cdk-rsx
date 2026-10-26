# Takt, Reactor and independent host hash transition — 26 October 2026

Source base: Newstack `f9892f331ff093f9cf934ec9d9491ce2c915e045`, SDK gitlink
`33f54b62b46a6693ff6e193a752e052eaa124884`. Work occurs only in the sparse private
worktree `playground/hash-transition-20261026/takt-reactor`. The source checkout
is 13 MiB, with no private Cargo target, Wasm build or PocketIC instance. The
first attempted full checkout failed on disk capacity and Git removed it;
the replacement uses `--no-checkout` and sparse source selection.

## Application hash inventory

| Location | Decision |
| --- | --- |
| Three Takt generators, `emit::definition_signature` | Use optimized vendor BLAKE3 1.8.7; retain `cdk-rsx-takt-definition-v1\0`, canonical JSON, original state-key order, zero separators and serialized target bindings. |
| RRT/RRts Fourcans `build.rs::source_policies` | Semantic graph-policy identity uses BLAKE3; retain `cdk-rsx-semantic-source\0`, existing version, LE-u64 lengths/count and exact source bytes. This policy is not an artifact provenance receipt. |
| Takt runtime crates | No SHA-256 or SHA2 implementation calls; they consume generated signatures without changing retries, operation identities or execution machinery. |
| Three Reactor runtime crates | No SHA-256/SHA2 application hash calls. No scheduler, queue, payload, response address, callback, timer or memory change. |
| Shared `fourcans-rsx/support/rechain-client.mjs` | Independent pinned `@noble/hashes` 1.8.0 BLAKE3 oracle; require `blake3-parent-payload-v2` and retain the `rc`, parent-presence, optional parent and exact payload frame. |
| RRT/RRts typed `fourcans-wire-verify` binaries | Typed Wire decode/encode assertions only; no algorithm to replace. They remain independent of JavaScript hash/certificate checks. |
| IC certificate trees | Remain protocol SHA-256. The Rechain owner handles the optimized compatible SHA implementation. Host certificate reconstruction stays in the IC agent. |
| Management module hashes; artifact, source, trace, TLC/JAR and fixture provenance | Remain SHA-256 with their existing receipt formats. Frozen Motoko controls/source manifests, adaptations and historical qualification packets remain untouched. |

The Rechain owner separately changes block hashes and replay hashes. The agreed
labels are `blake3-parent-payload-v2` and `rechain:idempotency:blake3:v1`.
This is a fresh prototype installation contract: no legacy decoder, memory
upgrade or migration is added. Application hash identities reset across the
transition. Within an installation, saved requests and retry identities still
remain exact; uncertainty grants no new authority.

Crate manifests in this lane now require `blake3.workspace = true`. The parent
owns all three shared workspace manifests and Cargo locks, and must supply:

```toml
blake3 = { path = "../crypto/algo/hash/vendor/blake3", version = "=1.8.7", default-features = false, features = ["pure", "zeroize", "wasm32_simd"] }
```

The RRT/RRts build-input freshness probes supply that exact vendor dependency to
their temporary tiny consumers. Their output/source receipts remain SHA-256.
The Heavy16 runner checks every declared host dependency, including the newly
direct-pinned BLAKE3 oracle, before any canister is created.

## Checks actually run

- `node --test bench/rechain-client.test.mjs bench/run-io.test.mjs`: eight pass;
  existing dependencies are read through a symlink, with no install/cache writes.
- Python AST parsing of `rrt/tools/run-heavy.py` and both edited
  `tests/build_input_freshness.py` probes: pass without bytecode output.
- `git diff --check`: pass.
- Search of the three generator and Reactor Rust/Cargo source lanes: no remaining
  SHA-256/SHA2 calls or dependencies.

The independent oracle produces definition signature
`7e18273569f8a33a7ecede073ee5e9f99b8090a0a2fe6d1802c675c8dde54345`
for the frozen remote fixture's 888-byte frame. All three existing definition
fingerprint regressions now require those fixed bytes as well as their existing
ordering/semantic sensitivity checks. Host block vectors cover empty payload,
nonempty payload and the distinction between absent and present zero parent.

Rust generator/runtime compilation, actual generator freshness probes, Wasm,
upgrade/recovery and Heavy16 were **not run** in this lane: the parent reserved
shared disk/build resources for concurrent Schnorr qualification. No Rust or IC
qualification or performance claim follows from the host checks.

## Exact Heavy16 handoff

Current wrappers are `rrt/tools/build.py`, `rrt/tools/run-heavy.py` and
`rrt/tools/audit-heavy.mjs`. The runner uses sixteen same-subnet canisters,
thirty 600 ms arrival rounds, 1,000 roots/second, batch 1,024 / 1,900,000 bytes,
500,000,000 instruction budget, concurrency 4,096, callbacks 40, maximum 1,000
rounds, ordinary replica limits and DTS, and complete native-memory tracing.
The runner also finishes the normal publication/maintenance tail and audits it.

Each side must build from its own frozen source and use its own host source root:
the old host verifies old SHA-256 blocks and the candidate host verifies BLAKE3.
Use the same SDK pin, compiler, selected PocketIC bytes, no features, workload
graphs and one exclusive target owner. Build/run sequentially after obtaining
the parent's resource lease. Suggested exact repository-local artifact/run paths
are:

```sh
# Set this to the frozen control checkout of f9892f33; do not reuse old receipts.
hash_control=/srv/shared/code/newstack/playground/hash-transition-20261026/baseline
hash_candidate=/srv/shared/code/newstack
hash_evidence=/srv/shared/code/newstack/rrt/tmp/hash-transition-20261026

# Source each checkout's tools/env.sh and assign a fresh exclusive target first.
python3 "$hash_control/rrt/tools/build.py" --app fourcans \
  --output "$hash_evidence/before-artifacts" \
  --target-dir "$CARGO_TARGET_DIR" --pocket-ic "$POCKET_IC_BIN" --jobs 1
python3 "$hash_control/rrt/tools/run-heavy.py" \
  --artifact "$hash_evidence/before-artifacts" \
  --output "$hash_evidence/before-heavy16" --source-root "$hash_control"

python3 "$hash_candidate/rrt/tools/build.py" --app fourcans \
  --output "$hash_evidence/after-artifacts" \
  --target-dir "$CARGO_TARGET_DIR" --pocket-ic "$POCKET_IC_BIN" --jobs 1
python3 "$hash_candidate/rrt/tools/run-heavy.py" \
  --artifact "$hash_evidence/after-artifacts" \
  --output "$hash_evidence/after-heavy16" --source-root "$hash_candidate"
```

These paths are a handoff, not existing artifacts. Each run must pass its own
`heavy16-audit.json`. Required exact work is 18,000 root workflows, 1,200 child
workflows, 19,200 total workflows, 594,000 graph steps, 202,800 task attempts,
180,000 processed endpoint messages, 27,600 dispatches and 360,000 Wire items.
No reoffered frames, traps, rejected ingress, failed workflows or remaining
queues are permitted. Compare complete and primary instructions/page charges,
physical calls, latency and post-drain memory; record the maintenance tail.
Keep RRT Nyxus and RRts Hylix controls separate. HRRT has no upgrade contract.

No current `f9892f33` baseline artifact was present under Newstack `rrt/tmp` when
inspected. Historical actual-main qualification is recorded in
`research/experiments/2026-10-24-showtime-qualification/evidence/main-heavy16-comparison.json`:
source `67ff7992f6df427aad7dd74466d0f122766fe7e4`, Wasm SHA-256
`b8f7d3992a611f052a323ca0a8ccc4b2be2874e343c4fe2489594f8dc9a968ef`,
PocketIC SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its original artifact manifest path is
`/srv/shared/code/icrustmem/playground/showtime-qualification-20261024/evidence/main-artifacts/manifest.json`
and run audit path is
`/srv/shared/code/icrustmem/playground/showtime-qualification-20261024/evidence/main-heavy16/heavy16-audit.json`.
Those original absolute paths are currently absent. The preserved metadata and
historical build cannot serve as a newly qualified current-source control after
the workspace relocation or this hash transition.
