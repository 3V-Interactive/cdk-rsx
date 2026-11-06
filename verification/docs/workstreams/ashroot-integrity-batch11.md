# Ashroot scalar integrity, batch 11

B11-J began at factory `af8769d8215f8a2f1d205a8522dfb108334f1daa`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Qualified producer:
`19d812fdeba0cf1b49b0bf65790d95cdc7853958`, unchanged SDK. Integration
independently readmitted all eighteen original artifacts before this notes-only
closure. No SDK or application runtime source changed.

The [runner](../../tools/ashroot_integrity.py) selects complete actual
`Database::mutate_locked`, default `RowStorage::edit_with`, mode checks and native
gate begin/finish. It selects actual `Change`, `changed`, `project`, `apply`,
Unique's ordered macro with its literal flag true, Foreign prepare/commit and
the closed two-element Cons/Nil prepare/commit chain. Source-known schema
metadata is a concrete two-index declaration; actual Foreign TARGET and actual
has_target decide the self-reference preflight branch. Canonical reconstruction
binds the original sources and every concrete associated-type substitution.
This source specialization is explicit, not a whole-crate generic refinement.

The fixture has three complete u8 primary identities, arbitrary sparse u8 unique
keys and parent bytes, plus two symbolic neighbor rows. Initial rows are valid,
unique and coherent with both indexes; their FKs have live targets. These are
checked input premises, not a promise to repair corrupt old indexes. Pure
resource-free projections use the same row fields for preflight and commit.
One-step preservation composes only within this finite cardinality. The existing
database gate remains held through the complete synchronous operation; its
acquisition and arbitrary application callbacks are not proved here.

The [effect embedding](../../proofs/ashroot-integrity/contracts.rs) supplies exact
lower row get/put, ordered insert/remove/conflict, scope/backend read/write and
parent-presence contracts. Its initialized arrays represent complete finite
logical contents. Each index has at most one entry per primary ID; coherence
makes this restriction inductive. Real RefCell loans catch a self-parent read
under a write borrow. The actual default edit algorithm is checked over these
leaves. This does not construct SDK memory owners, implement admission or prove
Nyxus's optimized edit or Hylix/Minima adapters. Scope, permit and handle
carriers supply logical contracts; they establish no SDK admission or physical
borrow authority. The unused foreign Store-error payload is an inert type
projection, with no error-layout or ABI-equivalence claim.

Normal successful writes must install the exact row and outcome, preserve
neighbors and primary/index equality, uniqueness and live parents. Expected
mode/factory/validation/unique/FK/lower preflight refusals preserve logical state
and leave the native gate healthy. The self-insert witness supplies a failing
parent reader: its own new parent is accepted without looking for the old row.
Both backend preparation branches and both self-FK choices are checked.

Fault fixtures force primary-install, postcallback-publication or separate-path
write-open failures after successful preparation. Complete property reports
must show only the exact fatal boundary failing, with the explicit continuation
assertion unreachable and all other safety checks successful or unreachable.
The first two boundaries are supplied lower-contract abort laws; write-open's
boundary is the actual production unwrap panic. IC rollback is assumed, and
native state after a fatal failure is unusable. No local rollback is modeled.

Kani 0.68.0 uses the native64 target, ordinary 90-second harness cap and unwind
bound 4 for the three-slot loops. All pointer, overflow and unwind checks stay
enabled. The
source-declared complete assertion/cover inventory precedes tool execution;
exact semantic negatives and a resealed original-body change supplement it.
Runs bind clean factory/SDK sources, tools, canonical commands, a fixed
environment-key set, actual child exits, inventories and complete shared
checkpoint seals. Audit independently reconstructs those facts. Generated
source, receipts and reports remain ignored.

General cardinality, arbitrary projections/codecs, resource-owning row input,
drop/retirement, Minima workspace release, backend/Store refinements, concurrent
or reentrant calls, await, batches, cascade/delete, migrations and IC/Wasm are
outside this cut. No runtime code or performance result changes here; the
confirmed runtime-fix counter remains two.

## Reviewed qualification

`python3 -B verification/tools/ashroot_integrity.py all` exited 0 at the qualified
producer. Eight positive harnesses pass, including all four scalar dispatch
choices, the constructive self-insert and three lower-refusal paths. Four
semantic controls fail only their exact false claims. Five forced-failure
fixtures fail only their designated boundary, with each explicit postfailure
continuation assertion unreachable. All 45 named covers are reachable; every
other safety check succeeds or is unreachable. The body mutation is refused
before compiler/verifier execution. These counts describe bounded artifacts,
not application coverage percentages.

The original cohort map is
`ashroot-integrity-20261106T232734Z-cohort-2cdd4be1/cohort.json`, SHA-256
`20638a8c2d6074faec329d832d23cdaa22d24f3debe02660426fbdb878eb3532`.
Every suffix below has prefix ashroot-integrity- beneath the producer's original
ignored verification/tmp. Shared checkpoint seals bind the complete originals.

| Component | Original output suffix | Checkpoint SHA-256 |
| --- | --- | --- |
| write | `20261106T232129Z-write-673a8ee8` | `99921a7ad899d8a5b89eff7fb3fa5bf5212e70620196b8dbf90c6afe8d09ddca` |
| read | `20261106T232157Z-read-848aab2d` | `4816dda46647c0eb1cc5eb5aed6e1ce794fa1219853e40891d03eac964216186` |
| self-write | `20261106T232226Z-self-write-457c2c73` | `c0077d371b7275f4490f824fa57dea9631d788fd97b94a9e78c72ce521b95de6` |
| self-read | `20261106T232255Z-self-read-9e5b5337` | `6a6dae5fd576e5d1e1c9b57f137c92818820306c38bc44aa8e798dc128f5ed6a` |
| self-insert | `20261106T232324Z-self-insert-9b8d226e` | `5546c8d135e5124e4a6ca4134c9ac3ac33b7766fd0debaa2384b79fba9f161c7` |
| refusal-write | `20261106T232337Z-refusal-write-6d0d164a` | `66f3e14a962491e95882d1192272b8a6a1aee39fbdafca75b9fab07b3a98818c` |
| refusal-read | `20261106T232407Z-refusal-read-ddb8d6d2` | `7b94aad082941bab536b72f2f2162e42da67dd376b222c99a9a2fdc60ac0cf0e` |
| refusal-self | `20261106T232436Z-refusal-self-4ecabd4f` | `ce9a139339be6349d264d4952e1f8e9da3f105c0f6d6e8fbf8fc5f68a2cf3c1c` |
| unique-negative | `20261106T232504Z-unique-negative-e41492dd` | `11668520a0bcf2a48320015b8dcb380d9f89dbfc7d3473c02d9a79e9495f1921` |
| foreign-negative | `20261106T232521Z-foreign-negative-7780e674` | `e001a3d114bdb13eb02309c7f4c55d06c4184c272dbcf4cccbfe19a7bd011ab3` |
| installed-negative | `20261106T232539Z-installed-negative-46755d53` | `9bdfb896b9f1ce74ffc95a4f685abe64349a968645fe2d3cb21b5a5ba246e91d` |
| self-negative | `20261106T232555Z-self-negative-73b5f066` | `44fd5ae7775e4046771e50578dcbf2a167f9c96c407873ab8451ef4f81807094` |
| fatal-install-write | `20261106T232610Z-fatal-install-write-26441a5d` | `6867fa2de5c0d3c112201fd712b9c3e0ff3bd5a1b1ba5230d05ffee743dd1af2` |
| fatal-install-read | `20261106T232627Z-fatal-install-read-a296b320` | `e649e5f09964d6870779e1a0ba676aa77fefa6a2376b2fa24ee4a29d5b976716` |
| fatal-publish-write | `20261106T232645Z-fatal-publish-write-72e4d244` | `1738e7ca1d4b1fbd44bf74742dfc6facc1f5a8feee042ba8313881303473a32d` |
| fatal-publish-read | `20261106T232703Z-fatal-publish-read-c92eec00` | `34c9daa8a29842650f600776cd4029559dad4350ab373531bdbeebcde3cd0be9` |
| fatal-open-read | `20261106T232720Z-fatal-open-read-f745febc` | `6a649a9b5911a9a49b5c154618f7532eea82e9f2e7b295e4cd7b6bb958feb844` |
| body-control | `20261106T232733Z-body-control-cf41f828` | `a7a2bbd67c3f11581028ebdb49459a6ab1a2c6ce689f520d1be6767f1db25c2a` |

Worker and integration independently reconsumed all eighteen originals: exact
source/specialization, complete staged inventory, pinned tools, fixed environment
keys and values, canonical commands, actual child exits, source-declared
obligations, reports and designated negatives. Worker repeated the full
checkpoint verification afterward. Integration used login:false matching the
producer's recorded environment. No fresh solver run accompanies this closure.

The peer's source/semantic/inventory review passed within the declared scope.
Twelve focused admission tests and three Git hygiene tests pass; documentation,
research-index and whitespace checks pass at closure. Original ignored outputs
remain for integration cleanup; no generated evidence is committed.

Preparatory producer `b33aac2a` returned a successful self-insert solver result,
but admission correctly refused duplicate source locations from generic backend
callback monomorphizations. At `1c1b11d9` the supplied publication law was factored
into one nongeneric helper and preliminary suites returned their expected
results. Peer review then found
missing scope reconstruction and producer-identity retention across tool
authentication. The final producer repairs both, checks exact Unique macro and
write-mode populations, uses consistent static table TypeIds, and reconstructs
complete staging/qualification fields. Synthetic resealed-scope, identity-drift,
stage/inventory and command/environment controls exercise those gates. These
are verification-runner/context repairs; no runtime defect was found.
