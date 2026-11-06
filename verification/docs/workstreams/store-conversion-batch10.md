# B10-6: actual Store owner conversion

Results pending. This workstream starts from factory
`3ff940dde800ead055103b39dca945593dc9432e` and SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3` in an isolated factory
worktree and independent SDK clone. Qualification will name its clean proof
commit separately. No product source changes are proposed.

The [runner](../../tools/store_conversion.py) stages the complete actual
`Context::convert`, `execute_write`, `finish`, `release`, `Upgrade::convert`
and native TLS `Active` bodies from Store. The formal caller borrows a real
Context and executes the exact `execute_write` statements after construction,
then retains that Context. Its implicit Drop and the full public frame are
outside the formal export; the complete SDK native witness executes both.
The decomposition changes only the function header and removes its already
supplied Context constructor, with exact reversible source checks.
It retains the actual
`PhysicalCell`, `ModuleRef`, guards, `PhysicalDirectory` and retained-directory
Store branch. Target selection removes only inactive native Core branches and
Wasm control adapters; it does not rewrite conversion or frame algorithms.
This is native64 executing selected retained code, not a Wasm ABI theorem.

The supplied lower allocator is Rust Global, including its ordinary typed Box
ownership and Vec buffers, standing in for Nyxus. Concrete old/new records own
the same Box payload. Symbolic contract tags are not physical admission proofs.
The formal domain has unit child groups, a root or a detached owner, and an
unrelated root in another Store. Native TLS provides the frame control carrier.
Actual Hylix `FrameRecords`, `FrameEntry`, `BufferedValue`, empty `finish`, and
the engine's initialized zero-loan check remain present; there is no record
population or stable provider. Physical containment is an unsupported panic
boundary, never a successful assumed initializer: these harnesses create their
own typed references and never bind arbitrary addresses. Native pointer and
unwind checks remain enabled. The scope excludes the allocator refinement,
general ownership histories, Wasm pointer representation and installed IC.

The separate [complete SDK native client](../../proofs/store-conversion/native/main.rs)
uses the real allocator, Core, public actor upgrade and child APIs. Its finite
cases cover moved Nyxus payload identity, one unchanged child, one converted
child, forgotten detached children, recursively retired remaining children,
source binding refusal, and exact final dispatch of the target destructor.
Ordinary returned errors preserve writes and still finish pending retirement.
Early data and late child conversion errors must trap with their specific cause;
the failed native image becomes poisoned and is discarded. Poison/quarantine
does not restore the old state. IC rollback is a separate execution contract,
outside this workstream. No frame, view, guard or loan crosses await; no journal
or multi-message migration is introduced.

The authored obligation inventory is independent of solver output. All required
assertions and reachable covers must appear with exact source locations. Semantic
negatives falsely claim source binding validity and skipped retirement after Err;
each must fail only its designated assertion. Resealed actual epoch, pending
destructor, and completion body mutations must be rejected by exact staging.
Run receipts bind clean factory/SDK identities, source and staged files, tool
identity, commands, actual child exits, reports and diagnostic logs. Completion
seals allow independent consumption of the original artifacts.

Reproduce from clean committed source with preprovisioned tools, without tool
installation or product environment sourcing for Kani:

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_conversion.py all
python3 -m unittest discover -s verification/tools -p test_store_conversion.py
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

Each solver harness retains the normal 90-second limit and unwind bound 36 (including fixed 32-byte contract comparisons);
native builds use one job and a fresh target, locked offline metadata and the
pinned product compiler. Failed attempts and final outputs will be reported to
integration without promoting native or bounded evidence into a general theorem.

Initial proof-only attempts rejected fixture visibility/field-name errors, then
reported an insufficient unwind bound of 5 in the actual 32-byte contract
comparison. Neither attempt is a qualified proof or a runtime defect. The
corrected inventory uses the existing Store suites’ bound of 36, with unwinding
assertions retained and the same 90-second per-harness time limit.

The next intact-source detached run reached its authored assertions and cover
but failed four deallocation checks after conversion and completion, with no
qualified result. Trace diagnostics place these checks in frame-record buffer
destruction. Separate unchanged-source empty-record and no-op full-write probes
pass; the conversion/completion/implicit-Context-Drop composition boundary
remains unresolved. This is not a confirmed product defect or a declared verifier
bug. The borrowed-Context component keeps actual conversion and `finish`, while
excluding that destructor boundary. No check is suppressed, allocator primitive
stubbed, or Context/FrameRecords representation replaced.
