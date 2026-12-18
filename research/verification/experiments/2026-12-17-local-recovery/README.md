# Recovering an oversized Takt Local result without skipping a posting

The [earlier prototypes](../2026-12-17-proof-lab/README.md) exposed two
distinct risks. An explicit success could skip the next action. An explicit
refusal could leave a debit from an earlier message. The first was a runtime
defect. The second follows from the IC's message boundaries and matters
even after the runtime repair.

## What the engine retains

The [engine](../../../../cdk-rsx/crates/cdk-rsx-takt/src/engine.rs) now
saves the continuation returned by this invocation before testing the size
of either a success or an error. On overflow it clears any earlier error
reply and blocks the task as uncertain. The existing task fields suffice.
A fitting explicit success consumes the supplied progress and follows the
saved edge. A terminal task still ends its lane. The original handler is
not rerun. An authoritative error uses normal retry and catch rules. A
retry rule that matches the error can invoke a handler again.

Three [native regressions](../../../../cdk-rsx/crates/cdk-rsx-takt/tests/engine.rs)
failed on the original engine. The successor never ran, a retry retained
the wrong error and an ordered join saw `[2,1]` instead of `[3,1]`.
The repaired engine passed all three plus the terminal and refusal
controls. The tests count invocations, change the destination on retry,
run across multiple Store scopes, reject duplicate resolutions and
oversized evidence, and check that direct replay stays disabled.

A generated child request can already exist when its repacked result
exceeds the limit. The event may then arrive before the waiting visit
exists. The [coordinator](../../../../cdk-rsx/crates/cdk-rsx-takt/src/coordination.rs)
retains the notice. The new `resume_for_visit` scans outstanding bindings
on explicit recovery using all fields of the waiting visit key. Missing
and ambiguous keys leave delivery untouched. It requeues a check without
sending a second child request. The [coordinator tests](../../../../cdk-rsx/crates/cdk-rsx-takt/tests/coordination.rs)
compare the original event bytes, producer and destination, including
duplicate wakeups and attempts after consumption. No index was added to
routine scheduling.

## Installed experiment

Two fresh local PocketIC installs started with the same two-action
workflow, a fitting control and separate persistent counters. The first
action reserves an item, the second checks a compact receipt and posts
it. The original client observed the following states.

| Observation | Old reservations / postings | Fixed reservations / postings |
| --- | --- | --- |
| Fitting result | 1 / 1 | 1 / 1 |
| Oversized result and blocked KEEP refusal | 2 / 1 | 2 / 1 |
| Resolve with 2 | 2 / 1, Succeeded(2) | 2 / 2, Succeeded(3) |
| Another overflow followed by error 7 | 3 / 1, Failed(App(7)) | 3 / 2, Failed(App(7)) |
| Drained same-image KEEP and next fitting write | 4 / 2 | 4 / 3 |

The controller-only resolver rejected another principal. Oversized evidence,
direct retry and a blocked upgrade all failed without changing the saved
task or the counters. A drained cross-image upgrade first failed with
different compiler policies and preserved the original state. Rebuilding
at the same path matched the compiler policies, Wire descriptors and memory
geometry. Drained KEEP then succeeded. With the original client, a new
overflow and resolution changed the counts from 4 / 2 to 5 / 3. The old
`Succeeded(2)` record still lacked its posting.

The team repeated the installations and upgrade on the final SDK tree.
Both images included 1,796 SDK inputs out of 2,101 canonical inputs.
SHA-256 over compact sorted JSON mapping relative SDK paths to their
file hashes was `7d65bd573bc26787c9a3070ec2e2b4a264ebdcd25d73eb1002f8aa54c4c836ec`
for the original and `989a23615aa18e0908039c027e803f282bd559de4ca32d31071e5bb091b33176`
for the corrected image. The matched pair of prepared Wasm hashes was
`8be3a4a101272526454e7b1fa769ea785546c891ddc46c68ac92e2feb0fa00d0`
and `51adcf6f76012ba3f577f23c300b61ee17dc08d5fab780ee4e719b4c0890514f`.

An old installation cannot infer the difference between a missing
continuation and a legitimate terminal step. Its own pre-upgrade check
rejects blocked tasks and unconsumed Local replies. Follow the
[predecessor recovery rules](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md#inspect-an-older-storage-limit-block).
Audit old settlements and avoid replaying a committed effect. No migration
or bypass of the predecessor check was attempted.

The IC source review used commit `49a94778d9aff90139cadc4f9c14b98b2aae42a4`
in the separate IC checkout. The relevant paths were
`rs/embedders/src/wasm_executor.rs` lines 1086–1122 and, under
`rs/execution_environment/src/execution/`, `common.rs` lines 1070–1088,
`install_code.rs` lines 1067–1116 and `upgrade.rs` lines 235–245, 294–305
and 566–595. A successful message can commit the reservation and the
block together. A trap discards provisional application state from that
message. A failed upgrade preserves the previous application. This does
not imply rollback of earlier messages or refund of every cycle charge.
The measured PocketIC executable had SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The source review does not identify its build revision.

## Which claims changed in the rehearsals

The [composed graph](../../../../verification/docs/workstreams/workflow-composed.md)
now compares successful recovery with the source graph independently of
the saved edge used for routing. Mutations that drop that edge or invent
a child failed the regression. A deliberately non-idempotent handler
could still write twice after an explicit error and a configured retry.
Use durable business evidence for each recovery.

* Two credit draws shared 10,000 units. The original rule failed after
  24 distinct states with no pruning and also with `--compose-window 1`.
  A failed draw had already paid 6,000. The separate
  `--compose-fault-limit 1` missed that path and printed a warning.
  The revised invariant and progress under lane fairness passed on 458
  distinct states without a fault cap. The team checked 216 native
  histories and seven fresh installs.
* The child escrow graph kept an existing binding and created none on
  resolution. It explored 404 single-parent and 157,588 paired-parent
  application states without either cap. Three controls caught invented
  scheduling, early close and stale evidence. Nine orders ran on PocketIC.
* A ten-canister auction could credit the wrong venue if an operator
  supplied any eligible quote. Recomputing the full ranking from the
  retained book passed 17 checks over 9,168 distinct application states.
  Three witnesses reached matching awards and postings. The graph used
  sibling window one and one fault. With the fault limit removed both
  recovery witnesses were reached, but exhaustive control and application
  safety timed out at 120 seconds each. The two ten-canister installations
  tested real fanout, reply order, stale prices and duplicate handling.
* In the nine-canister treasury, either of two overlapping polls could
  win. Both installed orderings matched five observations on one actor.
  The 18 bounded checks included 152 distinct control and 973 distinct
  application states. Changing the winner during drain, removing the
  reservation guard or allowing only a poll as authority all failed.

The four business prototypes model operator recovery. They expose no
installed resolver. The separate two-action installation exercises actual
overflow and resolution. A matched path does not prove all Rust decisions,
Wasm executions, peers, or eventual progress.

## Direct child rehearsal

Two native Store actors ran a generated parent and child on real Takt
engines with manually driven Reactor exchanges. The parent sent an order
and returned an 11-byte waiting value against a nine-byte logical bound.
The child reviewed order 37 and published a 20-byte notice before the
parent could leave the scheduling visit. Signalling returned `Missing`
and retained one binding and one completion. Supplying the same order
without optional metadata took two bytes. After the waiting visit was
registered, each single-field key mismatch was rejected. Two exact resumes
queued one check. The original bytes were accepted once. A wrong producer
and wrong order were refused. With and without overflow, both endpoints
drained with one schedule, one review and one close.

The same assertions passed with path dependencies and with 28 locked
SDK archives from the final package set. The SHA-256 of compact JSON over
the sorted package name, version and checksum triples was
`0b01bab21286c4565fa1c5c383e3ab7e524b2764df143fec5041c9a71442b6fa`.
This witness covers an explicit recovery call on the correct waiting
visit. It supplies neither automatic resumption nor crash recovery.

## Source and verification

| Stage | Unified source | SDK tree |
| --- | --- | --- |
| Original | `9c23448fb2e9e5690ce1f02fd5e5d184dbb40f35` | `795db920771f2c5c75ec4d3d1841e1ae4bc3dc1a` |
| Saved continuation | `cc736965aec7ec665a2c05f2a12e6eac433e74e6` | `8e5dc0934ac8b6d7ae5291dd1ac4a29bf1c86842` |
| Four packaged apps | `765f2dfd3f74cc998a71d3b84ab3a97caea7691c` | `4cab104565ce072920664906aae43323bfb6b27c` |
| Waiting visit recovery | `fd3136acb58e21fb1767c24c6dda6d5264ca2f49` | `2649fd20696e6e167d5cab6469d060df32321bf7` |
| Solver time allowance | `fa56a15fbee99dfbe00ee433cd43ceea5e56a4f4` | `2649fd20696e6e167d5cab6469d060df32321bf7` |

The four-app stage used 67 local package archives. Its SDK tools archive
had SHA-256 `c45b313cc986f872ea3c75e7c14050c4290a9e5be1938fc7d968cdd3c3e5b63b`
and installed CLI `dd1a4300c7751f1c18363e50ac13b86b40b8dc7a34e887ace04fcd179cf30cb6`.
The final stage used archive `e21b476298b492e3c9e1b8c7b0ab74cefaa3cb8abe5fabd7438bacfe871d8a43`
and CLI `b96e3826efa1528cf7d2ae76561e3116136ebbf387aba67ec81a100d6fe86e0c`.
The [SDK contract inventory](../../../../verification/contracts/sdk.json)
covers 34 native producer scenarios including seven for Takt. Its final
source identity is `ca7f36dfb09cee3c6fd7ccb5c3e354ce838badd056d4bdc3b0e076a5672d9b67`.

The final credit build verified all 29 SDK hashes against this last
package set. The digest of its sorted archive triples was
`14599b5246925b86ea849ad9b792950aa3c464441c61fd0c011d974a9870605b`.
All seven installed cases passed. The CLI reproduced the prior rule's
failure without a fault limit, warned with the explicit limit of one
and exhausted the revised rule without either limit. The embedded
retry runner, retry manifest and SDK inventory in the resulting proof
directory matched the checkout byte for byte.

The root runner passed 16 selected tasks, including the native Takt and
CLI suites, all nine separately selected workflow checks, the owner kit,
the SDK contracts, generated retry controls, source audits and admission
tests. Four more tasks passed on the same SDK tree for Takt authoring,
generator freshness, dispatch pause and side-by-side upgrade. Run the
following selections from the repository root with the pinned compiler,
TLC, Z3 and PocketIC available.

```bash
export RUSTUP_AUTO_INSTALL=0
source tools/env.sh
python3 tools/test.py run --task native:cdk-rsx-takt --task native:cdk-rsx-cli \
  --task downstream:workflow-ops --task downstream:owner-kit \
  --task downstream:sdk-contracts --task downstream:automatic-retry \
  --task authoring:takt --task authoring:takt-generator \
  --task integration:dispatch-pause --task integration:takt-side-by-side
```

In separate clean shells the isolated [retry](../../../../verification/docs/workstreams/takt-retry.md)
and [KEEP](../../../../verification/tools/takt_keep.py) Kani runners checked
existing remote and upgrade behavior. Two runs timed out in `reconcile`
at 180 seconds. The five-harness positive batch now allows 360 seconds
per harness with the same assertions, unwind bounds and covers.
Reconciliation used 179.37 seconds of verifier time on the successful
run. The consumer-facing manual pair retained its 180-second limit.
All six positive retry harnesses passed with 26 covers, and the KEEP
harness passed with six. The three negative controls each failed only
their designated assertion. These harnesses do not prove the Local
handler or its Wasm implementation.

```bash
python3 -B verification/tools/takt_retry.py all
python3 -B verification/tools/takt_keep.py all
```

## Checking recovery without excluding a second fault

With 16 workers and an 8 GiB heap, the unprojected one-sibling
control still timed out at 360 seconds. Its last progress record showed
47,223,847 distinct states and 8,580,726 queued. We inspected the
generated transitions and checked two additional TLC views on copies
of the same model. Both used the same five invariants, one execution,
17 visits, up to two attempts per visit and no optional fault limit.

* Retain matching tickets for every active visit. A detached ticket can
  only retire, which leaves this control state unchanged. Include the
  truth of each invariant in the view. TLC exhausted 423,013 distinct
  states.
* Also represent a finished branch by its result status, parent and
  branch index. Scheduling and join order consult those fields. TLC
  exhausted 2,873 distinct states. Both views caught a dropped saved
  continuation. The event check is vacuous on this auction graph.

For the [business safety view](../../../../verification/docs/workstreams/workflow-composed.md#reduce-a-large-safety-check)
we kept the full owner and the label for a supplied selection. Independent
deliveries read only the owner's requests and receipts. Advancing a task
reads the new observation and the owner. Retiring a detached ticket never
changes that owner. The six safety checks include the exact recovery and
best-credit rules. With sibling window one the search exhausted 27,807
distinct states. With window two it exhausted 1,895,319 distinct states
at depth 40. Both used the same three books. The permissive policy failed
the exact recovery check at both widths. The second negative run used
a separate scratch copy after an interrupted wrapper. All model inputs
matched the completed positive check before changing the policy.
The argument for these reductions was reviewed against these sources.
It does not cover liveness, trace matching, other app adapters, capacity
checks that read the discarded tickets or a general proof of equivalence.

## Heavy16 cost of ordinary execution

The [Heavy16 benchmark](../../../../benches/rrt/README.md) ran on the
original, saved-continuation and waiting-visit revisions above. Each
build used a frozen Git archive, its own Cargo home, a content-keyed
target and fresh outputs. The final candidate rebuilt at the exact
first candidate path. The prepared bytes changed even though the
interface, compiler policy and memory JSON matched, so we measured each
image separately. All three full audits and all five same-image lifecycle
checks per image passed.

Each run completed 18,000 roots, 1,200 children, 594,000 steps including
24,000 Local actions, 202,800 attempts, 180,000 endpoint messages,
27,600 dispatches, 360,000 Wire items and 1,024 blocks. The audits
checked 44,216 rows. There were 2,418 physical calls, 48 simulated
600 ms rounds, no tail rounds and no reoffers, rejections or traps.

| Measurement | Original | Saved continuation | Waiting visit |
| --- | ---: | ---: | ---: |
| Replicated instructions | 94,810,709,622 | 94,810,613,622 | 94,810,613,622 |
| Page access charge in instructions | 47,787,360,000 | 47,787,360,000 | 47,787,360,000 |
| Cycles | 365,378,198,244 | 365,378,006,244 | 365,378,006,244 |
| Accessed / dirty 64 KiB regions | 317,201 / 280,141 | 317,201 / 280,141 | 317,201 / 280,141 |
| Queue / workflow / root p95 in simulated ms | 600 / 11,400 / 12,000 | 600 / 11,400 / 12,000 | 600 / 11,400 / 12,000 |
| Aggregate Wasm capacity after drain | 481 MiB | 481 MiB | 481 MiB |
| Stable memory | 0 | 0 | 0 |

The difference was 96,000 fewer replicated instructions, or 0.00010125%,
all attributed to the timer executor. The root clock starts at durable
receipt, excluding ingress queueing. The memory measurement sums capacity
across the 16 canisters after drain. It does not measure peak allocation.
Heavy16 exercises ordinary Local calls. It does not measure the cost of
resolving an oversized payload or scanning outstanding bindings.

The build used wasm64, default features, thin LTO, opt level three, one
codegen unit, panic abort and rustc `7df81381d027710708209f36b98d11b1c88f8d2e`.
Run the [builder](../../../../benches/rrt/tools/build.py) with
`--output`, `--target-dir`, `--pocket-ic` and 12 jobs. Pass that
artifact, the frozen root, its revision and a fresh output directory to
[the runner](../../../../benches/rrt/tools/run.py). Run the
[lifecycle checks](../../../../benches/rrt/tools/lifecycle.mjs) separately.
The normalized work fingerprint was
`adeba7639540eb8f756b3f15d36594415198f446c9658f9ce4e142f845094dc9`.

The portable benchmark SDK digest hashes compact JSON of sorted
repository-relative path, byte count and file SHA-256 triples for 1,796
SDK inputs. The audit digest uses the 1,882 source rows in recorded
order including absolute paths. All three digest columns use SHA-256.

| Revision | SDK | Audit source | Prepared Wasm |
| --- | --- | --- | --- |
| Original | `3cc2d6a977193fd1c064d9e9f3fb0270f4db8aba90fd2ead29e6dd6685eb7081` | `331d7e1ddd68d62d782ce1ad1ffa43bd77a0e0b4381ea0df7d6463935b199e22` | `d61e09b012e1f9cd5da0a4ac9d424e0f0b7c704c8af3c1e61782c0fe5a395363` |
| Saved continuation | `737ffc3f743080585183cad2726b454d0659fafd847b7b2ffd9e1d8b866a3e99` | `04ef938a80f3d070d85aaebfe80d7a95acb5ea29071dd22873d38c37b89279d1` | `34f7173866353f7cfbcdcbd7076291b88b28d06626771a3365162a356643dc0e` |
| Waiting visit | `8409c411e6508e0dbebf3f6fef9d86beb46ddfeafd0909f95a24f2a6bc92bdd3` | `cb7f186692c65bc086577a431be34c21205ac83b1b54d7c2181eceb4fc2d7c28` | `3546aa9f2b41009420d87da6cdab1caac9b19c0271080f36a30d8aedb1bc36fc` |

The disposable scripts and app notes remain in the original checkout at
`playground/proof-lab/fixed/`, `playground/takt-local-recovery/` and
`playground/takt-child-recovery/`. The maintained regressions and guides
are linked above. These checks do not qualify a release.
