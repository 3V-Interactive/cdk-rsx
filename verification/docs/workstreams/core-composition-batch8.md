# Full-core composition replay — batch 8

The frozen page-pool core at Newstack
`af6f967362a299ec973c89d5b7cfaec813c1a678` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` passes a fresh complete SMT replay:
**197 reports, 779 independently inventoried main/imported goals, 3,168 closed
leaves and zero open leaves**. All 18 controls in that frozen default runner
also satisfy their exact rejection gates. This closes the integrated core's
fresh producer-replay gap; it does not establish a complete allocator or Store
theorem.

## Frozen qualification

The unchanged command was `python3 verification/tools/creusot.py run`, including
its complete default control sequence. Creusot remains
`65349025c67e69fcd7479f1f420fa5904f69bc27`, with immutable Nix wrapper
`6jsb7a72jzazhdgzpil4sh0w75lk8a70-creusot-wrapped`. Strict
`--erasure-check=error`, the ordinary five-second/1000-MB prover policy,
depth six, existing solver selection and corrected authenticated Kani backend
remain unchanged. No partial, interrupted or process-timeout result is counted
as a proof.

Counts below are **reports / main-and-imported goals / closed leaves / open
leaves**. Every logical control leaves exactly its designated main subgoal open;
all other main/imported/support goals close. Each erasure control has child exit
1 with its exact designated strict-erasure diagnostic and no SMT report.

| Action | Ignored output ID | Accepted population |
| --- | --- | --- |
| Full positive | `creusot-20261106T020426Z-48876649` | 197 / 779 / 3,168 / 0 |
| `claim-completeness-erasure` | `creusot-20261106T022632Z-e495fac9` | Exact erasure rejection |
| `claim-zero-omission` | `creusot-20261106T022737Z-e813e750` | Exact erasure rejection |
| `claim-zero-erasure` | `creusot-20261106T022841Z-f3312031` | Exact erasure rejection |
| `erasure` | `creusot-20261106T022946Z-9a320ea0` | Exact erasure rejection |
| `claim-erasure` | `creusot-20261106T023049Z-1600014d` | Exact erasure rejection |
| `semantic` | `creusot-20261106T023153Z-cea24c4e` | 1 / 1 / 8 / 1 |
| `claim-chain-run-model` | `creusot-20261106T023404Z-3bbf2eb9` | 2 / 7 / 14 / 1 |
| `claim-chain-free-model` | `creusot-20261106T023622Z-405dbd93` | 2 / 3 / 20 / 1 |
| `claim-chain-success-model` | `creusot-20261106T023842Z-8bbf2e79` | 2 / 7 / 12 / 1 |
| `claim-root-frame-model` | `creusot-20261106T024052Z-9410a668` | 2 / 7 / 14 / 1 |
| `claim-skip-model` | `creusot-20261106T024307Z-25bcc156` | 2 / 2 / 1 / 1 |
| `claim-exhaustion-model` | `creusot-20261106T024519Z-213e316a` | 2 / 3 / 19 / 1 |
| `payload-bound-model` | `creusot-20261106T024739Z-9b0e9d1b` | 1 / 1 / 2 / 1 |
| `dirty-handoff` | `creusot-20261106T024948Z-672a52bc` | 1 / 4 / 17 / 1 |
| `count-model` | `creusot-20261106T025209Z-c3dc8f89` | 2 / 2 / 1 / 1 |
| `ceil-model` | `creusot-20261106T025402Z-dd5470f0` | 1 / 1 / 2 / 1 |
| `equality-model` | `creusot-20261106T025610Z-3354223e` | 2 / 2 / 1 / 1 |
| `option-equality-model` | `creusot-20261106T025817Z-a92ada5a` | 1 / 1 / 1 / 1 |

Each of the 19 actions freshly executes all seven native bridge suites:
`equality`, `equality-negative`, `option-equality`, `count-ones`,
`count-ones-negative`, `ceil32` and `ceil32-negative`. All 133 suite records
were reconsumed with their exact producer inputs, staged bytes, report/log
digests, expected exits, semantic assertions and required covers. Compiler
identities and recorded derive-expansion digests across Kani, Creusot and the
pinned product compiler also pass. These explicit cross-verifier imports retain
their existing trust boundary; no shared proof kernel is claimed.

Final independent reconsumption checked every action's 46 source/tool inputs,
33 staged inputs, original receipt, exact single staged control mutation,
authenticated binaries/configuration, complete saved Why3 goal inventories and
exact report population. The positive covers all 197 declared checked core
theories. The complete crate still has **217 theories**: the unchanged 20
original-derived files/25 goals remain unproved and isolated from checked
clients. No new positive frontier failed in this replay.

After a session resume, supervision authenticated the existing Python driver's
PID 740659, executable, command, cwd and 6 November 02:04:25 UTC start. All 18
terminal acceptance markers preceded observed driver disappearance, with no
refusal. The lost outer tool session leaves the driver's outer Unix exit status
unavailable; individual child-exit, diagnostic and report gates completed, and
the artifacts above were independently reconsumed. No duplicate proof was
launched. Both owned runner locks were released and no owned qualification job
remained before this documentation was edited.

## Complete translation comparison

The historical translation-only output
`creusot-20261105T231226Z-b1969d55` belongs to Newstack
`36f36a66e1b7a45c6f80247db8817564de91e173` and SDK16 above. Exhaustive **raw
byte comparison of every `goal-inventory/**/*.why` file**, keyed by its relative
path, finds 209 identical theories, six changed, two new and none removed.
No source-location normalization or sampling is used.

The six changed printed theories are the committed Runtime wrapper, specialized
committed claim, fresh Store admission, owning committed-claim caller, owning
initialization/install caller and validator. The two new theories are
`claim/chain_alignment_one` and `claim/chain_singleton_run`. The fresh full
positive proves every current checked theory, including all eight changed/new
ones; the historical translation is not relabeled as a fresh SMT run.

Later source changes retain their own qualification. In particular, the caller
and internal-control repair at `fb091872053c822f7ac74cd674c33e61c294c76d`
is separate from this frozen `af6f9673` execution. This record does not claim a
new full-core run at a later integration HEAD. Source-only reviews likewise
retain their recorded source identities and are distinct from these actual
proof results.

## Scope and retained boundaries

The [page-authority scope](../page-authority.md),
[composition limits](../composition.md) and
[claim-chain contract](claim-chain-batch8.md) still apply: conditional native64
little-endian partial correctness, named physical/provider and permission laws,
trusted primitive/standard-library contracts, compiler and pinned verifier/SMT
semantics. Fixed borrowed-image owning witnesses do not establish universal
built-in provider admission, moving growth, Wasm authority, general payload
ownership, arbitrary allocation histories or a complete upgrade/Store theorem.
Overlapping producer, model and native populations are not added into a coverage
percentage.

No SDK implementation, runtime representation, product instruction path, tool
pin, solver budget or upgrade policy changed. No performance measurement is
claimed. The confirmed runtime-fix counter remains **2**. Generated logs,
translations, reports, receipts and reconsumption output remain ignored for
integration review; only this authored note is committed.
