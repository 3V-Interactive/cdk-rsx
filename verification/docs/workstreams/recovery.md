# Runtime recovery composition

Workstream base: factory `ae1719f7`, SDK
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. Development probes at that SDK pin
established strict original-body erasure and the pure frame/prefix lemmas;
the initial actual-method probe exposed missing proof facts rather than a
production counterexample. Final qualification uses SDK
`ff9fdbd3cea0a79a75bd0fe3afeeb029a7322209`; its changes document and test the
physical growth contract. No production recovery body changes are required.

The [recovery proof](../../proofs/page-pool/creusot/recovery.rs) follows the
actual `Pool::recover_runtime` cursor loop. Its entry permits arbitrary saved
words, requiring a well-formed caller configuration and a uniquely owned,
well-sized physical control-page permission. It calls the independently checked
validator before taking a mutable control-word borrow. It does not require a
valid saved format before that validation.

A prefix predicate describes exact owner/head/end effects relative to the entry
image. Below the cursor, and only there, original Runtime owners become free and
their boundaries are cleared. Every other owner and boundary remains identical.
The Runtime-free prefix forces the exact containing Runtime run to start at the
cursor. Checked containing/release contracts then advance this predicate to the
run's end. A non-Runtime step advances by one. Separate checked lemmas preserve
saved-header/coverage invariants after release and complete the prefix beyond
committed pages, where the initial validator established free ownership.

The checked method contract is precise: success iff the entry saved image is
valid; rejection is exactly Corrupt and leaves the image unchanged; success
removes all and only Runtime allocations and leaves every exact Store/Control
run intact, including separate adjacent same-owner runs. Words outside metadata
preserve root bytes and headers. Physical key, page count and configuration do
not change. This work imports no abstract Verus recovery algorithm as an axiom.

The source proof retains the existing physical primitive and explicitly
qualified comparison boundaries. It is native 64-bit partial correctness.
The cursor has a decreasing variant, but transitive standard-library Try and
existing helper contracts prevent a whole-function termination claim. It does
not prove Wasm/IC execution, raw-pointer provenance, physical payload behavior,
or upgrade quiescence. Logical image witnesses do not fabricate a provider's
physical permission.

The frozen pre-layout full run closed all **115 proof files, 409 verification
goals and 1,659 solver leaves**, with strict original-body erasure. The canonical
report checker correctly refused two transfer-file paths: a second `impl` block
produced `impl_Pool_B_0` while the manifest required `impl_Pool_B`. An exact
actual-path manifest accepted all 115 reports, including every imported goal.
Joining the two blocks corrects the artifact naming. The final focused run
rechecks the corrected recovery/transfer scope and strengthened owner/release
contracts; it does not relabel the earlier whole run as a fresh final-layout
result. The root integration run will qualify the complete merged scope.

The proof tool for this checkpoint is the repository's pinned Creusot with
original-body erasure enabled, Nix identity
`a4s6mdpmvv1xr9gmjgs7qfs7drm7m8r2-creusot-wrapped`. It adds no trusted primitive
or algorithm stub. Every consumer reruns the three actual-source Kani comparison
producers and the expected false-count producer before importing the six narrow
comparison leaves.

`attach` and `into_backing` are also checked directly: construction preserves
the supplied backing/configuration and consuming the view returns exactly its
backing. These are pure ownership-transfer contracts with whole-function
termination. They establish no saved-format validity and create no physical
permission. An application still supplies the unsafe attach precondition before
using the view as a valid allocator.

`allocated_pages` is not included in this checkpoint. The packed-word population
formula has a separate Verus mathematical proof, but the pinned Creusot standard
library has no `u64::count_ones` contract. Establishing that actual source method
requires a narrow, independently qualified intrinsic bridge plus checked
summation/last-word correspondence. A trusted whole counting function or an
unqualified transfer of the Verus theorem would leave the implementation gap
open; neither is introduced here.

The final corrected-layout focused run passed **16 proof files, 65 goals and
260 solver leaves** with strict erasure and an exact selected manifest. This is
the 14 recovery/transfer/witness reports plus the independently rechecked actual
`owner` and `release` methods, whose published contracts were strengthened with
owner-code correspondence and configuration framing. No executable body changed.
The accepted logical witness has five committed pages: Control page 0, separate
Runtime pages 1 and 2, and separate Store pages 3 and 4. It proves both accepted
images valid, preserves the Store allocation boundary, and rejects a bad header
complement. All **86 verification-tool unit tests**, local documentation links,
research-index checks and whitespace checks passed.

All four designated negative controls rejected exactly their staged fault:
changed executable owner extraction, false allocator postcondition, false
Run/model mapping and false Option/model mapping. Each control refreshed the
comparison producers; the expected incorrect equality producer failed as
required. No recovery production bug or runtime/performance claim resulted.
`allocated_pages` remains the explicitly recorded intrinsic-bridge follow-up.
