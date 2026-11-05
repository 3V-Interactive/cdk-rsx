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
pins also cover those branches.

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

The dated [independent review](reviews/astra-foundation-20261104.md) records the
original baseline. At this checkpoint the diagnostic rejects its Kani omission
and still reports the open Creusot inner-goal omission. Exact fresh Coma goal
enumeration is the next repair; the original 148-file inventory alone does not
provide it.
