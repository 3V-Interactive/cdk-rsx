# B10-6: actual Store owner conversion

The conditional conversion and pending-retirement component passed qualification
at factory `ef34a70eebb2d5be359b2e56897abf30eaf046de`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Root independently admitted all ten
original completions, including their source/manifests, tools, staging, reports
and actual child exits. This notes-only closure does not make a later factory
identity a fresh qualification. The work started from factory
`3ff940dde800ead055103b39dca945593dc9432e`; SDK source stayed unchanged.

## Qualified source component

The [runner](../../tools/store_conversion.py) stages the complete actual
`Context::convert`, `execute_write`, `finish`, `release`, `Upgrade::convert`
and native TLS `Active` bodies. The formal caller executes actual conversion
and the pending-retirement prefix of `finish` under an actual borrowed Context.
Its write-function decomposition changes the header, supplies the constructed
Context, and selects that prefix. The prefix removes only the final
record-finalization statement. Exact reversible checks bind both selections to
the original bodies; all three resealed body mutations reject.

Record finalization and implicit Context destruction are **outside the formal
export**. The checked prefix leaves zero loans, no pending owners, and
zero-length/zero-capacity records before that excluded boundary. ManuallyDrop
suppresses Context destruction: the stack object ends at helper return while
owned transient buffers leak in the fixture. This proves neither a
still-addressable Context nor full frame completion or general leak freedom.
Actual `FrameRecords`, `FrameEntry`, `BufferedValue`, complete `finish` and the
engine's initialized zero-loan check remain staged; no records or provider
populate the formal domain.

The component uses actual `PhysicalCell`, `ModuleRef`, guards,
`PhysicalDirectory`, retained-directory Store fields/methods and initialized
old/new cells. Global supplies Box ownership and Vec buffers in place of Nyxus;
native TLS supplies frame controls. This is native64 executing selected retained
code, not a Nyxus allocator refinement or Wasm ABI theorem. Symbolic tags do not
certify physical or interpretation admission. Physical containment is an
unsupported panic boundary, never a successful assumed initializer. The callers
create their exact typed references and do not bind arbitrary addresses.

The root precondition supplies a genuinely allocated, initialized, uniquely
owned old `PhysicalModule<M>` and Box payload, without aliases or loans. Actual
`insert`, `update(ROOT)` and `set_root` install its exact pointer and identity.
Public `Scope::create`/`make_root` construction and constructor history are not
proved for this root seam. The detached path does execute actual `Scope::create`
→ `Upgrade::convert` → target pending destructor → `release`/`destroy`.
Both use unit child groups and the same owned payload, with a concrete u8→u16
scalar relation. The physical neighbor is one fixed Global `Box<u64>` containing
73; unrelated-module preservation is native-only. Epoch exhaustion is a
**manually seeded conditional real Slot/ModuleRef state**, not a proved
constructor or conversion history reaching `u64::MAX`.

The independent authored inventory and reports admit these bounded checks:

| Formal suite | Authored assertions | Reachable covers | Child exit | Result |
| --- | ---: | ---: | ---: | --- |
| Root conversion | 14 | 1 | 0 | Same payload owner/value, identity, epoch, contracts and typed destruction |
| Detached conversion | 8 | 1 | 0 | Same identity, stale source binding and exact target pending retirement despite ordinary Err |
| Preconversion refusal | 7 | 1 | 0 | Loan/state/seeded-epoch rejection before consuming data; original typed retirement |
| Old-binding negative | 2 | 0 | 1 | Only the designated false conversion-time binding claim fails |
| Err-retirement negative | 3 | 0 | 1 | Only the designated false skipped-retirement claim fails |

Shared helper obligations are counted per report. All 29 positive assertion
obligations and three covers are reachable. Both negative reports have exactly
one failure at the authored assertion, with no safety failure. Each harness
uses Kani 0.68.0, proof rustc `8925ea358` (20 August 2026) and the content-pinned
corrected CBMC 6.11.0 on `x86_64-unknown-linux-gnu`. The production native compiler
is rustc `7df81381d` (14 October 2026), from the pinned 15 October toolchain.
Each harness retains the 90-second cap, unwind bound 36 for the actual 32-byte contract
comparison, and pointer/unwinding checks. There is no scalar Store/registry/frame
model, broad trusted initializer, allocator stub or suppressed check. These are
finite conditional components, not an inductive ownership or all-system proof.

## Native complement and remaining boundaries

The [complete SDK client](../../proofs/store-conversion/native/main.rs) uses the
real Nyxus allocator, native Core, public root upgrade and child APIs. Four
processes exit 0: owning conversion, ordinary Err, fatal data conversion and
fatal child conversion. The destructor false-claim process exits 101 only at
its designated source assertion. Locked offline metadata and build both exit 0.
Target-specific root/child Drop effects and a different child target layout
distinguish target destructor dispatch. The cases check moved Vec identity,
unchanged/converted children, stale source bindings, forgotten detached owners,
and recursive retirement of remaining children exactly once.

Ordinary Err preserves writes and completes retirement. Early data and late
child conversion errors retain their specific fatal causes; the failed native
image is poisoned and discarded. Quarantine is not restoration. The exact
retained-directory/Global embedding also compiles with the production compiler
and restores the original complete write body, record finalization and Context
Drop. Its nine processes—root/detached/refusal at 0, 1 and 255—all exit 0.
Native cover expressions are evaluated without claiming symbolic reachability.

Root's original-artifact audit reconstructed every body mutation, exact native
embedding source, all nine case inventories/logs, binaries and compiler identity.
The complete SDK native audit checked 535 source files, 1,393 dependency files,
16 sealed artifacts and its binary/mode outputs/exits. Independent read-only
source review of frozen `60857afe` found no ownership/source-staging blocker in
the stated conditional prefix; the final negative-control repair was included
in root's `ef34a70e` audit.

Record finalization/implicit Context Drop composition remains unresolved in the
formal tool. Native execution is finite complementary evidence. General child
graphs, arbitrary histories and migration relations, stable-engine publication,
Wasm layout, installed catalog publication and IC rollback remain open here.
No frame, view, guard or loan crosses await; no journal or multistep migration
was introduced. No runtime defect was confirmed; the runtime counter stays 2.

## Original evidence and reproduction

Original output base:
`/srv/shared/code/newstack/playground/verification-20261106-10/store-conversion/verification/tmp/`.
The complete output/command/exit/count map is
`store-conversion-handoff-ef34a70e.json`, SHA-256
`f12b4c4b74876adec11bb30a82f42ba0133e67301866c640d0af976cf0687d7c`.
Each row below names an original directory beneath that base and the SHA-256
of its `completed.json`; these historical identities are not fresh build claims
after relocation or a source change.

| Scope | Original directory | Completion seal |
| --- | --- | --- |
| SDK native | `store-conversion-native-cd1b8e2d` | `66cf92f0ac4070361a1c50257961fcdcf4e226384b08ed3f953a5f4c617a088c` |
| Exact native embedding | `store-conversion-native-embedding-db773cab` | `74214d77dcbc87a8656cc28c25a74db0d11d3a8e4f187150d8bfdb67f5e71cd5` |
| Epoch body rejection | `store-conversion-epoch-body-d5110e28` | `3bd70f2585866796dfb3170406c81a4240c3a77acbf720c1db8da3aaf33d7f87` |
| Destructor body rejection | `store-conversion-destructor-body-dab7704a` | `3121618d937dd35c749f00210c22fe81a9c798aaad36ab72be41d56235c01372` |
| Retirement-call rejection | `store-conversion-finish-body-f2d5aca4` | `6249f1f9ffdcc454ada0405cc65a73669089e8d7fb30b3b277adf02551f8e76a` |
| Root | `store-conversion-root-8350b1db` | `d060d6a322d29eca4a3e68272cad8d859ecae27d29e9b5f261f6ad3ea05f8dfe` |
| Detached | `store-conversion-detached-7098a7bb` | `b3ec05e20dd614063155c556a0d5ff716aa41ad11828a5ba2c476efbfdf6ea2e` |
| Refusal | `store-conversion-refusal-78cf803c` | `518001f462fcf4dd5764cd856b6612ca9441a60e3c19902bb70a30451e398395` |
| Old-binding negative | `store-conversion-epoch-negative-b19992f2` | `d7e974a9a7e6f95bb8bc14a8b82f07ee1a58ab735286f360b8698a55c1da51e1` |
| Err-retirement negative | `store-conversion-error-negative-c18b4ef6` | `3c721c1a0dcf80add76cdd7710a63901ab190f8ab3d5b433ee0650da7d5e1b16` |

The complete runner exits 0. All ten completions were reconsumed before this
notes-only closure, then independently admitted by root. Fourteen admission
tests pass; documentation checked 1,839 links in 295 Markdown files and the
research index was current. The original run ended with zero owned active jobs
and an available, released lease. Generated evidence stays ignored for root
cleanup; no evidence was committed or pushed.

Reproduce with fresh outputs and preprovisioned tools from clean source. Kani
runs without the product environment; native builds use the pinned product
compiler, locked offline dependencies, one job and fresh targets:

```sh
RUSTUP_AUTO_INSTALL=0 python3 verification/tools/store_conversion.py all
python3 -m unittest discover -s verification/tools -p test_store_conversion.py
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

## Prior unqualified attempts

The handoff map retains the original attempt paths. Fixture visibility/field
errors and insufficient unwind bound 5 were proof-only failures. The intact
write caller at `c4a09d7c` reached its authored assertions/cover but failed four
deallocation checks after conversion/completion. Standalone empty-record and
no-op full-write probes passed. Borrowed finish at `24f5d1a1` passed before the
stronger post-finalization shape assertion failed at `bbfbd350`; that earlier
borrowed-finish result is **unqualified**. Trace rendering is a clue, not an
established root cause or a declared verifier bug. The final checked prefix ends
before the unresolved record-finalization boundary and checks its input shape.

Root constructor/completion callers at `0089617a`, `45efd0b1` and `a93b18a1`
each capped at the unchanged 90 seconds without a checkset. The qualified root
therefore supplies its concrete typed owner instead of claiming a constructor
history or second-Store frame composition. The `60857afe` full cohort passed
positive/native/body cases but correctly rejected an unreachable post-prefix
obligation in the deliberate epoch negative. The final control captures
conversion-time resolution, completes retirement/shape checks, then makes the
false claim on the captured result. No source transition or obligation was
weakened. None of these attempts qualifies the excluded full-frame boundary.
