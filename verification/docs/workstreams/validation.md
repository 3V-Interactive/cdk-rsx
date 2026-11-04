# Saved-image validation workstream

Source baseline: factory `9d6587bf886e6223ada0abcfae68b2a9546f9336`,
SDK `757bf506bb84c6487d6b367d56bb7f7bed96aea3`. SDK source is unchanged.

The target is the original `Pool::validate` scanner over all 98,304 page
slots. Its entry assumptions are a well-formed runtime `Config`, a physically
bound control-page permission of the correct length, and the independently
owned physical page-count observation. Saved words are arbitrary; the proof
does not assume a valid saved header, partition, flags or summaries.

The checked contract is `Ok(())` if and only if `saved_valid`. This means exact
header/config/physical-count agreement, valid installed-flag encoding (zero
or one, with its complement), exact configured control-page coverage, no
owners beyond committed memory, a packed run partition, and exact free and
head/end summaries. Other results are `Err(Corrupt)`. Read-only receiver and
physical-state loans preserve the control page on both outcomes. The
contract includes valid-image acceptance, so always rejecting cannot pass.

Eleven checked ghost helpers establish the existing active-byte scanner's
prefix induction and converse, coverage and summary-prefix extension, and
control-guard/config agreement. A full-size concrete image witness proves
`saved_valid` is satisfiable: one committed control page, valid uninstalled
Store flag, all remaining pages free, and exact summaries. The proofs use
ordinary induction and quantification, not bounded model checking.

The final complete managed qualification passes on the qualified frontend:
66 proof files, 220 goals and 733 closed SMT leaves, including the actual
validator and all eleven helpers. Strict original-body erasure, exact-source
staging, source/TCB audits and both designated negative controls pass. The
report/diagnostics suite passes 25 tests; documentation and research-index
checks pass. The independent earlier checkpoint was 61 files / 183 goals /
562 SMT leaves, with both controls passing. Checkpoint commits are `4daa7e1d`
(diagnostics) and `cc7c3a3b` (specification and seven initial helpers).

The erasure-linked implementation preserves the original runtime operations.
Immutable unit aliases retain original tail values when a ghost lemma follows
an `if` or nested loop; the strict checker verifies their equivalence. Header
facts are split into their exact fields before combining them, reducing SMT
context size without adding assumptions. No production algorithm was
normalized, rewritten or stubbed. This is partial correctness; no additional
total-termination claim is made for the standard iterator and `Try` calls.

The physical count uses the shared provider resource (`181c9c3c`, local
cherry-pick `32326139`). Read/write pointer bridges and the physical count
observer remain explicit conditional physical TCB. This validation work adds
no trusted functions. The native x86-64, aligned, little-endian and provider
assumptions documented in the main verification scope still apply; this is
not a Wasm, IC execution or arbitrary-provider implementation proof.

Frontend research found exact source-correspondence gaps for original `for`
syntax, tuple patterns, literal enum casts and closures. Root owns the
reviewed, pinned fixes and their positive/negative/lifetime fixtures. The
final macro preserves original runtime pattern matching and keeps all
iteration bookkeeping ghost-only. Superseded local frontend drafts were
removed after integration; no generated evidence is committed.

For the earlier checkpoint's three slow baseline goals, prior proof
strategies were reused only after checking identical Coma modulo staging
prefixes. Every seeded leaf was rerun with pinned provers and `--no-cache`;
`-u` regenerated current reports. An interrupted empty `owners` report was
also replayed. The complete manifest checker rejected incomplete reports and
accepted the final 61-file set; copied JSON alone was never qualification.
The exact replay options were `--only=prove --no-cache -j 4
--why3find-arg=-u --why3find-arg=--time --why3find-arg=20
--why3find-arg=--log-prover-results --why3find-arg=<owned-ignored-log>`, with
`-- --locked --offline`, selecting these paths:

```text
page_pool/proof/queries/impl_Pool_B/contains_proof
page_pool/proof/queries/impl_Pool_B/first_occupied_proof
page_pool/proof/updates/boundary_update_effect
```

The fourth replay selected `page_pool/proof/impl_Pool_B/owners_proof`.
The separate diagnostics-parser change accepts rustc's optional warning
count suffix only on its exact single-error compiler summary. Designated
erasure-error counts and unrelated-error rejection remain enforced.
