# B10-8 installed migration commit and rollback

Qualified factory: `ab7ae3f220f483b217d84ccb98b0df85a4fb3bfe`; SDK:
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. The implementation began at factory
`3ff940dde800ead055103b39dca945593dc9432e`. These source identities belong to the
original run; this later notes-only closure does not produce fresh execution.
The [proof scope](../../proofs/migration-commit/README.md) separates actual emitted
lifecycle sequencing with controlled callees, native actual Store frame bodies,
source-bound conversion/flush handoffs and the finite installed witness.

The mixed-engine fixture converts one Nyxus root and two owner-local children
under one physical stable-memory capability. Minima retained carriers move
unchanged. Hylix keys, scalar values and nested Blob owners/bytes survive; an
obsolete Blob is intentionally retired and a derived field is added. Failure
occurs after app installation and a completed dirty engine frame. No SDK code,
rollback journal, multi-message migration or compatibility system is added.

Reproduce with `python3 verification/tools/migration_commit.py all --pocket-ic
/home/devbox/.local/bin/pocket-ic`. The runner seals clean source/tool/stage identities,
checks exact inventories and actual exits, and owns its server and short private
state path. Its Kani inventory has one positive harness, one false semantic claim
and one modified emitted-body control; native and installed scopes remain separate.
The installed test is a finite supported same-kernel/compiler wasm64 case.
Resource exhaustion, arbitrary converters, full engine ownership and total
installation/DTS budgets remain unproved. No new runtime finding is asserted.

An initial native staging attempt at `62f41787` stopped at a Rust syntax error:
`include!` cannot expand an impl item. The repaired stage wraps the exact selected
finish method in an external impl block. No canonical artifact or IC result was
produced by that failed attempt.

A second preparation attempt at `0f42e0ea` reached the selected native methods
but stopped at controlled-context name/lifetime typing errors. The corrected
context supplies crate aliases, an explicit static LocalKey loan and the typed
Hylix error constant. These are harness repairs; no SDK change or IC result came
from either failed preparation attempt.

The first formal attempt at `dca65467` rejected an insufficient unwind bound
(4) in the controlled 32-byte catalog equality leaf's builtin comparison. The
harness now declares 40, with all unwinding and safety checks retained. Native
execution already passed; no canonical IC artifact was built in that attempt.

At `cc818036`, the formal positive succeeded with both covers, but its runner
correctly refused the added emitted-guard inventory: the generated function had
been compiled in staged `main.rs`, while its expected assertion location named
`generated/lifecycle.rs`. The inventory now binds the exact staged source and
hash. This failed admission produced no canonical canister artifacts.

Source review of `c1c7190a` found the host's expected error prefix named the
application-update wrapper (`root memory`) instead of the actual static lifecycle
restore trap (`root rebind`). Its first canonical native package build was
intentionally interrupted (actual Cargo exit -2; enclosing builder exit 1) before any
prepared canister artifact. The corrected host matches `root rebind: WrongOwner`,
and the actual `static_canister` post-upgrade body joins the source guard inventory.
Native execution, all three formal lanes and owned server preflight had passed.

The guard inventory connects Actor root upgrade to Store's write/convert/finish,
then Hylix record publication and provider `using`/frame completion. Generated
restore propagates errors before target publication; the static post-upgrade
macro converts that error into an IC trap. The source guards check exact bodies;
only the selected emitted lifecycle sequencing has the separate formal result.


The original `all` run and independent root audit both pass. The audit reconsumed
617 source bindings, 13 exact body guards and 119 sealed artifacts; native
compiler/Cargo/environment identities, 203 dependency files and exact generated
bodies; all formal reports and their source obligations; and each canonical
manifest's 605 sources and 19 outputs (`verifyBuild`: 625 files per artifact).
It also checked the actual PocketIC binary, ELF closure, launcher, smoke instance,
private state, pinned Node, generated Wire runtime and host dependencies. The
audit performed no compiler, prover or IC re-execution.

| Scope | Original result |
| --- | --- |
| Native generation, compilation and controlled execution | All five commands exit 0; ten fixed cases cover emitted init/restore/publication guards, ordinary Store Ok/Err completion, and provider Ok/Err/fatal/discard ordering |
| Actual emitted restore/publication sequencing | Positive exit 0, 163 checked properties including two satisfied covers; controlled callback/app/catalog leaves remain assumptions |
| False semantic claim | Exit 1, 159 properties, exactly the designated publication-on-error assertion fails |
| Modified emitted restore body | Exit 1, 156 properties, exactly the designated lost-callback-error assertion fails |
| Canonical wasm64 cohort | V1, V2 and `fail-migration` builds exit 0; features are respectively `[]`, `[v2]`, `[fail-migration,v2]` |
| Installed lifecycle | Host exit 0; all five exact checks and three exact refusals pass |

The installed cohort checks all 256 keys and scalar values, every 64-byte nested
Blob and its encoded identity, the unchanged top-level Blob, Minima carriers,
slot identities and generations. It specifies removal of each obsolete Blob and
addition of `value + 5000`. Two late failures preserve the complete old stable
image and V1 executable. Success rejects downgrade, accepts populated V2 KEEP
and supports fresh writes. Observed stable capacity remains 458,752 bytes at the
recorded old, converted and fresh-work snapshots; this is no peak-space or
instruction-budget theorem. No SDK code changed and the runtime finding counter
remains 2.

Original artifact map, relative to the preserved worktree
`/srv/shared/code/newstack/playground/verification-20261106-10/migration-commit`:

| Artifact | Original path or SHA-256 |
| --- | --- |
| Qualification | `verification/tmp/migration-commit-20261106T182619Z-73284320/qualification.json` |
| Qualification SHA-256 | `6d662b4cc2f9aa848fb327cf6e39d2e316728108ebd53eefdf71db711da234c3` |
| Installed result | `tests/tmp/migration-commit-5e34029b/result.json` |
| Installed-result SHA-256 | `766fadd900119db3592d6c2d035dea53a16bc39013695bdebcf09a75908a68c5` |
| Canonical companions | Qualification directory, `artifacts/{v1,v2,fail-migration}.*` |
| V1 Wasm SHA-256 | `1672803af00739b051aa0a4c1a769b23ed8f0c213c11fd0ed591848d0efffa29` |
| V2 Wasm SHA-256 | `de7fe044542451370399526ba691f756d47f9152b852f3a7f27cc75ac8b5bdda` |
| Failure Wasm SHA-256 | `d6259eb547b167f75c08355df2de061459df770955026d7127c5d36094fad3fd` |

Five focused runner tests, the host syntax check, documentation check (1,840
links) and research index check exit 0. Owned PocketIC sessions shut down; the
process audit found no process matching either run's paths. Short state parents
`/tmp/rsx-pic-wqrvki59` (qualified run) and `/tmp/rsx-pic-r0w61j65` (interrupted
preparation), each UID 1001 and mode 0700, remain for integration-owner cleanup.
Evidence and worktrees were retained for audit; no source, proof, runner or
fixture changes accompany this closure.
