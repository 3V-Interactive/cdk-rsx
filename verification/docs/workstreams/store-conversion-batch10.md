# B10-6: actual Store owner conversion

Final qualification pending. This workstream starts from factory
`3ff940dde800ead055103b39dca945593dc9432e` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` in an isolated factory
worktree and independent SDK clone. Qualification will name its clean proof
commit separately. No product source changes are proposed.

The [runner](../../tools/store_conversion.py) stages the complete actual
`Context::convert`, `execute_write`, `finish`, `release`, `Upgrade::convert`
and native TLS `Active` bodies. Its formal component executes actual conversion
and the pending-retirement prefix of `finish`, under an actual borrowed Context.
The source decomposition changes the write function's header, supplies its
already-constructed Context, and selects that retirement prefix. The prefix
removes only the final record-finalization statement. Exact reversible checks
bind both selections to the complete original bodies.

Record finalization and implicit Context destruction are **outside the formal
export**. A post-prefix assertion requires zero loans, no pending owners and
zero-length/zero-capacity records before that excluded boundary. ManuallyDrop
suppresses Context destruction: its stack object ends at helper return, while
owned transient buffers leak in the proof fixture. This does not claim a
still-addressable Context, full frame completion or general leak freedom.
The complete SDK native client and exact selected native embedding execute the
original complete write body, record finalization and Context destruction.

The formal component retains actual `PhysicalCell`, `ModuleRef`, guards,
`PhysicalDirectory`, retained-directory Store fields/methods, and initialized
typed old/new cells. Rust Global supplies Box ownership and Vec buffers in place
of Nyxus. This is native64 executing selected retained code, not a Nyxus allocator
refinement or Wasm ABI theorem. Symbolic contract tags do not certify admission.
Concrete old/new records move the same Box payload. Unit child groups, one root
or detached owner, and an unrelated native Box value bound the fixture.
Unrelated module preservation is checked by the complete SDK native witness.
The root seam supplies a genuinely allocated and initialized typed old cell,
uses actual directory insertion/update/root publication for its exact identity,
and converts that same cell in a borrowed Context. The supplied root is the
unique owner of the Box payload; there are no outstanding loans or aliases.
Public Scope::create/make_root construction and cross-frame completion are
covered only by the native witnesses. The detached case still uses actual
Scope::create and Upgrade::convert before pending retirement.
Native TLS supplies the frame-control carrier. Actual Hylix `FrameRecords`,
`FrameEntry`, `BufferedValue`, complete `finish`, and the engine's initialized
zero-loan check remain staged; no records or provider populate this domain.
Physical containment is an unsupported panic boundary, never a successful
assumed initializer. The callers create their exact typed references and never
bind arbitrary addresses. Pointer and unwinding checks remain enabled.

The independent authored inventory requires all three positive functions' data,
epoch, ownership, typed destruction and preconversion-refusal assertions, the
post-prefix shape assertion, and three reachable covers. Semantic negatives
falsely claim old-binding validity and skipped target retirement after ordinary
Err; each must fail only its designated authored assertion. Resealed actual
epoch, pending destructor and selected retirement-call mutations must reject
through canonical staging. There is no scalar Store/registry/frame model,
trusted initializer, allocator stub, journal or multistep migration.

The [complete SDK native client](../../proofs/store-conversion/native/main.rs)
uses the real allocator, Core, public actor upgrade and child APIs. Its finite
cases cover moved Nyxus payload identity, an unchanged child, a converted child,
forgotten detached children, recursively retired remaining children, stale
source binding refusal, and final target destructor dispatch. Ordinary Err
preserves writes and still finishes pending retirement. Early data and late
child conversion errors trap with their specific causes; the failed native image
is poisoned and discarded. Quarantine does not restore prior state. IC rollback,
installed publication, arbitrary child graphs, stable engines and general
application migration relations remain outside this component. No frame, view,
guard or loan crosses await.
Target-specific root/child Drop effects and the child's different target layout
distinguish native destructor rebinding. A native false claim that the target
destructor did not run must exit 101 only at its designated assertion.

Run receipts bind clean factory/SDK identities, source and staged files, tools,
commands, actual child exits, reports and diagnostic logs. Completion seals
support independent consumption of original artifacts. Reproduce with the
preprovisioned tools, without product environment sourcing for Kani:

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_conversion.py all
python3 -m unittest discover -s verification/tools -p test_store_conversion.py
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

Each solver harness has the normal 90-second limit and unwind bound 36, including
the actual fixed 32-byte contract comparison. Native builds use one job, fresh
targets, locked offline metadata and the pinned product compiler. The exact
selected native embedding uses the production compiler on the same retained
Store/Global/typed-cell caller, restores the original complete write body and
substitutes concrete values 0, 1 and 255 in separate processes. Native cover
expressions are evaluated without claiming symbolic reachability.

Initial attempts rejected proof-fixture visibility/field errors and an
insufficient unwind bound 5. A later intact-source detached run at `c4a09d7c`
reached its authored assertions and cover but failed four deallocation checks
after conversion and completion. Trace diagnostics locate them at frame-record
buffer destruction. Standalone actual empty-record and no-op full-write probes
pass. A subsequent borrowed-Context run at `24f5d1a1` passed only before the
post-finalization shape check was added: that stronger check fails at `bbfbd350`,
so the earlier borrowed-finish result is **unqualified**. The production-compiler
execution of the exact complete embedding passes nine finite cases. Independent
source review found no allocator/type mismatch. The composition boundary remains
unresolved; this is neither a confirmed runtime defect nor a declared verifier
bug. The final component deliberately ends before record finalization, retains
its pre-boundary shape checks, and exports no guarantee about the excluded step.

The initial root symbolic caller at `0089617a` timed out at the unchanged
90-second cap. The final root caller constructs and converts the same root in
one Context, preserving the data, epoch, ownership, typed destruction and
unrelated-owner assertions while avoiding repeated frame construction. This
changes the finite caller scope, not the production conversion body or checks.

A two-Store version of that compact caller at `45efd0b1` also capped at
90 seconds without a checkset. The final formal root caller supplies an
unrelated initialized native Box value rather than constructing a second Store
root. Its guarantee is physical neighbor preservation under the supplied
allocator; the native owning client carries unrelated module preservation.

The one-Store constructor+conversion caller at `a93b18a1` also capped at
90 seconds. The final root feasibility attempt supplies the concrete typed old
root as an explicit lower ownership precondition, using actual directory
operations rather than importing a broad initializer. Root-construction and
full-frame composition remain outside its formal claim; no tool or cap changes.

The first complete cohort at `60857afe` passed all three positive components,
native witnesses and body controls, then correctly rejected an unreachable
post-prefix assertion in the deliberate epoch negative. The final negative
captures conversion-time resolution, completes retirement and shape checks,
then makes its false claim on that captured result. This is a proof-control
repair; it does not change the source transition or weaken an obligation.
