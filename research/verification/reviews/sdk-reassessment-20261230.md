# Reassessment of all 58 SDK findings, 30 December 2026

The original record numbers come from the work ending at
`a10966aae550960c28d07ea104e28d684b462928`. That history remains in the local
stash. The [first shortlist](sdk-shortlist-20261229.md) started from
`v0.1.5` (`732401aa9d9a412398bb26a3b8589161cd480241`). This review starts
at `2b8fd270964958d6d5fddb1335357ba38111f940`, SDK tree
`91ae9a7fdb39ba4ab21788753de6b9c788195b02`. The record counts observations.
For example, 2, 26 and 48 describe outcomes of the same failure. The two
proposals for recovering from partial fleet replacement were withdrawn.

| Disposition | Count | Original entries |
| --- | ---: | --- |
| Corrected in this pass within the scope below | 26 | 3–5, 10, 15, 18, 20, 23, 27–29, 33, 37–42, 44–45, 50, 52–53, 55–56, 58 |
| Already addressed or superseded on this branch | 13 | 2, 6–7, 17, 19, 22, 26, 30–31, 43, 46–48 |
| Open, partly addressed or dependent on an explicit storage contract | 9 | 1, 9, 12–14, 16, 24–25, 51 |
| Policy, unsupported use, visible compile error or withdrawn proposal | 10 | 8, 11, 21, 32, 34–36, 49, 54, 57 |

Of the 26 corrections, 9 belong to generation, derives or the build,
7 to models and proof runners, and 10 to decoding, inspection or live
work. Archive selection also improved in 14. It remains in the partial
group because selection alone cannot settle a refusal.

I used three questions for each finding. Can a correctly built app hit it?
Could a normal application test or proof miss it? Can the SDK fix the cause
without changing a supported installed contract or guessing an outcome?
Source facts belong in the build. Result delivery, payload size, elapsed
time and installed state can depend on the actual execution.

## What still matters most

- **Storage contracts** can miss changes outside the files and typed
  dependencies an owner declares. Freeze the whole owner input, including
  aliases. The affected Minima files contribute to their own source policies.
  Editing the casts alone would also change admission for unchanged 0.1.5
  owners. A deliberate contract transition needs a populated upgrade test.
- **Archive refusals** still leave the transfer pending. The current error
  response has no request identity. A late error for the same destination
  could otherwise release different work. Before enabling a chain, register
  archives that can accept that chain and the largest record.
- **Wire** still needs matching depth rules in the upstream codec and a
  reflection key that distinguishes two types with the same Rust name.
- **Timer delivery** cannot distinguish a pre-entry failure from a trap
  using reject code 5 alone. Retrying both could run a handler twice.
- **Unrecoverable application work** requires an app decision. The SDK
  cannot infer that an unacknowledged effect is safe to forget.

## Finding by finding

“Kept” means the correction was already on the starting branch. “Fixed”
describes the specific change in this review. “Open” marks an unresolved
defect. Other rows state the applicable scope or operational decision.

| ID | Decision | Evidence and remedy |
| --- | --- | --- |
| 1 | Open on wasm32 | Five compile-time checks reproduced loss of high bits when Minima seeds or ranges pass through `usize`. Pin the full configuration in the owner source. Use full-width inputs at the next compatible contract transition. |
| 2 | Kept | A control transition has no task for an operator to resolve. A size failure ends with Capacity and releases admission. No recovery path for hypothetical legacy blocks. |
| 3 | Fixed | A short fixed-array visitor left surplus vector elements for the next field. Refuse incomplete vectors and consume permitted extra tuple fields with the normal decoder. |
| 4 | Fixed | The borrowed byte decoder accepted text as a blob. Borrowed and owned bytes now use the same type and quota checks. |
| 5 | Fixed | Optional subtype probes could leave refuted recursive assumptions behind. Skip speculative work in the decoder and isolate diagnostic probes. |
| 6 | Kept | A future can move between tasks. Poll records the current waiter so trap cleanup cancels the right task. |
| 7 | Kept | Cancellation of another in-flight call must retain its method until that callback retires. |
| 8 | Timer policy | A zero periodic interval can monopolize scheduling. No registration panic, upgrade scan or interval policy change. An immediate one-shot remains valid. |
| 9 | Open | An archive without the new chain can refuse the one pending transfer. Provision the chain first. Clearing a destination-only refusal is unsafe. |
| 10 | Fixed | Normalize integer-valued JSON at the parser. Zero retries, exponential notation and integral versions produce the same Rust as integer literals. A retry limit of 0.5 still fails. |
| 11 | Compiler diagnostic | Some legal graph names can shadow generated Rust identifiers. The app already fails to compile. Improve generated name scoping separately. No reserved-name blacklist. |
| 12 | Open | The pinned Wire codec counts depth differently by shape and direction. A fixed enum needed JS depth 4, Rust decode 3 and encode 5. An optional extension needed 3, 4 and 6. Align the external codec before changing the pin. |
| 13 | Open | Distinct types with the same printed name shared metadata. Switching the generic registry to `TypeId` would impose a new `'static` bound. Preserve borrowed DTOs and require a stable key that works for them. |
| 14 | Partial | Archive selection now checks that the next record fits before choosing a destination. Final refusals still have the identity problem in 9. Retain the exact pending bytes. |
| 15 | Fixed in model | The replica can drop a low-memory alarm during a stop. A stopped threshold crossing and a later live crossing were exercised in PocketIC. |
| 16 | Explicit contract | An unsigned to signed key change through an external alias escaped automatic admission. The existing Store `sources` list detected it with the alias file included. |
| 17 | Kept | On a late wake, a definite refusal follows its failure policy. An uncertain effect stays uncertain. |
| 18 | Fixed | A lowered limit could strand a previously accepted reply. Removed the second size check at consumption. Admission still checks new replies and manual resolutions. |
| 19 | Kept | KEEP ignores a stale queue entry after success overtakes a retry. Live dispatches still require their matching entry. |
| 20 | Fixed | An inspector compared a plain graph signature with a namespace-bound identity. Reuse the engine's binding to recognize the same graph while preserving plain signatures. |
| 21 | Owner contract | Driving the same owner with a different graph can consume work. Use the bound definition and the existing evolution lanes. No recovery queue for mixed definitions. |
| 22 | Kept | A transient management rejection can follow an effect. The SDK preserves uncertainty independently of whether a later attempt could succeed. |
| 23 | Fixed at derive | Serde can send the sole field of a skipped tuple newtype. Refuse the misleading Wire schema at expansion. |
| 24 | Explicit contract | Register count changes behind a QSketch alias escaped inference. Including the existing sketch contract in `dependencies` distinguished the two shapes in a catalog comparison. |
| 25 | Explicit contract | Generic Hylix field and ownership changes can have equal inferred digests. Including their definition files in owner sources differentiated the tested catalogs. |
| 26 | Covered by 2 | Oversized Catch data now ends the visit with Capacity. The composed model includes the terminal failure. There is no blocked visit to settle. |
| 27 | Fixed in model | When backoff crosses the deadline, an operator may still act earlier. A lifecycle witness now reaches that resend. |
| 28 | Fixed in model | Explore a late result while a retry waits or is queued. Track bounded retry consumption per rule. The late-refusal witness was previously unreachable. |
| 29 | Fixed in proof tools | TLC reported success after ignoring an update to a nonexistent field. The CLI and verification runners reject that specific diagnostic, including on witness runs. |
| 30 | Kept and tested | Added a witness for resolving a step while a physical attempt remains outstanding. The starting model already allowed it. |
| 31 | Kept | The composed model respects the retry deadline. Expiry cannot start a new physical call. |
| 32 | Withdrawn | Never reinstall one canister of a live fleet. Upgrade in place or drain and reset the entire fleet. Do not skip peer sequence numbers. |
| 33 | Fixed | A duplicate or unmatched control result cannot become deliverable by waiting. Retire that frame and preserve the first matching value. |
| 34 | Peer lifecycle | Drain outstanding work on both ends before retiring a peer. An unacknowledged frame may already have run. No blanket abandonment operation. |
| 35 | Application contract | A missing or invalid child notice cannot prove an outcome. Replay retained valid evidence where available. No generic operator settlement hook. |
| 36 | Configuration | Ordinary exchanges need two available callback units. Document the existing cost. No new installation guard. |
| 37 | Fixed | Plain resolution with a live mailbox returns `PendingAddress`. The existing `resolve_reactor` operation fences the late reply. Both share the resolution code. |
| 38 | Fixed | A timed wait can be queued after firing and before its next turn. Typed migration now preserves that state and still rejects mismatched continuations. |
| 39 | Fixed in model | Exhausted cycles and differing HTTP responses can coincide. Model both replica outcomes. |
| 40 | Fixed in build | Removed the forced overflow setting in both builders. With checks enabled in Cargo, an installed subtraction trapped on underflow and succeeded before and after the trap. |
| 41 | Build scope | A source link can select different modules with the same set of canonical paths. Reject symlinks under `src` and in local Rust target directories, including a package-root library. See the input limits below. |
| 42 | Fixed at derive | A custom `::bytes` adapter could publish a false blob schema. Infer the documented adapters only and use existing explicit type metadata for others. |
| 43 | Kept for one-shots | A stop can refuse a dispatched call before handler entry. Preserve the pending one-shot when stopping is observable. A start that cancels stopping can still obscure the cause. No periodic catch-up change. |
| 44 | Fixed in build | Reserve the two intermediate Wasm suffixes so an output cannot replace another build's raw or stripped file. |
| 45 | Fixed in build | Both builders ignore inherited Rust wrapper and Wasm linker overrides. The canonical build used deliberately nonexistent overrides successfully. |
| 46 | Kept | The dispatch-time deadline check handles a known error without calling again, including after authoritative resolution. |
| 47 | Kept in model | A rejected automatic backoff date does not constrain an earlier legal manual resend. |
| 48 | Covered by 2 | Oversized Catch data now records one terminal outcome and releases the slot. There is no later success to overwrite an earlier failure. |
| 49 | Withdrawn | Replacement of one live member loses peer state. Keep ordinary callback identities and the fleet rule. No replacement-key table. |
| 50 | Fixed with a limit | Check the encoded topic before creating the address. An oversized inbound topic from an older peer blocks its own message without trapping the entire turn. That message can still prevent a full drain. |
| 51 | Open | Memory pressure before entry and a handler trap can both produce code 5. Retrying both could duplicate work. Leave memory headroom and avoid parsing replica text. |
| 52 | Fixed | A malformed Tripwire route now returns a decode error. The IC entry still rolls back on malformed batches. |
| 53 | Fixed at derive | A skipped Candid field was still transmitted. Reject incompatible skip and directional rename declarations during compilation. A decoded alias can still accept the published name. |
| 54 | Application contract | A handler that always traps can prevent draining. The example blocks an unknown route before mutation. No automatic message discard after a pause. |
| 55 | Fixed at expansion | Use the unescaped Rust method name on the wire and diagnose duplicate Candid methods. |
| 56 | Fixed in model | A transient signing reject may follow completed work. Preserve uncertainty when deciding whether to resend. |
| 57 | Inapplicable | This finding modeled the proposed operator API from 35. The current engine has no such transition. |
| 58 | Fixed in model | Account for the per-message log budget separately from retained bytes. PocketIC confirmed the index gap from an evicted log line. |

## Evidence and bounds

The storage controls rebuilt the catalog with the same owner declaration.
An external key alias changed from unsigned to signed, the sketch grew from
128 to 256 registers and a generic record changed from an integer to a
float. Each unpinned pair had equal digests. The [Store regression](../../../cdk-rsx/crates/cdk-rsx-store/tests/catalog.rs)
and [owner rules](../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)
show how to include the missing inputs. These tests exercise admission.
They do not establish an upgrade from a populated release image.

The IC review used source `49a94778d9aff90139cadc4f9c14b98b2aae42a4`
with local tracing edits. All 97 reviewed file hashes matched. The
PocketIC executable had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The stopped alarm and the log gap were observed on that binary. HTTPS
consensus and signing outcomes were checked against source and models.
The [workflow tests](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/composed.rs)
exercise bounded witnesses. A passing model covers only the modeled
actions, resource bounds and assumptions.

## Verification of the integrated changes

The integrated commit was `c3e65412d560dcb40c5b1a636754dae1ce823385`,
SDK tree `a7d20ebb1f04646702406ef332a9342b5e0d7257`.

- The root harness passed 75 selected tasks and 105 proof source audits.
  Eleven overlapped, giving 169 distinct tasks. These included the TLA+
  suite, native, authoring, tooling, downstream and installed checks.
  All 14 installed RRT tests passed, including retries, cross-subnet
  calls, peer stops and drained upgrades. The source audits check identities
  and proof inputs. The separate Kani runs exercised
  the Takt retry, persistence and KEEP harnesses. Their negative controls
  produced the expected counterexamples.
- The IC service checks covered 7 safety runs, 71 witnesses and 80 negative
  controls. The installed replay matched 40 checkpoints. It also refuted
  permanent deduplication after receipt eviction. All 11 workflow operation
  checks passed, including generated handlers. The ignored-update check
  uses the warning emitted by the pinned TLC 1.7.4.
- The installed overflow test built Quickstart with `overflow-checks = true`
  and a subtraction of two from a caller-supplied unsigned value. It set the
  shell override to false and supplied nonexistent wrapper and linker paths.
  Both builders produced an app that returned 2 for 4, trapped for 1, then
  returned 3 for 5.

### Matched Heavy16 comparison

The harness matched the cached 0.1.5 baseline on workload
`6b48abbdb71daeb106274329769f43fe1a4bd54ab62c2e759e040973bee1ee24`.
The exact source closures were
`53900ae43fff78844b0885710430c3e1f99e0caef9a66878dc382ac87227d13e`
for 0.1.5 and
`e47e08765e01e08da92a73e064588896f73371101c92d658f76a108d861fc308`
for the integrated commit. Both completed 18,000 root workflows, 1,200
child workflows, 594,000 steps and 180,000 endpoint messages with zero
traps and zero rejected submissions.

| Metric | 0.1.5 | Integrated commit |
| --- | ---: | ---: |
| Instructions | 94,812,443,622 | 94,534,783,108 |
| Workflow p95, simulated ms | 11,400 | 11,400 |
| Heap capacity, bytes | 504,365,056 | 504,365,056 |
| Stable capacity, bytes | 0 | 0 |
| Physical calls | 2,418 | 2,418 |
| Prepared Wasm, bytes | 2,436,438 | 2,436,450 |

The comparison passed without warnings. The candidate used 0.293% fewer
instructions on this workload. Most of the difference came from accounting
for heap pages. The result does not predict the cost of other apps.

### Follow-up on build inputs and Candid comparisons

A second review found two cases in the integrated changes. Commit
`4ed7befb6a1c923ce54c6f8599ac5975ae273c55`, SDK tree
`d2af755969378ead7bed9a53b4de3663e42d3c6c`, addresses both.

- A Rust library can put `lib.rs` at the package root. In a Quickstart
  build with that layout, `mod selected;` picked one of two directories
  already in the receipt. After switching the link, `verify` still passed
  and the installed build still returned 2 for `subtract(4)`. Building
  the new selection as ordinary files returned 1. This is a build-time
  restriction on new receipts. Rebuild any older artifact that depended
  on a source link. Verification checks the paths the old build recorded.
  It cannot recover a missing input. The builders do not trace arbitrary
  includes or scripts. Keep supporting files in the declared input trees
  or supply ordinary files with `--source-file`. A package-root `build.rs`
  by itself does not make the entire package a Rust source directory.
- Isolating an optional Candid comparison also discarded successful
  results. Shared subgraphs could then be visited repeatedly. The
  diagnostic path now retains a successful comparison and drops failed
  assumptions. Silent decoding skips the speculative check. A regression
  covers both shared success and a refuted recursive comparison. On a
  twelve-level shared graph the memo retained 26 entries, up from 2.

Both builders refused the linked module in the same Quickstart app and
passed the ordinary overflow test on PocketIC. At the follow-up commit,
all 117 selected checks passed, including all 105 source audits, Candid,
the CLI, the two builder suites, compatibility, release documentation and
static checks. Heavy16 measures the integrated commit above. It was not
repeated after the tooling and Candid diagnostic changes.

### Upgrade evidence and release limits

The two local CLI builds of the same scores app used the same compiler,
target, packages and flags. The only changed tooling input was the CLI
recipe. All 439 Wasm function bodies matched. The data section and the
private compatibility section changed. The raw compiler-policy identities
were `25b6d44bcda677c2110bebdd989733d9a9513cdad7294152f4c71c6b216df8fc`
and `99eafcdcf3e9def3720eae4b3885dbfd50b16300ff2c9bc1b17f9948c50801af`.
Preflight returned `compiler-policy-mismatch`.

Each image separately passed a same-image KEEP with 12 scores and a
subsequent write. An unqualified KEEP from the first to the second trapped
with `root catalog rejected`. All 12 scores survived rollback and the old
app accepted a thirteenth score. This is a rejection control between two
local development builds. No compatibility alias was approved. Publication
still requires [qualification of the exact builds](../../../docs/compatibility.md)
and the [populated release chain](../../../docs/release-keep.md) against
the final archives.

### Repeating the checks

Use a clean checkout at the stated commit and a separate output directory
for each invocation of the [root harness](../../../tools/test.py). With
the pinned environment, TLC jar, prepared Cargo seed and PocketIC binary,
select `--suite tla`, `--suite proof-audit`, `--task downstream:replay`,
`--task downstream:workflow-ops` and `--task integration:rrt-correctness`
for the model and installed checks above. Run `--task benchmark:heavy16`
separately with `NEWSTACK_BASE_REVISION` set to the 0.1.5 commit. Run each
Takt proof driver separately from the repository root.

```sh
python3 -B verification/tools/takt_retry.py all
python3 -B verification/tools/takt_keep.py all
python3 -B verification/tools/takt_persistence.py all
```
