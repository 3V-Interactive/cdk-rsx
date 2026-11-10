# Report obligation inventories

The Kani result gate requires the authored semantic assertions and named covers
for each harness, including explicitly listed helper functions. The reviewed
[source manifest](../tools/kani_obligations.toml) pins complete proof files;
[the reader](../tools/kani_obligations.py) extracts macro expressions and source
locations independently of verifier results. A source deletion or replacement
requires an explicit manifest review. A report deletion, replacement, duplicate,
wrong source location or unsatisfied cover is rejected. No successful report is
used to learn the expected inventory.

Required semantic assertions must be `Success`, including assertions in helpers.
An `Unreachable` result for one of those assertions is refused even if other
assertions succeed. Negative suites additionally admit their single designated
`Failure`, with the original exact negative-control checks still enforced.

The manifest is a reviewed helper selection, not an automatically proved Rust
call graph. The reader supports the direct assertion/cover macros used here and
rejects unsupported local macro definitions and nonliteral cover labels. The
owner-equality matrix uses nine explicit covers so the inventory requires no
macro-expansion model. Wasm64 helper instantiations have three explicit excluded
assertions in branches removed by the `SMALL=false` specialization. The source
pins also cover those branches. Each slab bump wrapper passes `from_free=false`;
its free-chain sentinel assertion is explicitly excluded, while remaining
mandatory for each reuse wrapper. Those are the five reviewed exclusions.

Unregistered suites fail closed before a verifier is launched. In particular, experimental function-contract
instrumentation and the unregistered full-history research harnesses cannot use
the report gate to claim qualification. Their existing semantic/tool limitations
remain. New harnesses must add their source and helper selectors to the manifest,
then receive fresh qualification. Runners include the reader and manifest in
their before/after input hashes.

Compiler-generated safety checks are not enumerated by this source inventory.
Every supplied UB, unwinding and other safety result must still satisfy the
existing status checks, and a negative control must fail only its designated
assertion. This repair does not authenticate the installed tool or establish
that the backend emitted every possible safety obligation. Those are separate
trust boundaries.

The first repair checkpoint was checked with fresh isolated runs of all seven
equality/count/ceil bridge suites, both stable direct suites, both stable adapter
suites, both physical-window suites and both platform suites. The 113 Python
tests include source deletion/replacement/missing-file controls and report
deletion/replacement/duplicate/wrong-location controls, including helper
assertions. Other registered allocator suites still require fresh integration
qualification after their new gates are merged.

The stricter reachability gate subsequently passed fresh buddy bitmap, split,
page-bin, slab-link and slab-slot suites: 17 positive harnesses, plus the slab-slot
negative control. The first strict slab-bump run exposed its constant-false
free-chain branch; after the explicit source-reviewed exclusion, both slot
harnesses passed. The hinted slot research suite remains unqualified by this
checkpoint; registering its source inventory alone is not a successful proof.

Creusot now runs translation-only, independently enumerates the generated goals,
then runs prove-only against that same translation. The pinned Why3 Coma parser
and VC generator resolve the explicit package imports; `why3 prove
--print-theory` exposes the resulting goal declarations without invoking a
prover. The [report gate](../tools/creusot_report.py) admits only the current
single-`Coma` printer format and compares the exact per-file goal-name sets.
Names are derived before any `proof.json` exists. The existing authored
file/main-goal map still fixes the intended proof scope; it supplies no imported
goal counts. Translation files, explicit imports, Why3 executable and
configuration are content-rechecked after proof search. The runner also checks
the staged Rust sources and reauthenticates its pinned binaries.

This depends on the pinned Why3/Coma implementation and its default standard
library producing the correct VCs, and on the reviewed printer-name mapping.
It does not independently verify the frontend, axioms, SMT certificates or the
number of children a proof tactic ought to generate. Each supplied proof tree
still receives the existing strict prover/tactic/open-goal checks.

At the second repair checkpoint, a fresh baseline translation independently
enumerated 148 scoped files and 519 goals. Those numbers are observations, not
acceptance constants. A focused fresh `word_proof` proof contained both its main
goal and imported `vc_read_proof_B`; deleting or replacing that imported goal was
rejected. The 124 Python tests at that checkpoint also cover changed, missing and
added translation/import inputs, duplicate goal identities and absent source
inventories. No generated report or inventory receipt is committed.

The dated [independent review](../../research/verification/reviews/astra-foundation-20261104.md) preserves the
original source identities and findings. Its reusable
[omission diagnostic](../proofs/toolchain/report_inventory_diagnostic.py) now
exits successfully only when both incomplete synthetic reports are rejected.

The frontend qualification runner uses the same fresh inventory before its
prove-only stage. Its migrated caller passed all 22 logical proof files and 17
designated rejection cases, plus five explicitly translation-only functions.
The separate closure fixture also passed ten strict erasures and eleven
designated rejections; its command still makes no logical helper-proof claim.
Caller regression tests reject imported-goal deletion/replacement in positive
and wrong-tag cases, changed translations, missing inventories and an extra
report hidden under a duplicate basename. The caller audit found no additional
legacy report-validator calls in the reviewed worktree. The unit suite at that
checkpoint contained 129 passing tests.

The final fresh integration at factory
`7e4b318af15c9f90ed882edbd4f05a2f484ffe43`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`, passed all 148 page-pool reports,
519 independently enumerated goals and 2,064 discharged leaves with installed
tool authentication. The native matrix passed 43 positive harnesses, all 127
required covers and 11 designated negatives. The separate native byte producer
passed seven reports and 32 generated goals. Three standard and four model-mapping
page-pool controls rejected their exact faults. No count above is an acceptance
constant. All 169 runner tests and the two omission diagnostics pass. See
[the integration record](../../research/verification/qualifications/batches1-5.md#fourth-batch-integration) for scope, source
identities and the refused concurrent-lease attempt.
