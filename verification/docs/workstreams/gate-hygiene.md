# Backend diagnostics and proof-report hygiene

Factory baseline `430ec47887efde032f48b5e6735d3697017f0758`; SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. SDK implementation and verifier
installations are unchanged. These are acceptance-code repairs, not new
allocator theorems or product instruction measurements.

## Kani diagnostics travel with their reports

The previous [reviews](../reviews/astra-foundation-20261104.md) identified
inconsistent handling of the known backend warning `not enough arguments,
inserting non-deterministic value`. That warning says a backend call was
altered by inserting an invented argument. A successful report alone cannot
qualify such a run. Ordinary unrelated compiler warnings remain allowed.

The shared [run consumer](../../tools/kani.py) now requires both a regular
`result.json` and its regular `run.log`, rejects that exact warning after
normalizing whitespace, then applies the existing full source-obligation and
result checks. Common, physical, platform, stable and buddy-step runners all
use this consumer. The pure report checker remains available for solver-free
report fixtures; it is no longer an actual runner's final acceptance path.

Every [comparison producer](../../tools/equality_bridge.py) records both report
and log content hashes. Its consumer requires both identities, checks both
files again and reruns diagnostic/report validation at consumption. Removing
the log, changing even benign diagnostics or supplying the unsupported warning
with a newly matching log hash is rejected. The buddy logical-model runner
also keeps the source producers' diagnostic logs in its before/after content
checks. This remains owner-controlled file admission, not an adversarial
concurrent filesystem sandbox or a proof that no other verifier diagnostic
could ever affect correctness.

Research and experimental results use `EXPERIMENTAL_UNQUALIFIED`, including
registered `*-research` suites. Normal successes and designated counterexamples
retain their distinct status. Unregistered suites still fail before invoking a
verifier. Adding a source inventory does not itself qualify a research result.

## Verus local proof identities

Fresh actual Verus reports reproduced a smaller omission defect: deleting
`word_lemmas::allocated_popcount_prefix` or
`authority::covering_runs_overlap` from `func-details` was accepted despite the
unchanged success summary. This does not show that the real reports omitted
those functions or that an old theorem was false.

The existing reviewed required-name tuples now include every local proof
function and the recursive specification functions that generate termination
obligations: 15 identities for words, 12 for authority. Deleting any required
identity is rejected. Existing whole-crate, obligation-count, proof-note,
version and exact negative-diagnostic checks remain. This is an explicit
source-reviewed manifest, not an independent Verus VC generator or kernel.
Pure imported specifications and external verifier/model correctness retain
their existing trust boundaries.

## Checks

The solver-free regressions exercise benign warnings, wrapped backend warnings,
green reports and designated negatives with unsupported diagnostics, absent or
symlinked logs/reports, changed producer logs, missing log identities, consumer
rechecks, research labels and deletion of each required Verus function identity.

```sh
python3 -m unittest discover -s verification/tools -p 'test_*.py'
python3 verification/tools/kani.py run ceil32 --timeout 90
python3 verification/tools/verus.py run --timeout 90
```

Fresh actual comparison qualification also runs all seven equality/count/rounding
producer suites, requires their positive and exact negative reports, then consumes
the complete ticket with log identities. The mathematical Verus suites retain
their separate scope; their source-identity record is not a production
correspondence proof. Generated output stays ignored and is removed after the
integration owner preserves these findings.

The component checks pass **181 runner tests**. The source producer and designated
rounding negative both pass under the common diagnostic gate. Fresh mathematical
Verus runs pass 32 word obligations and 12 authority obligations; the corresponding
negatives leave only their designated failure (31 and 11 discharged obligations).
No source-body or verifier implementation change was needed for these repairs.

The final comparison refresh at component commit `6f646ada` passes all seven
producer suites and consumes their complete log-bound ticket. The specialized
physical runner then passes its four native-window checks and exact endian
negative through the same shared diagnostic consumer. These runs retain their
source identities; they are not a fresh 148-report page-pool proof. The subsequent
test/notes change adds the independent source-declaration coverage check and does
not change producer or runner inputs.
